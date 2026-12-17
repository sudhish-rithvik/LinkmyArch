mod clipboard;
mod files;
mod pairing;
mod protocol;

use files::FileReceiver;
use futures_util::{SinkExt, StreamExt};
use mdns_sd::{ServiceDaemon, ServiceInfo};
use notify_rust::Notification;
use pairing::{generate_token, render_qr_terminal, PairingPayload, TrustStore, TrustedDevice};
use protocol::{Envelope, PairResponse};
use std::{net::SocketAddr, sync::Arc};
use tokio::{
    io::{AsyncBufReadExt, BufReader},
    net::TcpListener,
    sync::{broadcast, Mutex},
};
use tokio_tungstenite::{accept_async, tungstenite::Message};
use tracing::{error, info, warn};
use uuid::Uuid;

const DEFAULT_PORT: u16 = 54321;
const SERVICE_TYPE: &str = "_linkmyarch._tcp.local.";

struct AppState {
    device_id: String,
    device_name: String,
    active_token: Option<String>,
    trust_store: TrustStore,
    file_receiver: FileReceiver,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let device_id = Uuid::new_v4().to_string();
    let device_name = std::env::var("HOSTNAME").unwrap_or_else(|_| "arch-linux".to_string());
    let host_ip = local_ip_address::local_ip()
        .map(|ip| ip.to_string())
        .unwrap_or_else(|_| "127.0.0.1".to_string());

    let token = generate_token();
    let payload = PairingPayload {
        device_id: device_id.clone(),
        device_name: device_name.clone(),
        host: host_ip.clone(),
        port: DEFAULT_PORT,
        token: token.clone(),
        ver: 1,
    };

    if let Ok(qr) = render_qr_terminal(&payload) {
        println!("\n=== Scan with LinkmyArch Android App ===\n{qr}\n");
    }

    // Start mDNS advertisement
    let mdns = ServiceDaemon::new().expect("Failed to create mDNS daemon");
    let instance_name = format!("LinkmyArch-{}", &device_id[..8]);
    let host_fqdn = format!("{device_name}.local.");
    let properties = [
        ("id", device_id.as_str()),
        ("name", device_name.as_str()),
        ("ver", "1"),
    ];
    if let Ok(service_info) = ServiceInfo::new(
        SERVICE_TYPE,
        &instance_name,
        &host_fqdn,
        &host_ip,
        DEFAULT_PORT,
        &properties[..],
    ) {
        if let Err(e) = mdns.register(service_info) {
            warn!("mDNS registration failed: {e}");
        } else {
            info!("mDNS advertising {SERVICE_TYPE} on {host_ip}:{DEFAULT_PORT}");
        }
    }

    let (tx, _) = broadcast::channel::<String>(32);

    let state = Arc::new(Mutex::new(AppState {
        device_id,
        device_name,
        active_token: Some(token),
        trust_store: TrustStore::load_default(),
        file_receiver: FileReceiver::new(),
    }));

    let tx_cli = tx.clone();
    tokio::spawn(async move {
        println!("Commands: dnd on|off | ringer normal|silent|vibrate | ring | stopring");
        let mut lines = BufReader::new(tokio::io::stdin()).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            let cmd = match line.trim() {
                "dnd on" => Some(Envelope::SetDnd { enabled: true }),
                "dnd off" => Some(Envelope::SetDnd { enabled: false }),
                "ringer normal" => Some(Envelope::SetRingerMode { mode: "normal".into() }),
                "ringer silent" => Some(Envelope::SetRingerMode { mode: "silent".into() }),
                "ringer vibrate" => Some(Envelope::SetRingerMode { mode: "vibrate".into() }),
                "ring" => Some(Envelope::RingPhone { ring: true }),
                "stopring" => Some(Envelope::RingPhone { ring: false }),
                "" => None,
                other => {
                    println!("Unknown command: {other}");
                    None
                }
            };
            if let Some(env) = cmd {
                if let Ok(json) = serde_json::to_string(&env) {
                    let _ = tx_cli.send(json);
                }
            }
        }
    });

    let addr = format!("0.0.0.0:{DEFAULT_PORT}");
    let listener = TcpListener::bind(&addr).await.expect("Failed to bind port");
    info!("WebSocket server listening on ws://{addr}");

    while let Ok((stream, peer_addr)) = listener.accept().await {
        let state = Arc::clone(&state);
        let rx = tx.subscribe();
        tokio::spawn(handle_connection(stream, peer_addr, state, rx));
    }
}

