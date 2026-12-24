package com.example.weathertin

import io.ktor.client.HttpClient
import io.ktor.client.plugins.HttpTimeout
import io.ktor.client.request.get
import io.ktor.client.request.parameter
import io.ktor.client.statement.bodyAsText
import io.ktor.http.isSuccess
import kotlinx.coroutines.CancellationException
import kotlinx.serialization.json.Json

interface WeatherSource {
    /** Finds places by name. Results are named in English. */
    suspend fun search(query: String): List<Place>
    suspend fun forecast(latitude: Double, longitude: Double): Forecast
}

class WeatherException(val reason: Reason, cause: Throwable? = null) : Exception(reason.name, cause) {
    enum class Reason { UNREACHABLE, REJECTED, UNREADABLE }
}

val WeatherJson = Json { ignoreUnknownKeys = true }

/** The engine comes from the platform's own Ktor engine dependency. */
fun weatherHttpClient(): HttpClient = HttpClient {
    install(HttpTimeout) {
        connectTimeoutMillis = 10_000
        requestTimeoutMillis = 15_000
    }
}

internal suspend inline fun <reified T> HttpClient.fetch(url: String, parameters: Map<String, Any>): T {
    val body = try {
        val response = get(url) { parameters.forEach { (name, value) -> parameter(name, value) } }
        if (!response.status.isSuccess()) throw WeatherException(WeatherException.Reason.REJECTED)
        response.bodyAsText()
    } catch (e: CancellationException) {
        throw e
    } catch (e: WeatherException) {
        throw e
    } catch (e: Throwable) {
        // Browsers report a failed fetch as a plain Error, not an Exception.
        throw WeatherException(WeatherException.Reason.UNREACHABLE, e)
    }
    return try {
        WeatherJson.decodeFromString<T>(body)
    } catch (e: IllegalArgumentException) {
        throw WeatherException(WeatherException.Reason.UNREADABLE, e)
    }
}

/** Reads from this project's own server, which answers with the same model classes. */
class ServerSource(private val client: HttpClient, address: String) : WeatherSource {
    private val base = address.trimEnd('/')

    override suspend fun search(query: String): List<Place> =
        client.fetch("$base/api/places", mapOf("q" to query))

    override suspend fun forecast(latitude: Double, longitude: Double): Forecast =
        client.fetch("$base/api/forecast", mapOf("lat" to latitude, "lon" to longitude))
}
