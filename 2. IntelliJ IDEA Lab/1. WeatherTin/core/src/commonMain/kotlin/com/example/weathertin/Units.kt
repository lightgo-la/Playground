package com.example.weathertin

import kotlinx.serialization.Serializable
import kotlin.math.roundToInt

@Serializable
enum class Units(val temperatureSymbol: String, val windSymbol: String) {
    METRIC("°C", "m/s"),
    IMPERIAL("°F", "mph");

    fun temperature(celsius: Double): Int =
        (if (this == METRIC) celsius else celsius * 9 / 5 + 32).roundToInt()

    fun wind(metersPerSecond: Double): Int =
        (if (this == METRIC) metersPerSecond else metersPerSecond * 2.236936).roundToInt()
}
