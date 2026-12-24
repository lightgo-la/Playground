package com.example.weathertin

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.serialization.Serializable
import kotlin.time.Clock

/** Keeps one string between runs. Each platform supplies its own. */
interface StateStore {
    fun read(): String?
    fun write(state: String)
}

class MemoryStore(private var state: String? = null) : StateStore {
    override fun read() = state
    override fun write(state: String) {
        this.state = state
    }
}

@Serializable
data class SavedState(
    val places: List<Place> = emptyList(),
    val selectedId: String? = null,
    val units: Units = Units.METRIC,
    /** Blank reads Open-Meteo directly. */
    val serverAddress: String = "",
    val forecasts: Map<String, Forecast> = emptyMap(),
) {
    val selected: Place? get() = places.find { it.id == selectedId } ?: places.firstOrNull()
}

data class SearchState(
    val query: String = "",
    val loading: Boolean = false,
    /** Null until a search has finished. */
    val results: List<Place>? = null,
    val failed: Boolean = false,
)

data class UiState(
    val saved: SavedState = SavedState(),
    val loading: Set<String> = emptySet(),
    val errors: Map<String, WeatherException.Reason> = emptyMap(),
    val search: SearchState = SearchState(),
)

class WeatherViewModel(
    private val store: StateStore,
    private val sourceFor: (serverAddress: String) -> WeatherSource,
    private val now: () -> Long = { Clock.System.now().epochSeconds },
) : ViewModel() {
    private val _state = MutableStateFlow(UiState(saved = load()))
    val state: StateFlow<UiState> = _state.asStateFlow()

    private var source = sourceFor(_state.value.saved.serverAddress)
    private val refreshes = mutableMapOf<String, Job>()
    private var searchJob: Job? = null

    /** An unreadable file, such as one from another version, starts the app afresh. */
    private fun load(): SavedState =
        runCatching { store.read()?.let { WeatherJson.decodeFromString<SavedState>(it) } }.getOrNull()
            ?.let { saved -> saved.copy(places = saved.places.map(KoreanCities::inEnglish)) }
            ?: SavedState()

    /** Losing the saved copy (full or blocked storage) must not stop the app. */
    private fun save(change: (SavedState) -> SavedState) {
        _state.update { it.copy(saved = change(it.saved)) }
        val _ = runCatching { store.write(WeatherJson.encodeToString(_state.value.saved)) }
    }

    fun refreshStale() = _state.value.saved.places.forEach { place ->
        val age = _state.value.saved.forecasts[place.id]?.let { now() - it.fetchedAt }
        if (age == null || age !in 0 until STALE_SECONDS) refresh(place)
    }

    fun refresh(place: Place) {
        if (refreshes[place.id]?.isActive == true) return
        _state.update { it.copy(loading = it.loading + place.id) }
        refreshes[place.id] = viewModelScope.launch {
            try {
                val forecast = source.forecast(place.latitude, place.longitude)
                save { it.copy(forecasts = it.forecasts + (place.id to forecast)) }
                _state.update { it.copy(errors = it.errors - place.id) }
            } catch (e: WeatherException) {
                _state.update { it.copy(errors = it.errors + (place.id to e.reason)) }
            }
            _state.update { it.copy(loading = it.loading - place.id) }
        }
    }

    fun select(place: Place) = save { it.copy(selectedId = place.id) }

    fun add(place: Place) {
        save { saved ->
            val places = if (saved.places.any { it.id == place.id }) saved.places else saved.places + place
            saved.copy(places = places, selectedId = place.id)
        }
        search("")
        refreshStale()
    }

    fun remove(place: Place) {
        stopRefresh(place.id)
        save { saved ->
            saved.copy(
                places = saved.places.filter { it.id != place.id },
                selectedId = saved.selectedId.takeIf { it != place.id },
                forecasts = saved.forecasts - place.id,
            )
        }
        _state.update { it.copy(errors = it.errors - place.id) }
    }

    private fun stopRefresh(id: String) {
        refreshes.remove(id)?.cancel()
        _state.update { it.copy(loading = it.loading - id) }
    }

    fun search(query: String) {
        searchJob?.cancel()
        val name = query.trim()
        _state.update { it.copy(search = SearchState(query, loading = name.isNotEmpty())) }
        if (name.isEmpty()) return
        searchJob = viewModelScope.launch {
            delay(SEARCH_DELAY_MILLIS)
            val result = try {
                SearchState(query, results = source.search(name))
            } catch (e: WeatherException) {
                SearchState(query, failed = true)
            }
            _state.update { it.copy(search = result) }
        }
    }

    fun changeSettings(units: Units, serverAddress: String) {
        val moved = serverAddress != _state.value.saved.serverAddress
        save { it.copy(units = units, serverAddress = serverAddress) }
        if (!moved) return
        source = sourceFor(serverAddress)
        _state.value.saved.places.forEach {
            stopRefresh(it.id)
            refresh(it)
        }
    }

    private companion object {
        const val STALE_SECONDS = 600L
        const val SEARCH_DELAY_MILLIS = 300L
    }
}

/** Returns the address to store, or null if it cannot be one. Blank means no server. */
fun normalizeServerAddress(input: String): String? {
    val address = input.trim()
    if (address.isEmpty()) return ""
    val full = if ("://" in address) address else "http://$address"
    return full.takeIf { Regex("https?://[^\\s/?#]+(/[^\\s?#]*)?", RegexOption.IGNORE_CASE).matches(it) }?.trimEnd('/')
}
