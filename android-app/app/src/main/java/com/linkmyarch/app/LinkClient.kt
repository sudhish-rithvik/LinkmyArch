package com.linkmyarch.app

import android.app.NotificationManager
import android.content.Context
import android.media.AudioManager
import android.media.Ringtone
import android.media.RingtoneManager
import android.net.nsd.NsdManager
import android.net.nsd.NsdServiceInfo
import kotlinx.serialization.encodeToString
import kotlinx.serialization.json.Json
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.Response
import okhttp3.WebSocket
import okhttp3.WebSocketListener

class LinkClient(private val context: Context) {
    private val client = OkHttpClient()
    private val json = Json { ignoreUnknownKeys = true }
    private var webSocket: WebSocket? = null
    private val nsdManager = context.getSystemService(Context.NSD_SERVICE) as NsdManager
    private var activeRingtone: Ringtone? = null

    fun connectAndPair(
        payload: PairingPayload,
        myDeviceId: String,
        myDeviceName: String,
        onPaired: (Boolean, String?) -> Unit
    ) {
        val request = Request.Builder()
            .url("ws://${payload.host}:${payload.port}")
            .build()

        webSocket = client.newWebSocket(request, object : WebSocketListener() {
            override fun onOpen(ws: WebSocket, response: Response) {
                val req = Envelope.PairRequest(
                    PairRequestData(
                        device_id = myDeviceId,
                        device_name = myDeviceName,
                        token = payload.token
                    )
                )
                ws.send(json.encodeToString<Envelope>(req))
            }

            override fun onMessage(ws: WebSocket, text: String) {
                val env = runCatching { json.decodeFromString<Envelope>(text) }.getOrNull() ?: return
                when (env) {
                    is Envelope.PairResponse -> onPaired(env.payload.accepted, env.payload.reason)
                    is Envelope.SetDnd -> applyDnd(env.payload.enabled)
                    is Envelope.SetRingerMode -> applyRingerMode(env.payload.mode)
                    is Envelope.RingPhone -> applyRingPhone(env.payload.ring)
                    else -> {}
                }
            }

            override fun onFailure(ws: WebSocket, t: Throwable, response: Response?) {
                onPaired(false, t.message ?: "Connection failed")
            }
        })
    }

    fun discoverPeers(onFound: (NsdServiceInfo) -> Unit): NsdManager.DiscoveryListener {
        val listener = object : NsdManager.DiscoveryListener {
            override fun onDiscoveryStarted(regType: String) {}
            override fun onServiceFound(service: NsdServiceInfo) { onFound(service) }
            override fun onServiceLost(service: NsdServiceInfo) {}
            override fun onDiscoveryStopped(serviceType: String) {}
            override fun onStartDiscoveryFailed(serviceType: String, errorCode: Int) {}
            override fun onStopDiscoveryFailed(serviceType: String, errorCode: Int) {}
        }
        nsdManager.discoverServices("_linkmyarch._tcp.", NsdManager.PROTOCOL_DNS_SD, listener)
        return listener
    }

    fun sendNotification(data: NotificationData) {
        webSocket?.send(json.encodeToString<Envelope>(Envelope.Notification(data)))
    }

    fun sendBatteryStatus(level: Int, charging: Boolean) {
        webSocket?.send(
            json.encodeToString<Envelope>(
                Envelope.BatteryStatus(BatteryStatusData(level, charging))
            )
        )
    }

    fun sendSmsReceived(sender: String, body: String, timestamp: Long) {
        webSocket?.send(
            json.encodeToString<Envelope>(
                Envelope.SmsReceived(SmsReceivedData(sender, body, timestamp))
            )
        )
    }

    fun sendClipboard(text: String, timestamp: Long = System.currentTimeMillis()) {
        webSocket?.send(
            json.encodeToString<Envelope>(
                Envelope.ClipboardSync(ClipboardData(text, timestamp))
            )
        )
    }

    private fun applyDnd(enabled: Boolean) {
        val nm = context.getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
        if (nm.isNotificationPolicyAccessGranted) {
            nm.setInterruptionFilter(
                if (enabled) NotificationManager.INTERRUPTION_FILTER_NONE
                else NotificationManager.INTERRUPTION_FILTER_ALL
            )
        }
    }

    private fun applyRingerMode(mode: String) {
        val am = context.getSystemService(Context.AUDIO_SERVICE) as AudioManager
        am.ringerMode = when (mode.lowercase()) {
            "silent" -> AudioManager.RINGER_MODE_SILENT
            "vibrate" -> AudioManager.RINGER_MODE_VIBRATE
            else -> AudioManager.RINGER_MODE_NORMAL
        }
    }

    private fun applyRingPhone(ring: Boolean) {
        if (ring) {
            val uri = RingtoneManager.getDefaultUri(RingtoneManager.TYPE_RINGTONE)
            activeRingtone = RingtoneManager.getRingtone(context, uri)?.also { it.play() }
        } else {
            activeRingtone?.stop()
            activeRingtone = null
        }
    }

    fun disconnect() {
        webSocket?.close(1000, "Client closing")
        webSocket = null
    }
}
