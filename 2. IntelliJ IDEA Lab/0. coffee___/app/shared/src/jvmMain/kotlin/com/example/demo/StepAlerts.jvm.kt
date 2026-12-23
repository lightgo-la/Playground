package com.example.demo

import androidx.compose.runtime.Composable
import javax.sound.sampled.AudioFormat
import javax.sound.sampled.AudioSystem
import kotlin.concurrent.thread
import kotlin.math.PI
import kotlin.math.sin

private const val SAMPLE_RATE = 44_100
private const val CUE_SAMPLES = SAMPLE_RATE / 4

/** A 16-bit 880 Hz tone that fades out, so that it does not end in a click. */
private val cue = ByteArray(CUE_SAMPLES * 2).also { bytes ->
    for (i in 0 until CUE_SAMPLES) {
        val fade = 1 - i.toDouble() / CUE_SAMPLES
        val sample = (sin(2 * PI * 880 * i / SAMPLE_RATE) * fade * 8_000).toInt()
        bytes[2 * i] = sample.toByte()
        bytes[2 * i + 1] = (sample shr 8).toByte()
    }
}

private object DesktopStepAlerts : StepAlerts {
    override fun playCue() {
        thread(isDaemon = true, name = "step-cue") {
            val format = AudioFormat(SAMPLE_RATE.toFloat(), 16, 1, true, false)
            try {
                AudioSystem.getSourceDataLine(format).use { line ->
                    line.open(format)
                    line.start()
                    line.write(cue, 0, cue.size)
                    line.drain()
                }
            } catch (_: Exception) {
                // No audio device, or it is busy. The step is still highlighted on screen.
            }
        }
    }
}

@Composable
internal actual fun rememberStepAlerts(): StepAlerts = DesktopStepAlerts
