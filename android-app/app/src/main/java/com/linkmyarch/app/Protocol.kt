package com.linkmyarch.app

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable

@Serializable
data class PairingPayload(
    val device_id: String,
    val device_name: String,
    val host: String,
    val port: Int,
    val token: String,
    val ver: Int
)

@Serializable
sealed class Envelope {
    @Serializable
    @SerialName("pair_request")
    data class PairRequest(val payload: PairRequestData) : Envelope()

    @Serializable
    @SerialName("pair_response")
    data class PairResponse(val payload: PairResponseData) : Envelope()

    @Serializable
    @SerialName("ping")
    data class Ping(val payload: TimestampData) : Envelope()

    @Serializable
    @SerialName("pong")
    data class Pong(val payload: TimestampData) : Envelope()

    @Serializable
    @SerialName("notification")
    data class Notification(val payload: NotificationData) : Envelope()

    @Serializable
    @SerialName("battery_status")
    data class BatteryStatus(val payload: BatteryStatusData) : Envelope()

    @Serializable
    @SerialName("file_offer")
    data class FileOffer(val payload: FileOfferData) : Envelope()

    @Serializable
    @SerialName("file_chunk")
    data class FileChunk(val payload: FileChunkData) : Envelope()

    @Serializable
    @SerialName("sms_received")
    data class SmsReceived(val payload: SmsReceivedData) : Envelope()

    @Serializable
    @SerialName("sms_send")
    data class SmsSend(val payload: SmsSendData) : Envelope()

    @Serializable
    @SerialName("clipboard_sync")
    data class ClipboardSync(val payload: ClipboardData) : Envelope()

    @Serializable
    @SerialName("set_dnd")
    data class SetDnd(val payload: DndData) : Envelope()

    @Serializable
    @SerialName("set_ringer_mode")
    data class SetRingerMode(val payload: RingerModeData) : Envelope()

    @Serializable
    @SerialName("ring_phone")
    data class RingPhone(val payload: RingPhoneData) : Envelope()
}

@Serializable
data class PairRequestData(
    val device_id: String,
    val device_name: String,
    val token: String
)

@Serializable
data class PairResponseData(
    val accepted: Boolean,
    val device_id: String,
    val device_name: String,
    val reason: String? = null
)

@Serializable
data class TimestampData(val timestamp: Long)

@Serializable
data class NotificationData(
    val id: String,
    val app_name: String,
    val title: String,
    val body: String,
    val timestamp: Long
)

@Serializable
data class BatteryStatusData(
    val level: Int,
    val charging: Boolean
)

@Serializable
data class FileOfferData(
    val transfer_id: String,
    val filename: String,
    val size_bytes: Long,
    val mime_type: String
)

@Serializable
data class FileChunkData(
    val transfer_id: String,
    val offset: Long,
    val data_base64: String,
    val eof: Boolean
)

@Serializable
data class SmsReceivedData(
    val sender: String,
    val body: String,
    val timestamp: Long
)

@Serializable
data class SmsSendData(
    val recipient: String,
    val body: String
)

@Serializable
data class ClipboardData(
    val text: String,
    val timestamp: Long
)

@Serializable
data class DndData(val enabled: Boolean)

@Serializable
data class RingerModeData(val mode: String)

@Serializable
data class RingPhoneData(val ring: Boolean)
