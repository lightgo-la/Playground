package com.example.demo

import androidx.compose.runtime.Composable
import web.audio.AudioContext
import web.audio.AudioContextState
import web.audio.GainNode
import web.audio.OscillatorNode
import web.audio.running
import web.audio.stateChangeEvent
import web.events.addHandler
import kotlin.time.Clock

private const val TONE_SECONDS = 0.25

/** Browsers slow down the timers of a hidden tab, but not the audio clock, so every sound is planned on that. */
private object WebStepAlerts : StepAlerts {
    private val wanted = mutableMapOf<String, List<StepAlert>>()
    private val tones = mutableMapOf<String, List<OscillatorNode>>()

    // Made when a timer starts: browsers allow sound only after a click.
    private val audio by lazy {
        AudioContext().also { it.stateChangeEvent.addHandler { wanted.keys.forEach(::plan) } }
    }

    override fun playCue() = Unit

    override fun schedule(methodId: String, alerts: List<StepAlert>) {
        wanted[methodId] = alerts
        plan(methodId)
    }

    private fun plan(methodId: String) {
        tones.remove(methodId)?.forEach { it.disconnect() }
        val now = Clock.System.now().toEpochMilliseconds()
        val alerts = wanted.getValue(methodId).filter { it.at > now }
        // The audio clock stands still until the device is on. The state change then brings us back here.
        if (alerts.isEmpty() || audio.state != AudioContextState.running) return
        tones[methodId] = alerts.map { tone(audio.currentTime + (it.at - now) / 1000.0) }
    }

    private fun tone(at: Double): OscillatorNode {
        val volume = GainNode(audio)
        volume.gain.setValueAtTime(0.25f, at)
        volume.gain.linearRampToValueAtTime(0f, at + TONE_SECONDS)
        volume.connect(audio.destination)
        return OscillatorNode(audio).apply {
            frequency.value = 880f
            connect(volume)
            start(at)
            stop(at + TONE_SECONDS)
        }
    }
}

@Composable
internal actual fun rememberStepAlerts(): StepAlerts = WebStepAlerts
