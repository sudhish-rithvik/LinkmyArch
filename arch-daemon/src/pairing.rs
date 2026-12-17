use qrcode::{render::unicode, QrCode};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, fs, path::PathBuf};

#[derive(Debug, Clone, Serialize)]
pub struct PairingPayload {
    pub device_id: String,
    pub device_name: String,
    pub host: String,
    pub port: u16,
    pub token: String,
    pub ver: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrustedDevice {
    pub device_id: String,
    pub device_name: String,
}

pub fn generate_token() -> String {
    let mut bytes = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut bytes);
    hex::encode(bytes)
}

pub fn render_qr_terminal(payload: &PairingPayload) -> Result<String, String> {
    let json = serde_json::to_string(payload).map_err(|e| e.to_string())?;
    let code = QrCode::new(json.as_bytes()).map_err(|e| e.to_string())?;
    let image = code
        .render::<unicode::Dense1x2>()
        .dark_color(unicode::Dense1x2::Light)
        .light_color(unicode::Dense1x2::Dark)
        .build();
    Ok(image)
}

pub struct TrustStore {
    path: PathBuf,
    devices: HashMap<String, TrustedDevice>,
}

impl TrustStore {
    pub fn load_default() -> Self {
        let config_dir = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
            .unwrap_or_else(|| PathBuf::from("."))
            .join("linkmyarch");

        let _ = fs::create_dir_all(&config_dir);
        let path = config_dir.join("trusted_devices.json");

        let devices = fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();

        Self { path, devices }
    }

    pub fn is_trusted(&self, device_id: &str) -> bool {
        self.devices.contains_key(device_id)
    }

    pub fn add(&mut self, device: TrustedDevice) {
        self.devices.insert(device.device_id.clone(), device);
        if let Ok(json) = serde_json::to_string_pretty(&self.devices) {
            let _ = fs::write(&self.path, json);
        }
    }
}
