package com.linkmyarch.app

import android.app.Notification
import android.service.notification.NotificationListenerService
import android.service.notification.StatusBarNotification

class NotificationSyncService : NotificationListenerService() {
    override fun onNotificationPosted(sbn: StatusBarNotification?) {
        sbn ?: return
        val extras = sbn.notification.extras
        val title = extras.getCharSequence(Notification.EXTRA_TITLE)?.toString() ?: return
        val body = extras.getCharSequence(Notification.EXTRA_TEXT)?.toString() ?: ""

        val data = NotificationData(
            id = sbn.key,
            app_name = sbn.packageName,
            title = title,
            body = body,
            timestamp = sbn.postTime
        )
        LinkClientHolder.client?.sendNotification(data)
    }
}

object LinkClientHolder {
    var client: LinkClient? = null
}
