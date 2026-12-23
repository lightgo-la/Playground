package com.example.demo

import demo.app.shared.generated.resources.*
import org.jetbrains.compose.resources.StringArrayResource
import org.jetbrains.compose.resources.StringResource
import kotlin.math.roundToInt

enum class Strength(val label: StringResource) {
    MILD(Res.string.mild),
    REGULAR(Res.string.regular),
    STRONG(Res.string.strong),
}

/** [pourShare] is the share of the total water that should be in the brewer when the step ends. */
class TimedStep(
    val text: StringResource,
    val endSecond: Int,
    val pourShare: Double? = null,
)

class BrewMethod(
    val id: String,
    val name: StringResource,
    val summary: StringResource,
    val grind: StringResource,
    val temperature: StringResource,
    val time: StringResource,
    val doses: IntRange,
    val defaultDose: Int,
    /** Grams of water per gram of coffee. */
    val ratios: Map<Strength, Double>,
    val prep: StringArrayResource,
    val finish: StringArrayResource,
    val timedSteps: List<TimedStep> = emptyList(),
    val note: StringResource? = null,
    /** Espresso is measured by what lands in the cup, not by the water that goes in. */
    val measuresYield: Boolean = false,
) {
    val totalSeconds: Int get() = timedSteps.lastOrNull()?.endSecond ?: 0

    fun water(dose: Int, strength: Strength): Int = (dose * ratios.getValue(strength)).roundToInt()

    /**
     * When the timer stops by itself. An espresso is done when the cup is full, not at a set time,
     * so its timer runs on for another minute and shows how long the shot really took.
     */
    val timerLimitSeconds: Int get() = totalSeconds + if (measuresYield) 60 else 0

    /** When something new begins: each later step, and the end. Only the scale can tell that an espresso is done. */
    val cueSeconds: List<Int> get() = timedSteps.map { it.endSecond }.dropLast(if (measuresYield) 1 else 0)

    /** Index of the step under way, or `timedSteps.size` once the brew is over. */
    fun stepAt(second: Int): Int {
        val step = timedSteps.indexOfFirst { second < it.endSecond }
        return when {
            step >= 0 -> step
            measuresYield -> timedSteps.lastIndex
            else -> timedSteps.size
        }
    }

    fun startOf(step: Int): Int = if (step == 0) 0 else timedSteps[step - 1].endSecond
}

private fun ratios(mild: Double, regular: Double, strong: Double) =
    mapOf(Strength.MILD to mild, Strength.REGULAR to regular, Strength.STRONG to strong)

val brewMethods = listOf(
    BrewMethod(
        id = "drip_bag",
        name = Res.string.drip_bag,
        summary = Res.string.drip_bag_summary,
        grind = Res.string.drip_bag_grind,
        temperature = Res.string.drip_bag_temperature,
        time = Res.string.drip_bag_time,
        doses = 8..12,
        defaultDose = 10,
        ratios = ratios(17.0, 15.0, 13.0),
        prep = Res.array.drip_bag_prep,
        timedSteps = listOf(
            TimedStep(Res.string.drip_bag_bloom, 20, 0.2),
            TimedStep(Res.string.drip_bag_pour_1, 50, 0.6),
            TimedStep(Res.string.drip_bag_pour_2, 80, 1.0),
            TimedStep(Res.string.drip_bag_drain, 120),
        ),
        finish = Res.array.drip_bag_finish,
    ),
    BrewMethod(
        id = "pour_over",
        name = Res.string.pour_over,
        summary = Res.string.pour_over_summary,
        grind = Res.string.pour_over_grind,
        temperature = Res.string.pour_over_temperature,
        time = Res.string.pour_over_time,
        doses = 10..30,
        defaultDose = 15,
        ratios = ratios(17.0, 16.0, 15.0),
        prep = Res.array.pour_over_prep,
        timedSteps = listOf(
            TimedStep(Res.string.pour_over_bloom, 40, 0.2),
            TimedStep(Res.string.pour_over_pour_1, 80, 0.6),
            TimedStep(Res.string.pour_over_pour_2, 120, 1.0),
            TimedStep(Res.string.pour_over_drain, 180),
        ),
        finish = Res.array.pour_over_finish,
    ),
    BrewMethod(
        id = "french_press",
        name = Res.string.french_press,
        summary = Res.string.french_press_summary,
        grind = Res.string.french_press_grind,
        temperature = Res.string.french_press_temperature,
        time = Res.string.french_press_time,
        doses = 12..50,
        defaultDose = 20,
        ratios = ratios(17.0, 15.0, 13.0),
        prep = Res.array.french_press_prep,
        timedSteps = listOf(
            TimedStep(Res.string.french_press_pour, 30, 1.0),
            TimedStep(Res.string.french_press_steep, 240),
            TimedStep(Res.string.french_press_press, 270),
        ),
        finish = Res.array.french_press_finish,
    ),
    BrewMethod(
        id = "aeropress",
        name = Res.string.aeropress,
        summary = Res.string.aeropress_summary,
        grind = Res.string.aeropress_grind,
        temperature = Res.string.aeropress_temperature,
        time = Res.string.aeropress_time,
        // The chamber holds 10 oz (296 ml) in all, and the coffee and the stirring need some of it.
        doses = 11..18,
        defaultDose = 15,
        ratios = ratios(14.0, 13.0, 12.0),
        prep = Res.array.aeropress_prep,
        timedSteps = listOf(
            TimedStep(Res.string.aeropress_pour, 20, 1.0),
            TimedStep(Res.string.aeropress_steep, 90),
            TimedStep(Res.string.aeropress_press, 120),
        ),
        finish = Res.array.aeropress_finish,
    ),
    BrewMethod(
        id = "moka_pot",
        name = Res.string.moka_pot,
        summary = Res.string.moka_pot_summary,
        grind = Res.string.moka_pot_grind,
        temperature = Res.string.moka_pot_temperature,
        time = Res.string.moka_pot_time,
        doses = 6..30,
        defaultDose = 16,
        ratios = mapOf(Strength.REGULAR to 8.0),
        prep = Res.array.moka_pot_prep,
        finish = Res.array.moka_pot_finish,
        note = Res.string.moka_pot_note,
    ),
    BrewMethod(
        id = "espresso",
        name = Res.string.espresso,
        summary = Res.string.espresso_summary,
        grind = Res.string.espresso_grind,
        temperature = Res.string.espresso_temperature,
        time = Res.string.espresso_time,
        doses = 14..20,
        defaultDose = 18,
        ratios = ratios(2.5, 2.0, 1.5),
        prep = Res.array.espresso_prep,
        timedSteps = listOf(
            TimedStep(Res.string.espresso_first_drops, 8),
            TimedStep(Res.string.espresso_flow, 28, 1.0),
        ),
        finish = Res.array.espresso_finish,
        measuresYield = true,
    ),
    BrewMethod(
        id = "cold_brew",
        name = Res.string.cold_brew,
        summary = Res.string.cold_brew_summary,
        grind = Res.string.cold_brew_grind,
        temperature = Res.string.cold_brew_temperature,
        time = Res.string.cold_brew_time,
        doses = 40..120,
        defaultDose = 60,
        ratios = ratios(10.0, 8.0, 6.0),
        prep = Res.array.cold_brew_prep,
        finish = Res.array.cold_brew_finish,
        note = Res.string.cold_brew_note,
    ),
)
