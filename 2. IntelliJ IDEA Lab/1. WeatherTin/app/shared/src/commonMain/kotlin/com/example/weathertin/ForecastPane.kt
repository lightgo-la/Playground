package com.example.weathertin

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.datetime.LocalDateTime
import org.jetbrains.compose.resources.stringArrayResource
import org.jetbrains.compose.resources.stringResource
import weathertin.app.shared.generated.resources.*
import kotlin.math.roundToInt

@Composable
fun Welcome() {
    Column(
        Modifier.fillMaxSize().padding(24.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp, Alignment.CenterVertically),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        SkyIcon(Sky.PARTLY_CLOUDY, true, null, Modifier.size(120.dp))
        Text(stringResource(Res.string.welcome), style = MaterialTheme.typography.titleLarge, textAlign = TextAlign.Center)
    }
}

@Composable
fun ForecastPane(
    place: Place,
    forecast: Forecast?,
    units: Units,
    now: Long,
    loading: Boolean,
    error: WeatherException.Reason?,
    onRefresh: () -> Unit,
) {
    Column(
        Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(horizontal = 16.dp).padding(bottom = 24.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Text(
            place.name, Modifier.semantics { heading() },
            style = MaterialTheme.typography.headlineMedium, textAlign = TextAlign.Center,
        )
        if (error != null) ErrorCard(error, hasForecast = forecast != null)
        if (forecast != null) {
            Now(forecast, units)
            CoffeeCard(forecast, now)
            OutfitCard(forecast.current)
            Hours(forecast, units, now)
            Days(forecast, units, now)
            Details(forecast, units, now)
        }
        Row(Modifier.heightIn(min = 48.dp), verticalAlignment = Alignment.CenterVertically) {
            if (loading) {
                CircularProgressIndicator(Modifier.size(24.dp), strokeWidth = 2.dp)
                Text(stringResource(Res.string.loading), Modifier.padding(start = 12.dp))
            } else {
                if (forecast != null) Text(updatedText(now - forecast.fetchedAt), style = MaterialTheme.typography.bodySmall)
                TextButton(onRefresh) { Text(stringResource(if (error == null) Res.string.refresh else Res.string.retry)) }
            }
        }
        Text(stringResource(Res.string.attribution), style = MaterialTheme.typography.bodySmall, textAlign = TextAlign.Center)
    }
}

@Composable
private fun updatedText(seconds: Long): String = when {
    seconds < 60 -> stringResource(Res.string.updated_now)
    seconds < 3600 -> stringResource(Res.string.updated_minutes, (seconds / 60).toInt())
    seconds < 86_400 -> stringResource(Res.string.updated_hours, (seconds / 3600).toInt())
    else -> stringResource(Res.string.updated_days, (seconds / 86_400).toInt())
}

@Composable
fun Card(title: String?, modifier: Modifier = Modifier, content: @Composable ColumnScope.() -> Unit) {
    Column(
        modifier.widthIn(max = 640.dp).fillMaxWidth().clip(RoundedCornerShape(20.dp))
            .background(Color.Black.copy(alpha = 0.2f)).padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        if (title != null) Text(title, Modifier.semantics { heading() }, style = MaterialTheme.typography.titleSmall)
        content()
    }
}

@Composable
private fun ErrorCard(error: WeatherException.Reason, hasForecast: Boolean) = Card(null) {
    Text(
        stringResource(
            when (error) {
                WeatherException.Reason.UNREACHABLE -> Res.string.error_unreachable
                WeatherException.Reason.REJECTED -> Res.string.error_rejected
                WeatherException.Reason.UNREADABLE -> Res.string.error_unreadable
            },
        ),
    )
    if (hasForecast) Text(stringResource(Res.string.showing_saved), style = MaterialTheme.typography.bodySmall)
}

@Composable
private fun Now(forecast: Forecast, units: Units) {
    val current = forecast.current
    SkyIcon(current.sky, current.isDay, null, Modifier.size(112.dp))
    Text("${units.temperature(current.temperature)}${units.temperatureSymbol}", fontSize = 64.sp, fontWeight = FontWeight.Light)
    Text(skyName(current.sky), style = MaterialTheme.typography.titleLarge)
    Text(stringResource(Res.string.feels_like, units.temperature(current.feelsLike)))
}

@Composable
private fun CoffeeCard(forecast: Forecast, now: Long) {
    val coffee = Coffee.forWeather(forecast.current.sky, forecast.current.feelsLike, forecast.localTime(now).hour)
    Card(stringResource(Res.string.todays_coffee)) {
        Text(coffeeName(coffee), style = MaterialTheme.typography.titleLarge, color = MaterialTheme.colorScheme.primary)
        Text(coffeeReason(coffee))
    }
}

@Composable
private fun Hours(forecast: Forecast, units: Units, now: Long) {
    val hours = forecast.upcomingHours(now)
    if (hours.isEmpty()) return
    Card(stringResource(Res.string.next_hours)) {
        LazyRow(horizontalArrangement = Arrangement.spacedBy(20.dp)) {
            itemsIndexed(hours) { i, hour ->
                Column(horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(4.dp)) {
                    Text(if (i == 0) stringResource(Res.string.now) else clockText(hour.time))
                    SkyIcon(hour.sky, hour.isDay, skyName(hour.sky), Modifier.size(36.dp))
                    Text("${units.temperature(hour.temperature)}°", fontWeight = FontWeight.SemiBold)
                    Text(percent(hour.rainChance), style = MaterialTheme.typography.bodySmall)
                }
            }
        }
        Text(stringResource(Res.string.rain_chance_note), style = MaterialTheme.typography.bodySmall)
    }
}

@Composable
private fun Days(forecast: Forecast, units: Units, now: Long) {
    val days = forecast.upcomingDays(now)
    if (days.isEmpty()) return
    val today = forecast.localTime(now).date
    val weekdays = stringArrayResource(Res.array.weekdays)
    Card(stringResource(Res.string.next_days)) {
        days.forEach { day ->
            Row(verticalAlignment = Alignment.CenterVertically) {
                Text(
                    if (day.date == today) stringResource(Res.string.today) else weekdays.getOrElse(day.date.dayOfWeek.ordinal) { "" },
                    Modifier.weight(1.2f),
                )
                SkyIcon(day.sky, true, skyName(day.sky), Modifier.size(32.dp))
                Text(percent(day.rainChance), Modifier.weight(0.8f), textAlign = TextAlign.End, style = MaterialTheme.typography.bodySmall)
                Text(
                    "${units.temperature(day.low)}° / ${units.temperature(day.high)}°",
                    Modifier.weight(1.4f), textAlign = TextAlign.End, fontWeight = FontWeight.SemiBold,
                )
            }
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun Details(forecast: Forecast, units: Units, now: Long) {
    val today = forecast.upcomingDays(now).firstOrNull()
    val current = forecast.current
    val values = listOf(
        Res.string.humidity to "${current.humidity}%",
        Res.string.wind to "${units.wind(current.windSpeed)} ${units.windSymbol}",
        Res.string.uv_index to (today?.uvIndex?.roundToInt()?.toString() ?: NO_VALUE),
        Res.string.sunrise to (today?.sunrise?.let(::clockText) ?: NO_VALUE),
        Res.string.sunset to (today?.sunset?.let(::clockText) ?: NO_VALUE),
    )
    Card(stringResource(Res.string.details)) {
        FlowRow(horizontalArrangement = Arrangement.spacedBy(28.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
            values.forEach { (label, value) ->
                Column {
                    Text(stringResource(label), style = MaterialTheme.typography.bodySmall)
                    Text(value, style = MaterialTheme.typography.titleMedium)
                }
            }
        }
    }
}

private const val NO_VALUE = "–"

private fun percent(value: Int?): String = if (value == null) NO_VALUE else "$value%"

private fun clockText(time: LocalDateTime): String =
    "${time.hour.toString().padStart(2, '0')}:${time.minute.toString().padStart(2, '0')}"

@Composable
fun skyName(sky: Sky): String = stringResource(
    when (sky) {
        Sky.CLEAR -> Res.string.sky_clear
        Sky.PARTLY_CLOUDY -> Res.string.sky_partly_cloudy
        Sky.CLOUDY -> Res.string.sky_cloudy
        Sky.FOG -> Res.string.sky_fog
        Sky.DRIZZLE -> Res.string.sky_drizzle
        Sky.RAIN -> Res.string.sky_rain
        Sky.SNOW -> Res.string.sky_snow
        Sky.THUNDERSTORM -> Res.string.sky_thunderstorm
    },
)

@Composable
private fun coffeeName(coffee: Coffee): String = stringResource(
    when (coffee) {
        Coffee.DECAF -> Res.string.coffee_decaf
        Coffee.COLD_BREW -> Res.string.coffee_cold_brew
        Coffee.ICED_LATTE -> Res.string.coffee_iced_latte
        Coffee.MOCHA -> Res.string.coffee_mocha
        Coffee.POUR_OVER -> Res.string.coffee_pour_over
        Coffee.FLAT_WHITE -> Res.string.coffee_flat_white
        Coffee.LATTE -> Res.string.coffee_latte
        Coffee.AMERICANO -> Res.string.coffee_americano
    },
)

@Composable
private fun coffeeReason(coffee: Coffee): String = stringResource(
    when (coffee) {
        Coffee.DECAF -> Res.string.reason_decaf
        Coffee.COLD_BREW -> Res.string.reason_cold_brew
        Coffee.ICED_LATTE -> Res.string.reason_iced_latte
        Coffee.MOCHA -> Res.string.reason_mocha
        Coffee.POUR_OVER -> Res.string.reason_pour_over
        Coffee.FLAT_WHITE -> Res.string.reason_flat_white
        Coffee.LATTE -> Res.string.reason_latte
        Coffee.AMERICANO -> Res.string.reason_americano
    },
)
