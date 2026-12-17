# LinkmyArch

Custom companion app linking **Arch Linux** and **Android** with full control.

## Structure
- `arch-daemon/` — Rust background daemon (mDNS discovery, WebSocket server, QR pairing, device trust store).
- `android-app/` — Kotlin/Jetpack Compose Android companion app (NsdManager discovery, WebSocket client, QR scanner).
- `docs/protocol.md` — Wire protocol & pairing specification.

## Phase 1–3 Demo Quickstart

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
