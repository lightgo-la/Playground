package com.example.weathertin

import io.ktor.client.HttpClient
import kotlinx.datetime.LocalDate
import kotlinx.datetime.LocalDateTime
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlin.math.abs
import kotlin.time.Clock

/** Reads directly from open-meteo.com, which needs no key for non-commercial use. */
class OpenMeteoSource(
    private val client: HttpClient,
    private val now: () -> Long = { Clock.System.now().epochSeconds },
) : WeatherSource {

    override suspend fun search(query: String): List<Place> {
        val name = query.trim()
        if (name.isEmpty()) return emptyList()
        val builtIn = KoreanCities.find(name)
        val found = try {
            client.fetch<GeocodingResponse>(
                "https://geocoding-api.open-meteo.com/v1/search",
                mapOf("name" to name, "count" to 10, "language" to "en", "format" to "json"),
            ).results
        } catch (e: WeatherException) {
            if (builtIn.isEmpty()) throw e
            emptyList()
        }
        // The index also holds mountains, islands and airports; PPL* are populated places.
        val towns = found.filter { it.featureCode.startsWith("PPL") }.map { it.toPlace() }
        return builtIn + towns.filter { town -> builtIn.none { it.isNear(town) } }
    }

    override suspend fun forecast(latitude: Double, longitude: Double): Forecast {
        val response = client.fetch<ForecastResponse>(
            "https://api.open-meteo.com/v1/forecast",
            mapOf(
                "latitude" to latitude,
                "longitude" to longitude,
                "current" to "temperature_2m,apparent_temperature,relative_humidity_2m,is_day,weather_code,wind_speed_10m",
                "hourly" to "temperature_2m,precipitation_probability,weather_code,is_day",
                "daily" to "weather_code,temperature_2m_max,temperature_2m_min,sunrise,sunset,uv_index_max,precipitation_probability_max",
                "wind_speed_unit" to "ms",
                "timezone" to "auto",
                "forecast_days" to 7,
                "forecast_hours" to 24,
            ),
        )
        return try {
            response.toForecast(now())
        } catch (e: IndexOutOfBoundsException) {
            throw WeatherException(WeatherException.Reason.UNREADABLE, e)
        }
    }
}

private fun Place.isNear(other: Place): Boolean =
    abs(latitude - other.latitude) < 0.1 && abs(longitude - other.longitude) < 0.1

@Serializable
private class GeocodingResponse(val results: List<Result> = emptyList()) {
    @Serializable
    class Result(
        val name: String,
        val latitude: Double,
        val longitude: Double,
        @SerialName("feature_code") val featureCode: String = "",
        val country: String = "",
        val admin1: String = "",
    ) {
        fun toPlace() = Place(name, admin1.takeIf { it != name }.orEmpty(), country, latitude, longitude)
    }
}

@Serializable
private class ForecastResponse(
    @SerialName("utc_offset_seconds") val utcOffsetSeconds: Int,
    val current: CurrentValues,
    val hourly: HourlyValues,
    val daily: DailyValues,
) {
    @Serializable
    class CurrentValues(
        val time: LocalDateTime,
        @SerialName("temperature_2m") val temperature: Double,
        @SerialName("apparent_temperature") val feelsLike: Double,
        @SerialName("relative_humidity_2m") val humidity: Int,
        @SerialName("wind_speed_10m") val windSpeed: Double,
        @SerialName("weather_code") val code: Int,
        @SerialName("is_day") val isDay: Int,
    )

    // A model that does not cover a place or a time sends null for the value.
    @Serializable
    class HourlyValues(
        val time: List<LocalDateTime>,
        @SerialName("temperature_2m") val temperature: List<Double?>,
        @SerialName("precipitation_probability") val rainChance: List<Int?>,
        @SerialName("weather_code") val code: List<Int?>,
        @SerialName("is_day") val isDay: List<Int?>,
    )

    @Serializable
    class DailyValues(
        val time: List<LocalDate>,
        @SerialName("weather_code") val code: List<Int?>,
        @SerialName("temperature_2m_max") val high: List<Double?>,
        @SerialName("temperature_2m_min") val low: List<Double?>,
        val sunrise: List<LocalDateTime?>,
        val sunset: List<LocalDateTime?>,
        @SerialName("uv_index_max") val uvIndex: List<Double?>,
        @SerialName("precipitation_probability_max") val rainChance: List<Int?>,
    )

    fun toForecast(fetchedAt: Long) = Forecast(
        fetchedAt = fetchedAt,
        utcOffsetSeconds = utcOffsetSeconds,
        current = Current(
            time = current.time,
            temperature = current.temperature,
            feelsLike = current.feelsLike,
            humidity = current.humidity,
            windSpeed = current.windSpeed,
            sky = Sky.fromWmoCode(current.code),
            isDay = current.isDay == 1,
        ),
        hours = hourly.time.mapIndexedNotNull { i, time ->
            Hour(
                time = time,
                temperature = hourly.temperature[i] ?: return@mapIndexedNotNull null,
                rainChance = hourly.rainChance[i],
                sky = Sky.fromWmoCode(hourly.code[i] ?: return@mapIndexedNotNull null),
                isDay = hourly.isDay[i] == 1,
            )
        },
        days = daily.time.mapIndexedNotNull { i, date ->
            val sunrise = daily.sunrise[i]
            val sunset = daily.sunset[i]
            // Polar night and polar day arrive as midnight for both, or as midnight to midnight.
            val sunMoves = sunrise != null && sunset != null && sunrise.date == sunset.date && sunrise != sunset
            Day(
                date = date,
                low = daily.low[i] ?: return@mapIndexedNotNull null,
                high = daily.high[i] ?: return@mapIndexedNotNull null,
                rainChance = daily.rainChance[i],
                uvIndex = daily.uvIndex[i],
                sunrise = sunrise.takeIf { sunMoves },
                sunset = sunset.takeIf { sunMoves },
                sky = Sky.fromWmoCode(daily.code[i] ?: return@mapIndexedNotNull null),
            )
        },
    )
}
