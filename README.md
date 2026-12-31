# LinkmyArch

LinkmyArch pairs an Android device with an Arch Linux desktop to share notifications, battery information, and clipboard updates. The Android app connects to a Rust daemon over the local network.

## Structure
- `arch-daemon/` — Rust background daemon (mDNS discovery, WebSocket server, QR pairing, device trust store).
- `android-app/` — Kotlin/Jetpack Compose Android companion app (NsdManager discovery, WebSocket client, QR scanner).
- [Protocol reference](docs/protocol.md) describes discovery, pairing, and WebSocket message frames.

## Run the pairing demo

### 1. Run the Arch Linux Daemon
```bash
cd arch-daemon
cargo build --release
./target/release/linkmyarch-daemon
```
The daemon will:
- Advertise `_linkmyarch._tcp.local.` via mDNS
- Print a QR code in the terminal with a one-time pairing token
- Listen on `ws://0.0.0.0:54321` for notifications, battery status, file transfers, SMS notifications, and clipboard sync.

### 2. Open the Android App
Open `android-app/` in Android Studio, build/install on your phone, and paste the QR JSON payload (or connect via mDNS) to pair and test notifications, battery status, and clipboard sync.
