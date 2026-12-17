use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", content = "payload", rename_all = "snake_case")]
pub enum Envelope {
    PairRequest(PairRequest),
    PairResponse(PairResponse),
    Ping { timestamp: u64 },
    Pong { timestamp: u64 },
    Notification(NotificationPayload),
    BatteryStatus(BatteryStatusPayload),
    FileOffer(FileOfferPayload),
    FileChunk(FileChunkPayload),
    SmsReceived(SmsReceivedPayload),
    SmsSend(SmsSendPayload),
    ClipboardSync(ClipboardPayload),
    SetDnd { enabled: bool },
    SetRingerMode { mode: String },
    RingPhone { ring: bool },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SmsReceivedPayload {
    pub sender: String,
    pub body: String,
    pub timestamp: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SmsSendPayload {
    pub recipient: String,
    pub body: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ClipboardPayload {
    pub text: String,
    pub timestamp: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct NotificationPayload {
    pub id: String,
    pub app_name: String,
    pub title: String,
    pub body: String,
    pub timestamp: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BatteryStatusPayload {
    pub level: u8,
    pub charging: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FileOfferPayload {
    pub transfer_id: String,
    pub filename: String,
    pub size_bytes: u64,
    pub mime_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FileChunkPayload {
    pub transfer_id: String,
    pub offset: u64,
    pub data_base64: String,
    pub eof: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PairRequest {
    pub device_id: String,
    pub device_name: String,
    pub token: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PairResponse {
    pub accepted: bool,
    pub device_id: String,
    pub device_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_pair_request() {
        let msg = Envelope::PairRequest(PairRequest {
            device_id: "phone-1".into(),
            device_name: "Pixel".into(),
            token: "abc123".into(),
        });
        let json = serde_json::to_string(&msg).unwrap();
        let parsed: Envelope = serde_json::from_str(&json).unwrap();
        assert_eq!(msg, parsed);
    }

    #[test]
    fn roundtrip_ping_pong() {
        let ping = Envelope::Ping { timestamp: 1700000000 };
        let json = serde_json::to_string(&ping).unwrap();
        assert!(json.contains("\"type\":\"ping\""));
        let parsed: Envelope = serde_json::from_str(&json).unwrap();
        assert_eq!(ping, parsed);
    }
}
