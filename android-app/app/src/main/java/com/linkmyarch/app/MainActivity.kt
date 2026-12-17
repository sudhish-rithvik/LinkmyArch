package com.linkmyarch.app

import android.os.Build
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.layout.*
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import kotlinx.serialization.json.Json
import java.util.UUID

class MainActivity : ComponentActivity() {
    private lateinit var linkClient: LinkClient

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        linkClient = LinkClient(this)
        LinkClientHolder.client = linkClient

        val myDeviceId = UUID.randomUUID().toString()
        val myDeviceName = Build.MODEL

        setContent {
            var qrJson by remember { mutableStateOf("") }
            var status by remember { mutableStateOf("Disconnected") }

            MaterialTheme {
                Column(
                    modifier = Modifier
                        .fillMaxSize()
                        .padding(16.dp),
                    verticalArrangement = Arrangement.spacedBy(12.dp)
                ) {
                    Text("LinkmyArch Demo", style = MaterialTheme.typography.headlineMedium)
                    Text("Status: $status")

                    OutlinedTextField(
                        value = qrJson,
                        onValueChange = { qrJson = it },
                        label = { Text("Paste QR JSON Payload") },
                        modifier = Modifier.fillMaxWidth()
                    )

                    Button(onClick = {
                        val payload = runCatching {
                            Json.decodeFromString<PairingPayload>(qrJson)
                        }.getOrNull()
                        if (payload == null) {
                            status = "Invalid QR JSON"
                        } else {
                            status = "Connecting..."
                            linkClient.connectAndPair(payload, myDeviceId, myDeviceName) { ok, reason ->
                                status = if (ok) "Paired with ${payload.device_name}" else "Rejected: $reason"
                            }
                        }
                    }) {
                        Text("Connect & Pair")
                    }

                    Button(onClick = {
                        linkClient.sendBatteryStatus(85, false)
                    }) {
                        Text("Send Battery Status (85%)")
                    }

                    Button(onClick = {
                        linkClient.sendClipboard("Hello from LinkmyArch Android!")
                    }) {
                        Text("Sync Test Clipboard")
                    }
                }
            }
        }
    }

    override fun onDestroy() {
        super.onDestroy()
        linkClient.disconnect()
    }
}
