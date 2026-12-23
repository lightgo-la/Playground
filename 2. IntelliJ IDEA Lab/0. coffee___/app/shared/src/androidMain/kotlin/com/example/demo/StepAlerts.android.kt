package com.example.demo

import android.Manifest
import android.annotation.SuppressLint
import android.app.AlarmManager
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.media.AudioManager
import android.media.ToneGenerator
import android.os.Build
import android.os.Handler
import android.os.Looper
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts.RequestPermission
import androidx.compose.runtime.Composable
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.remember
import androidx.compose.ui.platform.LocalContext
import androidx.core.app.NotificationChannelCompat
import androidx.core.app.NotificationCompat
import androidx.core.app.NotificationManagerCompat
import androidx.core.net.toUri
import androidx.lifecycle.compose.LifecycleStartEffect
import com.example.demo.app.shared.R
import demo.app.shared.generated.resources.Res
import demo.app.shared.generated.resources.step_alerts
import org.jetbrains.compose.resources.stringResource

private const val CHANNEL = "steps"
private const val MAX_STEPS = 10
private const val TONE_MILLIS = 300

private var isOnScreen = false

/** Android freezes the app soon after it leaves the screen, so alarms take over from there. */
private class AndroidStepAlerts(private val context: Context, private val askPermission: () -> Unit) : StepAlerts {
    private var asked = false

    override fun playCue() {
        if (isOnScreen) playTone()
    }

    override fun schedule(methodId: String, alerts: List<StepAlert>) {
        val alarms = context.getSystemService(Context.ALARM_SERVICE) as AlarmManager
        for (index in 0 until MAX_STEPS) {
            PendingIntent.getBroadcast(context, 0, intent(methodId, index), PendingIntent.FLAG_NO_CREATE or PendingIntent.FLAG_IMMUTABLE)
                ?.let(alarms::cancel)
        }
        if (alerts.isNotEmpty()) askOnce()
        alerts.forEachIndexed { index, alert ->
            val intent = intent(methodId, index).putExtra("title", alert.title).putExtra("text", alert.text)
            val action = PendingIntent.getBroadcast(context, 0, intent, PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE)
            if (Build.VERSION.SDK_INT < Build.VERSION_CODES.S || alarms.canScheduleExactAlarms()) {
                alarms.setExactAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, alert.at, action)
            } else {
                alarms.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, alert.at, action)
            }
        }
    }

    /** The address keeps the alarms apart: extras do not count when Android compares intents. */
    private fun intent(methodId: String, index: Int) =
        Intent(context, StepAlertReceiver::class.java).setData("step:$methodId/$index".toUri())

    private fun askOnce() {
        if (asked || Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU) return
        asked = true
        if (context.checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED) askPermission()
    }
}

@Composable
internal actual fun rememberStepAlerts(): StepAlerts {
    val context = LocalContext.current.applicationContext
    val permission = rememberLauncherForActivityResult(RequestPermission()) {}
    val channelName = stringResource(Res.string.step_alerts)
    SideEffect {
        if (channelName.isNotEmpty()) {
            NotificationManagerCompat.from(context).createNotificationChannel(
                NotificationChannelCompat.Builder(CHANNEL, NotificationManagerCompat.IMPORTANCE_HIGH)
                    .setName(channelName)
                    .setVibrationEnabled(true)
                    .build(),
            )
        }
    }
    LifecycleStartEffect(context) {
        isOnScreen = true
        NotificationManagerCompat.from(context).cancelAll()
        onStopOrDispose { isOnScreen = false }
    }
    return remember(context) { AndroidStepAlerts(context) { permission.launch(Manifest.permission.POST_NOTIFICATIONS) } }
}

class StepAlertReceiver : BroadcastReceiver() {
    @SuppressLint("MissingPermission") // areNotificationsEnabled() covers it.
    override fun onReceive(context: Context, intent: Intent) {
        if (isOnScreen) return // The app plays the sound itself.

        val notifications = NotificationManagerCompat.from(context)
        if (!notifications.areNotificationsEnabled()) {
            val result = goAsync()
            playTone(onEnd = result::finish)
            return
        }
        val open = context.packageManager.getLaunchIntentForPackage(context.packageName)
        val notification = NotificationCompat.Builder(context, CHANNEL)
            .setSmallIcon(R.drawable.ic_step)
            .setContentTitle(intent.getStringExtra("title"))
            .setContentText(intent.getStringExtra("text"))
            .setContentIntent(open?.let { PendingIntent.getActivity(context, 0, it, PendingIntent.FLAG_IMMUTABLE) })
            .setPriority(NotificationCompat.PRIORITY_HIGH)
            .setCategory(NotificationCompat.CATEGORY_ALARM)
            .setDefaults(NotificationCompat.DEFAULT_ALL)
            .setAutoCancel(true)
            .build()
        // One notification per method: each step replaces the one before.
        notifications.notify(intent.data?.schemeSpecificPart?.substringBefore('/'), 0, notification)
    }
}

private fun playTone(onEnd: () -> Unit = {}) {
    // The constructor throws when no audio track is free. The notification stream respects silent mode.
    val tone = runCatching { ToneGenerator(AudioManager.STREAM_NOTIFICATION, ToneGenerator.MAX_VOLUME) }.getOrNull() ?: return onEnd()
    tone.startTone(ToneGenerator.TONE_PROP_BEEP2, TONE_MILLIS)
    Handler(Looper.getMainLooper()).postDelayed({ tone.release(); onEnd() }, 2L * TONE_MILLIS)
}
