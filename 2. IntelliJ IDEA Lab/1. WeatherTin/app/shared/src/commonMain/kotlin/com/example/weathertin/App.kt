package com.example.weathertin

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.width
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.tooling.preview.Preview
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.compose.LifecycleEventEffect
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import kotlinx.coroutines.delay
import org.jetbrains.compose.resources.stringResource
import weathertin.app.shared.generated.resources.Res
import weathertin.app.shared.generated.resources.places
import weathertin.app.shared.generated.resources.settings
import kotlin.time.Clock

@Composable
fun App(store: StateStore) {
    val model = viewModel {
        val client = weatherHttpClient()
        WeatherViewModel(store, { if (it.isEmpty()) OpenMeteoSource(client) else ServerSource(client, it) })
            .also { it.addCloseable(client) }
    }
    WeatherApp(model)
}

@Composable
@Preview
fun AppPreview() = App(MemoryStore())

private val Colors = darkColorScheme(
    primary = Color(0xFFFFD9A0),
    onPrimary = Color(0xFF3B2A14),
    surface = Color(0xFF1C2733),
    surfaceContainerHigh = Color(0xFF243241),
    background = Color(0xFF1C2733),
)

/** Every shade keeps white text readable. */
private fun skyColors(forecast: Forecast?): List<Color> = when {
    forecast == null -> listOf(Color(0xFF24364A), Color(0xFF3A5068))
    !forecast.current.isDay -> listOf(Color(0xFF0F1A30), Color(0xFF2C3E63))
    else -> when (forecast.current.sky) {
        Sky.CLEAR, Sky.PARTLY_CLOUDY -> listOf(Color(0xFF17568F), Color(0xFF2F72A6))
        Sky.CLOUDY, Sky.FOG -> listOf(Color(0xFF3F5163), Color(0xFF566A7D))
        Sky.DRIZZLE, Sky.RAIN -> listOf(Color(0xFF2B3F52), Color(0xFF466078))
        Sky.SNOW -> listOf(Color(0xFF45597A), Color(0xFF5B7090))
        Sky.THUNDERSTORM -> listOf(Color(0xFF262840), Color(0xFF454B70))
    }
}

@Composable
fun WeatherApp(model: WeatherViewModel, clock: () -> Long = { Clock.System.now().epochSeconds }) {
    val state by model.state.collectAsStateWithLifecycle()
    val saved = state.saved
    val place = saved.selected
    val forecast = place?.let { saved.forecasts[it.id] }

    var now by remember { mutableLongStateOf(clock()) }
    LifecycleEventEffect(Lifecycle.Event.ON_RESUME) {
        now = clock()
        model.refreshStale()
    }
    LaunchedEffect(Unit) {
        while (true) {
            delay(60_000)
            now = clock()
        }
    }

    var showPlaces by rememberSaveable { mutableStateOf(false) }
    var showSettings by rememberSaveable { mutableStateOf(false) }

    MaterialTheme(colorScheme = Colors) {
        Surface(color = Color.Transparent, contentColor = Color.White) {
            BoxWithConstraints(Modifier.fillMaxSize().background(Brush.verticalGradient(skyColors(forecast)))) {
                val wide = maxWidth >= 840.dp
                Row(Modifier.fillMaxSize().safeDrawingPadding()) {
                    if (wide) {
                        PlacesPane(
                            state, model, onChosen = {},
                            Modifier.width(320.dp).fillMaxHeight().background(Color.Black.copy(alpha = 0.2f)),
                        )
                    }
                    Column(Modifier.weight(1f).fillMaxHeight()) {
                        Row(
                            Modifier.fillMaxWidth().padding(horizontal = 8.dp),
                            horizontalArrangement = Arrangement.SpaceBetween,
                        ) {
                            if (wide || place == null) Spacer(Modifier)
                            else TextButton({ showPlaces = true }) { Text(stringResource(Res.string.places)) }
                            TextButton({ showSettings = true }) { Text(stringResource(Res.string.settings)) }
                        }
                        Box(Modifier.weight(1f).fillMaxWidth(), contentAlignment = Alignment.TopCenter) {
                            when {
                                place != null -> ForecastPane(
                                    place, forecast, saved.units, now,
                                    loading = place.id in state.loading,
                                    error = state.errors[place.id],
                                    onRefresh = { model.refresh(place) },
                                )
                                wide -> Welcome()
                                else -> PlacesPane(state, model, onChosen = {}, Modifier.fillMaxSize())
                            }
                        }
                    }
                }
                if (showPlaces && !wide && place != null) {
                    Dialog({ showPlaces = false }, DialogProperties(usePlatformDefaultWidth = false)) {
                        Surface(Modifier.fillMaxSize(), color = MaterialTheme.colorScheme.surface, contentColor = Color.White) {
                            PlacesPane(
                                state, model, onChosen = { showPlaces = false },
                                Modifier.fillMaxSize().safeDrawingPadding(), onClose = { showPlaces = false },
                            )
                        }
                    }
                }
            }
        }
        if (showSettings) {
            SettingsDialog(
                saved.units, saved.serverAddress,
                onSave = { units, address ->
                    model.changeSettings(units, address)
                    showSettings = false
                },
                onDismiss = { showSettings = false },
            )
        }
    }
}
