package com.example.weathertin

import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Deferred
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.async
import java.util.Locale

/** Answers repeated requests from memory, so many apps cost Open-Meteo few calls. */
class CachedSource(
    private val source: WeatherSource,
    private val now: () -> Long = { System.nanoTime() / 1_000_000_000 },
) : WeatherSource {
    // Loads outlive the request that started them: others may be waiting for the same answer.
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Default)
    private val places = Cache<List<Place>>(ttlSeconds = 24 * 3600)
    private val forecasts = Cache<Forecast>(ttlSeconds = 600)

    override suspend fun search(query: String): List<Place> {
        val name = query.trim()
        return places.get(name.lowercase(Locale.ROOT)) { source.search(name) }
    }

    /** Two decimals are about a kilometre, finer than the weather models. */
    override suspend fun forecast(latitude: Double, longitude: Double): Forecast {
        val lat = Math.round(latitude * 100) / 100.0
        val lon = Math.round(longitude * 100) / 100.0
        return forecasts.get("$lat,$lon") { source.forecast(lat, lon) }
    }

    private inner class Cache<T>(private val ttlSeconds: Long) {
        private inner class Entry(val at: Long, val value: Deferred<T>) {
            @OptIn(ExperimentalCoroutinesApi::class)
            val failed get() = value.isCompleted && value.getCompletionExceptionOrNull() != null
        }

        private val entries = object : LinkedHashMap<String, Entry>(16, 0.75f, true) {
            override fun removeEldestEntry(eldest: Map.Entry<String, Entry>) = size > MAX_ENTRIES
        }

        suspend fun get(key: String, load: suspend () -> T): T = synchronized(entries) {
            entries[key]?.takeIf { now() - it.at < ttlSeconds && !it.failed }
                ?: Entry(now(), scope.async { load() }).also { entries[key] = it }
        }.value.await()
    }

    private companion object {
        const val MAX_ENTRIES = 2_000
    }
}
