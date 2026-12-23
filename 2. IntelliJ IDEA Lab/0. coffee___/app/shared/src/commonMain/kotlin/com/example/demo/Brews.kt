package com.example.demo

import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.saveable.listSaver

/** How one method is being brewed. */
internal data class Brew(
    val dose: Int,
    val strength: Strength = Strength.REGULAR,
    val stopwatch: Stopwatch = Stopwatch(),
)

/** Every brew, kept above the screens so that a timer goes on whichever screen is open. */
internal class Brews {
    private val changed = mutableStateMapOf<String, Brew>()

    operator fun get(method: BrewMethod): Brew = changed[method.id] ?: Brew(method.defaultDose)

    operator fun set(method: BrewMethod, brew: Brew) {
        changed[method.id] = brew
    }

    companion object {
        val Saver = listSaver<Brews, Any?>(
            save = { brews ->
                brews.changed.flatMap { (id, brew) ->
                    listOf(id, brew.dose, brew.strength.name, brew.stopwatch.banked, brew.stopwatch.startedAt)
                }
            },
            restore = { saved ->
                Brews().apply {
                    saved.chunked(5).forEach { (id, dose, strength, banked, startedAt) ->
                        changed[id as String] =
                            Brew(dose as Int, Strength.valueOf(strength as String), Stopwatch(banked as Long, startedAt as Long?))
                    }
                }
            },
        )
    }
}
