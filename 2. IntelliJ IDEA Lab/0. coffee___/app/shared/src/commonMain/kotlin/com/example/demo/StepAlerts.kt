package com.example.demo

import androidx.compose.runtime.*
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalHapticFeedback
import demo.app.shared.generated.resources.Res
import demo.app.shared.generated.resources.timer_done
import kotlinx.coroutines.delay
import org.jetbrains.compose.resources.stringResource
import kotlin.time.Clock

/** Says at [at], in epoch milliseconds, that a step begins. */
internal class StepAlert(val at: Long, val title: String, val text: String)

internal interface StepAlerts {
    /** Called when a step begins, as long as the app runs. Plays a short sound, unless [schedule] takes care of it. */
    fun playCue()

    /** Replaces what is planned for one method. Only needed where the app is stopped or slowed down in the background. */
    fun schedule(methodId: String, alerts: List<StepAlert>) {}
}

@Composable
internal expect fun rememberStepAlerts(): StepAlerts

/** The time in epoch milliseconds, and the alerts. Tests replace both. */
internal val LocalNow = staticCompositionLocalOf<() -> Long> { { Clock.System.now().toEpochMilliseconds() } }
internal val LocalStepAlerts = staticCompositionLocalOf<StepAlerts?> { null }

/** Watches one timer: tells when a step begins, and stops the timer at its limit. Shows nothing. */
@Composable
internal fun TimerWatch(method: BrewMethod, brews: Brews, soundOn: Boolean, alerts: StepAlerts) {
    val now = LocalNow.current
    val haptics = LocalHapticFeedback.current
    val currentSoundOn by rememberUpdatedState(soundOn)
    val brew = brews[method]

    LaunchedEffect(brew.stopwatch) {
        val limit = method.timerLimitSeconds * 1000L
        var step = method.stepAt((brews[method].stopwatch.elapsed(now()) / 1000).toInt())
        // Asked again on every tick: a reset may come while this waits.
        while (brews[method].stopwatch.isRunning) {
            val time = now()
            val current = brews[method]
            val elapsed = current.stopwatch.elapsed(time)
            val newStep = method.stepAt((elapsed / 1000).toInt())
            if (newStep != step) {
                step = newStep
                if (currentSoundOn) {
                    alerts.playCue()
                    haptics.performHapticFeedback(HapticFeedbackType.LongPress)
                }
            }
            if (elapsed >= limit) brews[method] = current.copy(stopwatch = current.stopwatch.pause(time, limit))
            delay(100)
        }
    }

    val name = stringResource(method.name)
    val water = method.water(brew.dose, brew.strength)
    val titles = method.timedSteps.map { step -> listOfNotNull(name, method.pourTarget(step, water)).joinToString(" · ") } + name
    val texts = method.timedSteps.map { stringResource(it.text) } + stringResource(Res.string.timer_done)

    LaunchedEffect(brew.stopwatch, soundOn, titles, texts) {
        val time = now()
        val planned = if (soundOn && brew.stopwatch.isRunning) {
            val started = time - brew.stopwatch.elapsed(time)
            method.cueSeconds.mapIndexed { index, second -> StepAlert(started + second * 1000L, titles[index + 1], texts[index + 1]) }
        } else {
            emptyList()
        }
        alerts.schedule(method.id, planned.filter { it.at > time })
    }
}
