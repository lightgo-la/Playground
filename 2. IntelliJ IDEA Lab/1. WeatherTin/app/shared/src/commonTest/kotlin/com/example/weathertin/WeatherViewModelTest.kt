package com.example.weathertin

import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.advanceTimeBy
import kotlinx.coroutines.test.advanceUntilIdle
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import kotlinx.datetime.LocalDateTime
import kotlin.test.AfterTest
import kotlin.test.BeforeTest
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNull
import kotlin.test.assertTrue

@OptIn(ExperimentalCoroutinesApi::class)
class WeatherViewModelTest {
    private val dispatcher = StandardTestDispatcher()
    private val seoul = Place("Seoul", latitude = 37.5, longitude = 127.5)
    private val paris = Place("Paris", latitude = 48.5, longitude = 2.5)
    private var now = 10_000L

    private inner class FakeSource(val label: String = "") : WeatherSource {
        val calls = mutableListOf<String>()
        var failure: WeatherException? = null
        var gate: CompletableDeferred<Unit>? = null

        override suspend fun search(query: String): List<Place> {
            calls += "search $query"
            failure?.let { throw it }
            return listOf(paris)
        }

        override suspend fun forecast(latitude: Double, longitude: Double): Forecast {
            calls += "forecast $latitude"
            gate?.await()
            failure?.let { throw it }
            val current = Current(LocalDateTime(2026, 12, 24, 12, 0), latitude, 0.0, 50, 1.0, Sky.CLEAR, true)
            return Forecast(now, 0, current, emptyList(), emptyList())
        }
    }

    private val source = FakeSource()
    private val store = MemoryStore()
    private fun model(store: StateStore = this.store) = WeatherViewModel(store, { source }, { now })
    private fun test(body: suspend TestScope.() -> Unit) = runTest(dispatcher) { body() }

    @BeforeTest
    fun setUp() = Dispatchers.setMain(dispatcher)

    @AfterTest
    fun tearDown() = Dispatchers.resetMain()

    @Test
    fun addedPlacesSurviveARestart() = test {
        val first = model()
        first.add(seoul)
        first.add(paris)
        first.add(paris)
        first.changeSettings(Units.IMPERIAL, "")
        advanceUntilIdle()

        val saved = model().state.value.saved
        assertEquals(listOf(seoul, paris), saved.places)
        assertEquals(paris, saved.selected)
        assertEquals(Units.IMPERIAL, saved.units)
        assertEquals(48.5, saved.forecasts[paris.id]?.current?.temperature)
    }

    @Test
    fun placesSavedUnderAnotherNameReturnInEnglish() {
        val seoul = KoreanCities.find("Seoul").single()
        val old = SavedState(listOf(seoul.copy(name = "S\u00E9oul", country = "Cor\u00E9e"), paris), selectedId = seoul.id)
        val saved = model(MemoryStore(WeatherJson.encodeToString(old))).state.value.saved
        assertEquals(listOf(seoul, paris), saved.places)
        assertEquals(seoul, saved.selected)
    }

    @Test
    fun unreadableOrBlockedStorageDoesNotStopTheApp() = test {
        assertEquals(SavedState(), model(MemoryStore("{broken")).state.value.saved)
        val blocked = object : StateStore {
            override fun read(): String? = error("blocked")
            override fun write(state: String) = error("full")
        }
        val model = model(blocked)
        model.add(seoul)
        advanceUntilIdle()
        assertEquals(seoul, model.state.value.saved.selected)
    }

    @Test
    fun onlyOldForecastsAreRefreshed() = test {
        val model = model()
        model.add(seoul)
        advanceUntilIdle()
        now += 599
        model.refreshStale()
        advanceUntilIdle()
        assertEquals(1, source.calls.size)
        now += 1
        model.refreshStale()
        advanceUntilIdle()
        assertEquals(2, source.calls.size)
        now -= 5_000 // the device clock was set back
        model.refreshStale()
        advanceUntilIdle()
        assertEquals(3, source.calls.size)
    }

    @Test
    fun aFailedRefreshKeepsTheOldForecastAndRecovers() = test {
        val model = model()
        model.add(seoul)
        advanceUntilIdle()
        source.failure = WeatherException(WeatherException.Reason.UNREACHABLE)
        model.refresh(seoul)
        advanceUntilIdle()
        assertEquals(WeatherException.Reason.UNREACHABLE, model.state.value.errors[seoul.id])
        assertTrue(seoul.id in model.state.value.saved.forecasts)
        assertTrue(model.state.value.loading.isEmpty())
        source.failure = null
        model.refresh(seoul)
        advanceUntilIdle()
        assertTrue(model.state.value.errors.isEmpty())
    }

    @Test
    fun aRemovedPlaceDoesNotComeBackWhenItsForecastArrives() = test {
        val gate = CompletableDeferred<Unit>()
        source.gate = gate
        val model = model()
        model.add(paris)
        model.add(seoul)
        advanceTimeBy(1)
        model.remove(seoul)
        gate.complete(Unit)
        advanceUntilIdle()
        assertEquals(setOf(paris.id), model.state.value.saved.forecasts.keys)
        assertEquals(paris, model.state.value.saved.selected)
        assertTrue(model.state.value.loading.isEmpty())
    }

    @Test
    fun typingSearchesOnceForTheLastText() = test {
        val model = model()
        for (text in listOf("P", "Pa", "Par ")) model.search(text)
        assertTrue(model.state.value.search.loading)
        advanceUntilIdle()
        assertEquals(listOf("search Par"), source.calls)
        assertEquals(listOf(paris), model.state.value.search.results)
        model.search("x")
        model.search(" ")
        advanceUntilIdle()
        assertNull(model.state.value.search.results)
        assertEquals(1, source.calls.size)
    }

    @Test
    fun aFailedSearchIsReported() = test {
        source.failure = WeatherException(WeatherException.Reason.REJECTED)
        val model = model()
        model.search("Paris")
        advanceUntilIdle()
        assertTrue(model.state.value.search.failed)
        assertNull(model.state.value.search.results)
    }

    @Test
    fun changingTheServerReloadsFromIt() = test {
        val sources = mapOf("" to FakeSource("direct"), "http://pc:8080" to FakeSource("server"))
        val model = WeatherViewModel(store, { sources.getValue(it) }, { now })
        model.add(seoul)
        advanceUntilIdle()
        model.changeSettings(Units.METRIC, "http://pc:8080")
        advanceUntilIdle()
        assertEquals(1, sources.getValue("").calls.size)
        assertEquals(1, sources.getValue("http://pc:8080").calls.size)
        model.changeSettings(Units.IMPERIAL, "http://pc:8080")
        advanceUntilIdle()
        assertEquals(1, sources.getValue("http://pc:8080").calls.size)
    }

    @Test
    fun checksServerAddresses() {
        assertEquals("", normalizeServerAddress("  "))
        assertEquals("http://localhost:8080", normalizeServerAddress(" localhost:8080/ "))
        assertEquals("https://example.com/weather", normalizeServerAddress("https://example.com/weather"))
        for (bad in listOf("ftp://a", "http://", "a b", "http://a?x=1")) assertNull(normalizeServerAddress(bad), bad)
    }
}
