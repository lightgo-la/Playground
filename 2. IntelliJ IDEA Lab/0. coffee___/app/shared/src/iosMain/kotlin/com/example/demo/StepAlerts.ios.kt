package com.example.demo

import androidx.compose.runtime.Composable
import platform.AudioToolbox.AudioServicesPlaySystemSound
import platform.UIKit.UIApplication
import platform.UIKit.UIApplicationState
import platform.UserNotifications.UNAuthorizationOptionAlert
import platform.UserNotifications.UNAuthorizationOptionSound
import platform.UserNotifications.UNMutableNotificationContent
import platform.UserNotifications.UNNotificationRequest
import platform.UserNotifications.UNNotificationSound
import platform.UserNotifications.UNTimeIntervalNotificationTrigger
import platform.UserNotifications.UNUserNotificationCenter
import platform.darwin.dispatch_async
import platform.darwin.dispatch_get_main_queue
import kotlin.time.Clock

private const val TINK = 1057u
private const val MAX_STEPS = 10

/** iOS stops the app soon after it leaves the screen, and shows notifications only while it is not on screen. */
private object IosStepAlerts : StepAlerts {
    private val center get() = UNUserNotificationCenter.currentNotificationCenter()
    private val latest = mutableMapOf<String, List<StepAlert>>()

    override fun playCue() {
        if (UIApplication.sharedApplication.applicationState != UIApplicationState.UIApplicationStateBackground) {
            AudioServicesPlaySystemSound(TINK)
        }
    }

    override fun schedule(methodId: String, alerts: List<StepAlert>) {
        latest[methodId] = alerts
        center.removePendingNotificationRequestsWithIdentifiers(List(MAX_STEPS) { "$methodId/$it" })
        if (alerts.isEmpty()) return
        center.requestAuthorizationWithOptions(UNAuthorizationOptionAlert or UNAuthorizationOptionSound) { granted, _ ->
            dispatch_async(dispatch_get_main_queue()) {
                // The timer may have been stopped while the permission question was open.
                if (granted && latest[methodId] === alerts) add(methodId, alerts)
            }
        }
    }

    private fun add(methodId: String, alerts: List<StepAlert>) {
        val now = Clock.System.now().toEpochMilliseconds()
        alerts.forEachIndexed { index, alert ->
            if (alert.at <= now) return@forEachIndexed
            val content = UNMutableNotificationContent().apply {
                setTitle(alert.title)
                setBody(alert.text)
                setSound(UNNotificationSound.defaultSound)
            }
            val trigger = UNTimeIntervalNotificationTrigger.triggerWithTimeInterval((alert.at - now) / 1000.0, repeats = false)
            center.addNotificationRequest(UNNotificationRequest.requestWithIdentifier("$methodId/$index", content, trigger), null)
        }
    }
}

@Composable
internal actual fun rememberStepAlerts(): StepAlerts = IosStepAlerts