async fn handle_connection(
    stream: tokio::net::TcpStream,
    peer_addr: SocketAddr,
    state: Arc<Mutex<AppState>>,
    mut rx: broadcast::Receiver<String>,
) {
    let ws_stream = match accept_async(stream).await {
        Ok(ws) => ws,
        Err(e) => {
            warn!("WebSocket handshake failed from {peer_addr}: {e}");
            return;
        }
    };

    info!("Client connected: {peer_addr}");
    let (mut write, mut read) = ws_stream.split();

    loop {
        tokio::select! {
            cmd = rx.recv() => {
                if let Ok(json) = cmd {
                    if write.send(Message::Text(json)).await.is_err() {
                        break;
                    }
                }
            }
            msg = read.next() => {
                let msg = match msg {
                    Some(m) => m,
                    None => break,
                };
                let text = match msg {
                    Ok(Message::Text(t)) => t,
                    Ok(Message::Close(_)) => break,
                    Ok(_) => continue,
                    Err(e) => {
                        error!("Read error from {peer_addr}: {e}");
                        break;
                    }
                };

                let envelope: Envelope = match serde_json::from_str(&text) {
                    Ok(env) => env,
                    Err(e) => {
                        warn!("Invalid message from {peer_addr}: {e}");
                        continue;
                    }
                };

                let response = match envelope {
                    Envelope::PairRequest(req) => {
                        let mut st = state.lock().await;
                        let valid = st.trust_store.is_trusted(&req.device_id)
                            || st.active_token.as_deref() == Some(req.token.as_str());

                        if valid {
                            st.active_token = None;
                            st.trust_store.add(TrustedDevice {
                                device_id: req.device_id.clone(),
                                device_name: req.device_name.clone(),
                            });
                            info!("Paired with {} ({})", req.device_name, req.device_id);
                            Envelope::PairResponse(PairResponse {
                                accepted: true,
                                device_id: st.device_id.clone(),
                                device_name: st.device_name.clone(),
                                reason: None,
                            })
                        } else {
                            warn!("Rejected pairing from {}", req.device_name);
                            Envelope::PairResponse(PairResponse {
                                accepted: false,
                                device_id: st.device_id.clone(),
                                device_name: st.device_name.clone(),
                                reason: Some("Invalid or expired pairing token".into()),
                            })
                        }
                    }
                    Envelope::Ping { timestamp } => Envelope::Pong { timestamp },
                    Envelope::Notification(n) => {
                        let summary = format!("[{}] {}", n.app_name, n.title);
                        if let Err(e) = Notification::new().summary(&summary).body(&n.body).show() {
                            warn!("Failed to show desktop notification: {e}");
                        }
                        continue;
                    }
                    Envelope::BatteryStatus(b) => {
                        info!(
                            "Phone battery: {}% ({})",
                            b.level,
                            if b.charging { "charging" } else { "discharging" }
                        );
                        continue;
                    }
                    Envelope::FileOffer(offer) => {
                        let mut st = state.lock().await;
                        match st.file_receiver.start_transfer(offer.transfer_id, &offer.filename) {
                            Ok(dest) => info!("Receiving file to {}", dest.display()),
                            Err(e) => warn!("Failed to start file transfer: {e}"),
                        }
                        continue;
                    }
                    Envelope::FileChunk(chunk) => {
                        let mut st = state.lock().await;
                        match st.file_receiver.write_chunk(&chunk.transfer_id, &chunk.data_base64, chunk.eof) {
                            Ok(Some(path)) => info!("File saved: {}", path.display()),
                            Ok(None) => {}
                            Err(e) => warn!("File chunk error: {e}"),
                        }
                        continue;
                    }
                    Envelope::SmsReceived(sms) => {
                        let summary = format!("SMS from {}", sms.sender);
                        if let Err(e) = Notification::new().summary(&summary).body(&sms.body).show() {
                            warn!("Failed to show SMS notification: {e}");
                        }
                        continue;
                    }
                    Envelope::ClipboardSync(clip) => {
                        if let Err(e) = clipboard::set_clipboard(&clip.text) {
                            warn!("Clipboard update failed: {e}");
                        } else {
                            info!("Clipboard updated ({} bytes)", clip.text.len());
                        }
                        continue;
                    }
                    Envelope::SmsSend(_)
                    | Envelope::SetDnd { .. }
                    | Envelope::SetRingerMode { .. }
                    | Envelope::RingPhone { .. }
                    | Envelope::Pong { .. }
                    | Envelope::PairResponse(_) => continue,
                };

                if let Ok(json) = serde_json::to_string(&response) {
                    if write.send(Message::Text(json)).await.is_err() {
                        break;
                    }
                }
            }
        }
    }

    info!("Client disconnected: {peer_addr}");
}
