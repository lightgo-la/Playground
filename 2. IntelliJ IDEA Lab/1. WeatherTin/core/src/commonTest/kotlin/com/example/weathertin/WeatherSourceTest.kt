package com.example.weathertin

import io.ktor.client.HttpClient
import io.ktor.client.engine.mock.MockEngine
import io.ktor.client.engine.mock.respond
import io.ktor.http.HttpStatusCode
import kotlinx.coroutines.test.runTest
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith
import kotlin.test.assertNull

class WeatherSourceTest {
    private fun source(body: String, status: HttpStatusCode = HttpStatusCode.OK) =
        OpenMeteoSource(HttpClient(MockEngine { respond(body, status) })) { 1000L }

    @Test
    fun readsAForecastWithGapsAndPolarNight() = runTest {
        val forecast = source(FORECAST).forecast(78.22, 15.65)
        assertEquals(1000L, forecast.fetchedAt)
        assertEquals(3600, forecast.utcOffsetSeconds)
        assertEquals(-3.5, forecast.current.feelsLike)
        assertEquals(false, forecast.current.isDay)
        assertEquals(listOf(12), forecast.hours.map { it.time.hour }, "the hour without a temperature is skipped")
        assertNull(forecast.hours.single().rainChance)
        assertNull(forecast.days[0].sunrise)
        assertEquals(7, forecast.days[1].sunrise?.hour)
        assertEquals(Sky.SNOW, forecast.days[1].sky)
    }

    @Test
    fun reportsWhyAForecastFailed() = runTest {
        suspend fun reason(source: WeatherSource) =
            assertFailsWith<WeatherException> { source.forecast(1.0, 1.0) }.reason
        assertEquals(WeatherException.Reason.REJECTED, reason(source("{}", HttpStatusCode.TooManyRequests)))
        assertEquals(WeatherException.Reason.UNREADABLE, reason(source("<html>")))
        assertEquals(WeatherException.Reason.UNREADABLE, reason(source(FORECAST.replace("[2.0,null]", "[2.0]"))))
        val offline = OpenMeteoSource(HttpClient(MockEngine { throw Error("Fail to fetch") }))
        assertEquals(WeatherException.Reason.UNREACHABLE, reason(offline))
    }

    @Test
    fun koreanCitiesComeFirstAndOnlyTownsFollow() = runTest {
        val body = """{"results":[
            {"name":"Busan","latitude":37.04,"longitude":128.06,"feature_code":"MT"},
            {"name":"Busan-si","latitude":35.10168,"longitude":129.03004,"feature_code":"PPLA"},
            {"name":"Busano","latitude":45.33,"longitude":8.6,"feature_code":"PPL","country":"Italy"}]}"""
        assertEquals(listOf("Busan", "Busano"), source(body).search(" busan ").map { it.name })
    }

    @Test
    fun koreanCitiesAreFoundWithoutTheNetwork() = runTest {
        val broken = source("", HttpStatusCode.InternalServerError)
        assertEquals(listOf("Seoul"), broken.search("seou").map { it.name })
        assertFailsWith<WeatherException> { broken.search("Paris") }
    }

    @Test
    fun noMatchIsAnEmptyList() = runTest {
        assertEquals(emptyList(), source("""{"generationtime_ms":0.1}""").search("zzzz"))
    }

    private companion object {
        const val FORECAST = """{"utc_offset_seconds":3600,
            "current":{"time":"2026-12-24T12:15","interval":900,"temperature_2m":1.5,"apparent_temperature":-3.5,
              "relative_humidity_2m":54,"is_day":0,"weather_code":2,"wind_speed_10m":4.2},
            "hourly":{"time":["2026-12-24T12:00","2026-12-24T13:00"],"temperature_2m":[2.0,null],
              "precipitation_probability":[null,3],"weather_code":[2,3],"is_day":[0,0]},
            "daily":{"time":["2026-12-24","2026-12-25"],"weather_code":[3,71],"temperature_2m_max":[5.5,1.5],
              "temperature_2m_min":[-2.3,-10.9],"sunrise":["2026-12-24T00:00","2026-12-25T07:44"],
              "sunset":["2026-12-24T00:00","2026-12-25T17:19"],"uv_index_max":[0.0,2.75],
              "precipitation_probability_max":[33,null]}}"""
    }
}
