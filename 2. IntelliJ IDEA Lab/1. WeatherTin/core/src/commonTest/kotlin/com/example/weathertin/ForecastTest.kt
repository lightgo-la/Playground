package com.example.weathertin

import kotlinx.datetime.LocalDate
import kotlinx.datetime.LocalDateTime
import kotlin.test.Test
import kotlin.test.assertEquals

class ForecastTest {
    private fun hour(time: String) = Hour(LocalDateTime.parse(time), 1.0, 0, Sky.CLEAR, true)
    private fun day(date: String) = Day(LocalDate.parse(date), 0.0, 1.0, 0, 1.0, null, null, Sky.CLEAR)

    // 2026-12-24T11:15:00Z is 20:15 in Seoul.
    private val now = 1_798_110_900L
    private val forecast = Forecast(
        fetchedAt = now,
        utcOffsetSeconds = 32_400,
        current = Current(LocalDateTime.parse("2026-12-24T20:15"), 1.0, 1.0, 50, 1.0, Sky.CLEAR, false),
        hours = listOf("2026-12-24T19:00", "2026-12-24T20:00", "2026-12-24T21:00", "2026-12-25T00:00").map(::hour),
        days = listOf("2026-12-23", "2026-12-24", "2026-12-25").map(::day),
    )

    @Test
    fun convertsTheClockToThePlace() =
        assertEquals(LocalDateTime.parse("2026-12-24T20:15"), forecast.localTime(now))

    @Test
    fun hoursStartWithTheOneInProgress() =
        assertEquals(listOf(20, 21, 0), forecast.upcomingHours(now).map { it.time.hour })

    @Test
    fun daysStartWithToday() {
        assertEquals(listOf(24, 25), forecast.upcomingDays(now).map { it.date.day })
        assertEquals(listOf(25), forecast.upcomingDays(now + 4 * 3600).map { it.date.day })
    }

    @Test
    fun mapsWeatherCodes() {
        val expected = mapOf(
            0 to Sky.CLEAR, 2 to Sky.PARTLY_CLOUDY, 3 to Sky.CLOUDY, 48 to Sky.FOG, 55 to Sky.DRIZZLE,
            67 to Sky.RAIN, 82 to Sky.RAIN, 71 to Sky.SNOW, 86 to Sky.SNOW, 95 to Sky.THUNDERSTORM, 1234 to Sky.CLOUDY,
        )
        assertEquals(expected, expected.mapValues { Sky.fromWmoCode(it.key) })
    }

    @Test
    fun convertsUnits() {
        assertEquals(0, Units.METRIC.temperature(-0.4))
        assertEquals(14, Units.IMPERIAL.temperature(-10.0))
        assertEquals(22, Units.IMPERIAL.wind(10.0))
    }

    @Test
    fun picksColorTones() {
        assertEquals(ColorTone.RAINY, ColorTone.forWeather(Sky.THUNDERSTORM, 30.0))
        assertEquals(ColorTone.SNOWY, ColorTone.forWeather(Sky.SNOW, -5.0))
        assertEquals(ColorTone.COOL, ColorTone.forWeather(Sky.CLOUDY, 26.0))
        assertEquals(ColorTone.DEEP, ColorTone.forWeather(Sky.CLOUDY, 7.9))
        assertEquals(ColorTone.PASTEL, ColorTone.forWeather(Sky.FOG, 8.0))
        assertEquals(ColorTone.FRESH, ColorTone.forWeather(Sky.CLEAR, 17.0))
        assertEquals(ColorTone.EARTHY, ColorTone.forWeather(Sky.PARTLY_CLOUDY, 16.9))
    }

    @Test
    fun picksClothing() = assertEquals(
        listOf(Clothing.LINEN, Clothing.T_SHIRT, Clothing.LONG_SLEEVES, Clothing.JACKET, Clothing.COAT, Clothing.PADDED_COAT),
        listOf(28.0, 23.0, 17.0, 9.0, 3.0, 2.9).map(Clothing::forWeather),
    )

    @Test
    fun picksCoffee() {
        assertEquals(Coffee.DECAF, Coffee.forWeather(Sky.CLEAR, 30.0, 20))
        assertEquals(Coffee.DECAF, Coffee.forWeather(Sky.CLEAR, 10.0, 4))
        assertEquals(Coffee.COLD_BREW, Coffee.forWeather(Sky.RAIN, 28.0, 14))
        assertEquals(Coffee.ICED_LATTE, Coffee.forWeather(Sky.CLEAR, 22.0, 14))
        assertEquals(Coffee.MOCHA, Coffee.forWeather(Sky.SNOW, -3.0, 9))
        assertEquals(Coffee.POUR_OVER, Coffee.forWeather(Sky.RAIN, 15.0, 9))
        assertEquals(Coffee.FLAT_WHITE, Coffee.forWeather(Sky.CLEAR, 3.0, 5))
        assertEquals(Coffee.LATTE, Coffee.forWeather(Sky.CLOUDY, 12.0, 9))
        assertEquals(Coffee.AMERICANO, Coffee.forWeather(Sky.CLEAR, 18.0, 19))
    }
}
