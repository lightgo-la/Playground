package com.example.weathertin

import io.ktor.client.request.get
import io.ktor.client.request.header
import io.ktor.client.statement.bodyAsText
import io.ktor.http.HttpStatusCode
import io.ktor.server.testing.ApplicationTestBuilder
import io.ktor.server.testing.testApplication
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.async
import kotlinx.coroutines.cancelAndJoin
import kotlinx.coroutines.launch
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import kotlinx.datetime.LocalDateTime
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith

@OptIn(ExperimentalCoroutinesApi::class)
class ApplicationTest {
    // An accented name, so that the test also covers the encoding.
    private val zurich = Place("Zürich", latitude = 47.367, longitude = 8.55)
    private val forecast = Forecast(
        5, 0, Current(LocalDateTime.parse("2026-12-24T12:00"), 1.0, 0.0, 40, 2.0, Sky.RAIN, true), emptyList(), emptyList(),
    )

    private inner class FakeSource : WeatherSource {
        val calls = mutableListOf<String>()
        var failing = false
        var gate: CompletableDeferred<Unit>? = null

        override suspend fun search(query: String): List<Place> {
            calls += query
            return listOf(zurich)
        }

        override suspend fun forecast(latitude: Double, longitude: Double): Forecast {
            calls += "$latitude,$longitude"
            gate?.await()
            if (failing) throw WeatherException(WeatherException.Reason.REJECTED)
            return forecast
        }
    }

    private fun serve(source: WeatherSource, test: suspend ApplicationTestBuilder.() -> Unit) = testApplication {
        application { module(source) }
        test()
    }

    @Test
    fun theAppsOwnClientReadsTheServer() = serve(FakeSource()) {
        val app = ServerSource(client, "/")
        assertEquals(zurich, app.search(zurich.name).single())
        assertEquals(forecast, app.forecast(37.5, 127.0))
    }

    @Test
    fun rejectsBadParameters() = serve(FakeSource()) {
        for (path in listOf(
            "/api/places", "/api/places?q=%20", "/api/forecast?lat=1",
            "/api/forecast?lat=91&lon=0", "/api/forecast?lat=0&lon=181", "/api/forecast?lat=NaN&lon=0",
        )) assertEquals(HttpStatusCode.BadRequest, client.get(path).status, path)
    }

    @Test
    fun upstreamFailureIsABadGateway() = serve(FakeSource().apply { failing = true }) {
        val response = client.get("/api/forecast?lat=1&lon=1")
        assertEquals(HttpStatusCode.BadGateway, response.status)
        assertEquals("""{"error":"weather service unavailable"}""", response.bodyAsText())
    }

    @Test
    fun webPagesMayReadIt() = serve(FakeSource()) {
        val response = client.get("/health") { header("Origin", "http://localhost:8081") }
        assertEquals("*", response.headers["Access-Control-Allow-Origin"])
    }

    @Test
    fun cacheExpiresAndRoundsCoordinates() = runTest {
        var now = 0L
        val source = FakeSource()
        val cached = CachedSource(source) { now }
        cached.forecast(37.561, 126.98)
        cached.forecast(37.5649, 126.98)
        now = 599
        cached.forecast(37.56, 126.98)
        assertEquals(listOf("37.56,126.98"), source.calls)
        now = 600
        cached.forecast(37.56, 126.98)
        assertEquals(2, source.calls.size)
    }

    @Test
    fun failuresAreNotCached() = runTest {
        val source = FakeSource().apply { failing = true }
        val cached = CachedSource(source)
        assertFailsWith<WeatherException> { cached.forecast(1.0, 1.0) }
        source.failing = false
        assertEquals(forecast, cached.forecast(1.0, 1.0))
    }

    @Test
    fun simultaneousRequestsShareOneCall() = runTest {
        val source = FakeSource().apply { gate = CompletableDeferred() }
        val cached = CachedSource(source)
        val answers = List(5) { async { cached.forecast(1.0, 1.0) } }
        runCurrent()
        source.gate!!.complete(Unit)
        answers.forEach { assertEquals(forecast, it.await()) }
        assertEquals(1, source.calls.size)
    }

    @Test
    fun aCallerThatHangsUpDoesNotStopTheOthers() = runTest {
        val source = FakeSource().apply { gate = CompletableDeferred() }
        val cached = CachedSource(source)
        val first = launch { cached.forecast(1.0, 1.0) }
        runCurrent()
        val waiting = async { cached.forecast(1.0, 1.0) }
        runCurrent()
        first.cancelAndJoin()
        source.gate!!.complete(Unit)
        assertEquals(forecast, waiting.await())
        assertEquals(1, source.calls.size)
    }
}
