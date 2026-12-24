package com.example.weathertin

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.clickable
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import org.jetbrains.compose.resources.stringResource
import weathertin.app.shared.generated.resources.*

@Composable
fun PlacesPane(
    state: UiState,
    model: WeatherViewModel,
    onChosen: () -> Unit,
    modifier: Modifier = Modifier,
    onClose: (() -> Unit)? = null,
) {
    // Held here because text that returns through a flow can lose fast or composed input.
    var query by remember { mutableStateOf(state.search.query) }

    Column(modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Text(stringResource(Res.string.places), Modifier.weight(1f), style = MaterialTheme.typography.titleLarge)
            if (onClose != null) TextButton(onClose) { Text(stringResource(Res.string.close)) }
        }
        OutlinedTextField(
            query,
            {
                query = it
                model.search(it)
            },
            Modifier.fillMaxWidth(),
            label = { Text(stringResource(Res.string.search_hint)) },
            singleLine = true,
            trailingIcon = {
                if (query.isNotEmpty()) {
                    TextButton({
                        query = ""
                        model.search("")
                    }) { Text(stringResource(Res.string.clear)) }
                }
            },
        )
        val search = state.search
        if (search.loading) LinearProgressIndicator(Modifier.fillMaxWidth())
        if (search.failed) {
            Text(stringResource(Res.string.search_failed))
            TextButton({ model.search(query) }) { Text(stringResource(Res.string.retry)) }
        }
        if (search.results?.isEmpty() == true) Text(stringResource(Res.string.no_results, search.query.trim()))

        LazyColumn(verticalArrangement = Arrangement.spacedBy(4.dp)) {
            if (query.isNotBlank()) {
                items(search.results.orEmpty()) { place ->
                    Column(
                        Modifier.fillMaxWidth().clip(RoundedCornerShape(12.dp)).clickable {
                            query = ""
                            model.add(place)
                            onChosen()
                        }.heightIn(min = 48.dp).padding(horizontal = 12.dp, vertical = 8.dp),
                        verticalArrangement = Arrangement.Center,
                    ) {
                        Text(place.name)
                        val area = listOf(place.region, place.country).filter { it.isNotEmpty() }.joinToString(", ")
                        if (area.isNotEmpty()) Text(area, style = MaterialTheme.typography.bodySmall)
                    }
                }
            } else {
                items(state.saved.places, key = { it.id }) { place ->
                    SavedPlace(
                        place, state.saved.forecasts[place.id], state.saved.units,
                        selected = place == state.saved.selected,
                        onSelect = {
                            model.select(place)
                            onChosen()
                        },
                        onRemove = { model.remove(place) },
                    )
                }
                if (state.saved.places.isEmpty()) {
                    item { Text(stringResource(Res.string.no_places)) }
                }
            }
        }
    }
}

@Composable
private fun SavedPlace(
    place: Place,
    forecast: Forecast?,
    units: Units,
    selected: Boolean,
    onSelect: () -> Unit,
    onRemove: () -> Unit,
) {
    Row(
        Modifier.fillMaxWidth().clip(RoundedCornerShape(12.dp))
            .background(if (selected) Color.White.copy(alpha = 0.14f) else Color.Transparent)
            .selectable(selected, onClick = onSelect).heightIn(min = 56.dp).padding(start = 12.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        Text(place.name, Modifier.weight(1f))
        if (forecast != null) {
            SkyIcon(forecast.current.sky, forecast.current.isDay, skyName(forecast.current.sky), Modifier.size(28.dp))
            Text("${units.temperature(forecast.current.temperature)}°")
        }
        val description = stringResource(Res.string.remove_place, place.name)
        TextButton(onRemove, Modifier.semantics { contentDescription = description }) {
            Text(stringResource(Res.string.remove))
        }
    }
}
