# LinkmyArch Wire Protocol (v1)

## 1. Discovery
- **mDNS Service Type:** `_linkmyarch._tcp.local.`
- **TXT Records:**
  - `id`: Device UUID
  - `name`: Human-readable hostname / device name
  - `ver`: Protocol version (`1`)

## 2. QR Code Pairing Payload
The Arch daemon generates a JSON payload rendered as a QR code in the terminal:
```json
{
  "device_id": "uuid",
  "device_name": "arch-desktop",
  "host": "192.168.1.10",
  "port": 54321,
  "token": "one-time-64-hex-token",
  "ver": 1
}
```

## 3. Message Framing (JSON over WebSocket)
Every message is a JSON object with `type` and `payload`:
```json
{
  "type": "pair_request",
  "payload": { ... }
}
```

### Phase 1 Message Types
- `pair_request` (Android -> Arch): `{ "device_id", "device_name", "token" }`
- `pair_response` (Arch -> Android): `{ "accepted": true, "device_id", "device_name", "reason"?: "..." }`
- `ping` / `pong`: `{ "timestamp": 1700000000 }`

### Phase 2 Message Types
- `notification` (Android -> Arch): `{ "id", "app_name", "title", "body", "timestamp" }`
- `battery_status` (Android -> Arch): `{ "level": 85, "charging": true }`
- `file_offer` (Bidirectional): `{ "transfer_id", "filename", "size_bytes", "mime_type" }`
- `file_chunk` (Bidirectional): `{ "transfer_id", "offset", "data_base64", "eof": false }`

### Phase 3 Message Types
- `sms_received` (Android -> Arch): `{ "sender", "body", "timestamp" }`
- `sms_send` (Arch -> Android): `{ "recipient", "body" }`
- `clipboard_sync` (Bidirectional): `{ "text", "timestamp" }`

### Device Control Message Types (Arch -> Android)
- `set_dnd`: `{ "enabled": true }`
- `set_ringer_mode`: `{ "mode": "normal" | "silent" | "vibrate" }`
- `ring_phone`: `{ "ring": true }`
