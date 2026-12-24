package com.example.weathertin

import kotlinx.datetime.LocalDate
import kotlinx.datetime.LocalDateTime
import kotlinx.serialization.Serializable
import kotlin.time.Duration.Companion.hours
import kotlin.time.Duration.Companion.seconds
import kotlin.time.Instant
import kotlinx.datetime.TimeZone
import kotlinx.datetime.toLocalDateTime

@Serializable
data class Place(
    val name: String,
    val region: String = "",
    val country: String = "",
    val latitude: Double,
    val longitude: Double,
) {
    val id: String get() = "$latitude,$longitude"
}

/** All times are local to the place; [utcOffsetSeconds] converts from the real clock. */
@Serializable
data class Forecast(
    val fetchedAt: Long,
    val utcOffsetSeconds: Int,
    val current: Current,
    val hours: List<Hour>,
    val days: List<Day>,
) {
    fun localTime(epochSeconds: Long): LocalDateTime =
        (Instant.fromEpochSeconds(epochSeconds) + utcOffsetSeconds.seconds).toLocalDateTime(TimeZone.UTC)

    /** Hours from the one containing [epochSeconds]; a saved forecast may start in the past. */
    fun upcomingHours(epochSeconds: Long): List<Hour> {
        val hourAgo = localTime(epochSeconds - 1.hours.inWholeSeconds)
        return hours.filter { it.time > hourAgo }
    }

    fun upcomingDays(epochSeconds: Long): List<Day> {
        val today = localTime(epochSeconds).date
        return days.filter { it.date >= today }
    }
}

@Serializable
data class Current(
    val time: LocalDateTime,
    val temperature: Double,
    val feelsLike: Double,
    val humidity: Int,
    val windSpeed: Double,
    val sky: Sky,
    val isDay: Boolean,
)

@Serializable
data class Hour(
    val time: LocalDateTime,
    val temperature: Double,
    val rainChance: Int?,
    val sky: Sky,
    val isDay: Boolean,
)

/** [sunrise] and [sunset] are null where the sun does not cross the horizon that day. */
@Serializable
data class Day(
    val date: LocalDate,
    val low: Double,
    val high: Double,
    val rainChance: Int?,
    val uvIndex: Double?,
    val sunrise: LocalDateTime?,
    val sunset: LocalDateTime?,
    val sky: Sky,
)

enum class Sky {
    CLEAR, PARTLY_CLOUDY, CLOUDY, FOG, DRIZZLE, RAIN, SNOW, THUNDERSTORM;

    companion object {
        /** Maps a WMO weather interpretation code, as documented by Open-Meteo. */
        fun fromWmoCode(code: Int): Sky = when (code) {
            0, 1 -> CLEAR
            2 -> PARTLY_CLOUDY
            3 -> CLOUDY
            45, 48 -> FOG
            51, 53, 55, 56, 57 -> DRIZZLE
            61, 63, 65, 66, 67, 80, 81, 82 -> RAIN
            71, 73, 75, 77, 85, 86 -> SNOW
            95, 96, 99 -> THUNDERSTORM
            else -> CLOUDY
        }
    }
}
