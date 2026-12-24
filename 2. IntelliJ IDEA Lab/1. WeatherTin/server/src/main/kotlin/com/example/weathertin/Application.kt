package com.example.weathertin

import io.ktor.http.ContentType
import io.ktor.http.HttpStatusCode
import io.ktor.server.application.Application
import io.ktor.server.application.install
import io.ktor.server.engine.embeddedServer
import io.ktor.server.netty.Netty
import io.ktor.server.plugins.cors.routing.CORS
import io.ktor.server.response.respondText
import io.ktor.server.routing.RoutingCall
import io.ktor.server.routing.get
import io.ktor.server.routing.routing
import kotlinx.serialization.Serializable

fun main() {
    val source = CachedSource(OpenMeteoSource(weatherHttpClient()))
    embeddedServer(Netty, port = 8080, host = "0.0.0.0") { module(source) }.start(wait = true)
}

@Serializable
data class ErrorResponse(val error: String)

fun Application.module(source: WeatherSource) {
    // Public, read-only data without cookies, so any web page may read it.
    install(CORS) { anyHost() }

    routing {
        get("/health") { call.respondText("ok") }

        get("/api/places") {
            val query = call.parameters["q"]?.trim().orEmpty()
            if (query.isEmpty() || query.length > 100) return@get call.badRequest("q must be 1 to 100 characters")
            call.answer { source.search(query) }
        }

        get("/api/forecast") {
            val latitude = call.parameters["lat"]?.toDoubleOrNull()?.takeIf { it in -90.0..90.0 }
                ?: return@get call.badRequest("lat must be a number from -90 to 90")
            val longitude = call.parameters["lon"]?.toDoubleOrNull()?.takeIf { it in -180.0..180.0 }
                ?: return@get call.badRequest("lon must be a number from -180 to 180")
            call.answer { source.forecast(latitude, longitude) }
        }
    }
}

private suspend inline fun <reified T> RoutingCall.answer(load: () -> T) {
    val value = try {
        load()
    } catch (e: WeatherException) {
        application.environment.log.warn("Open-Meteo request failed: ${e.reason}", e.cause)
        return respondJson(ErrorResponse("weather service unavailable"), HttpStatusCode.BadGateway)
    }
    respondJson(value)
}

private suspend fun RoutingCall.badRequest(message: String) =
    respondJson(ErrorResponse(message), HttpStatusCode.BadRequest)

private suspend inline fun <reified T> RoutingCall.respondJson(value: T, status: HttpStatusCode = HttpStatusCode.OK) =
    respondText(WeatherJson.encodeToString(value), ContentType.Application.Json, status)
