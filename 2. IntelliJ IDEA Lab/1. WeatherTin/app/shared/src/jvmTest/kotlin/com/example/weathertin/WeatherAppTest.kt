package com.example.weathertin

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.test.v2.runComposeUiTest
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.dp
import kotlinx.datetime.LocalDate
import kotlinx.datetime.LocalDateTime
import java.util.Locale
import kotlin.test.AfterTest
import kotlin.test.Test

@OptIn(ExperimentalTestApi::class)
class WeatherAppTest {
    private val originalLocale = Locale.getDefault()

    // 14:15 on Thursday 24 December 2026 in Seoul.
    private val now = 1_798_089_300L
    private val seoul = Place("Seoul", latitude = 37.5, longitude = 127.5)
    private val forecast = Forecast(
        fetchedAt = now,
        utcOffsetSeconds = 32_400,
        current = Current(LocalDateTime(2026, 12, 24, 14, 15), -5.0, -9.0, 41, 3.0, Sky.SNOW, true),
        hours = List(6) { Hour(LocalDateTime(2026, 12, 24, 13 + it, 0), -it.toDouble(), 70, Sky.SNOW, true) },
        days = List(3) {
            Day(
                LocalDate(2026, 12, 24 + it), -9.0, 1.0, null, 2.0,
                LocalDateTime(2026, 12, 24 + it, 7, 44), LocalDateTime(2026, 12, 24 + it, 17, 18), Sky.CLEAR,
            )
        },
    )

    private var failure: WeatherException? = null
    private val source = object : WeatherSource {
        override suspend fun search(query: String) =
            if (query == "zz") emptyList() else listOf(seoul.copy(country = "South Korea"))

        override suspend fun forecast(latitude: Double, longitude: Double): Forecast {
            failure?.let { throw it }
            return forecast
        }
    }

    @AfterTest
    fun restoreLocale() = Locale.setDefault(originalLocale)

    private fun ComposeUiTest.show(
        places: List<Place> = listOf(seoul), width: Int = 400, fontScale: Float = 1f, locale: Locale = Locale.ENGLISH,
    ) {
        Locale.setDefault(locale)
        val store = MemoryStore(WeatherJson.encodeToString(SavedState(places)))
        val model = WeatherViewModel(store, { source }, { now })
        setContent {
            CompositionLocalProvider(LocalDensity provides Density(1f, fontScale)) {
                Box(Modifier.requiredSize(width.dp, 700.dp)) { WeatherApp(model) { now } }
            }
        }
        waitForIdle()
    }

    @Test
    fun firstRunLeadsFromSearchToTheForecast() = runComposeUiTest {
        show(places = emptyList())
        onNodeWithText("Search for a city to see its weather.").assertIsDisplayed()
        onNode(hasSetTextAction()).performTextInput("seo")
        waitUntil(timeoutMillis = 5_000) { onAllNodesWithText("South Korea").fetchSemanticsNodes().isNotEmpty() }
        onNodeWithText("South Korea").performClick()
        waitForIdle()
        onNodeWithText("-5°C").assertIsDisplayed()
        onNodeWithText("Mocha").assertExists()
    }

    @Test
    fun showsTheForecast() = runComposeUiTest {
        show()
        onNodeWithText("Feels like -9°").assertIsDisplayed()
        onNodeWithText("% is the chance of rain or snow.").performScrollTo()
        onNodeWithText("Now").assertIsDisplayed()
        onNodeWithText("15:00").assertExists()
        onNodeWithText("13:00").assertDoesNotExist()
        onNodeWithText("Today").assertExists()
        onNodeWithText("Friday").assertExists()
        onNodeWithText("07:44").assertExists()
        onNodeWithText("Updated just now").assertExists()
    }

    @Test
    fun staysInEnglishOnAKoreanSystem() = runComposeUiTest {
        show(locale = Locale.KOREAN)
        onNodeWithText("Feels like -9°").assertIsDisplayed()
        onNodeWithText("Friday").assertExists()
    }

    @Test
    fun suggestsColorsAndClothing() = runComposeUiTest {
        show()
        onNodeWithText("Warm ivory and winter colors").performScrollTo().assertIsDisplayed()
        for (text in listOf("Ivory", "Forest green", "Red", "Padded coat and scarf")) onNodeWithText(text).assertExists()
    }

    @Test
    fun saysWhenNothingIsFound() = runComposeUiTest {
        show(places = emptyList())
        onNode(hasSetTextAction()).performTextInput("zz")
        waitUntil(timeoutMillis = 5_000) { onAllNodesWithText("No places found for “zz”.").fetchSemanticsNodes().isNotEmpty() }
    }

    @Test
    fun errorOffersARetryThatWorks() = runComposeUiTest {
        failure = WeatherException(WeatherException.Reason.UNREACHABLE)
        show()
        onNodeWithText("Can’t reach the weather service. Check your connection.").assertIsDisplayed()
        failure = null
        onNodeWithText("Try again").performClick()
        waitForIdle()
        onNodeWithText("-5°C").assertIsDisplayed()
    }

    @Test
    fun removingTheLastPlaceReturnsToTheSearch() = runComposeUiTest {
        show()
        onNodeWithText("Places").performClick()
        onNodeWithContentDescription("Remove Seoul").performClick()
        waitForIdle()
        onNodeWithText("Search for a city to see its weather.").assertIsDisplayed()
    }

    @Test
    fun wideWindowsShowPlacesBesideTheForecast() = runComposeUiTest {
        show(width = 1000)
        onNodeWithContentDescription("Remove Seoul").assertIsDisplayed()
        onNodeWithText("-5°C").assertIsDisplayed()
    }

    @Test
    fun settingsChangeUnitsAndCheckTheAddress() = runComposeUiTest {
        show()
        onNodeWithText("Settings").performClick()
        onNode(hasSetTextAction()).performTextReplacement("ftp://x")
        onNodeWithText("Save").assertIsNotEnabled()
        onNode(hasSetTextAction()).performTextReplacement("")
        onNode(hasText("°F", substring = true)).performClick()
        onNodeWithText("Save").performClick()
        waitForIdle()
        onNodeWithText("23°F").assertIsDisplayed()
    }

    @Test
    fun largeTextOnASmallScreenStillWorks() = runComposeUiTest {
        show(width = 320, fontScale = 2f)
        onNodeWithText("Refresh").performScrollTo().assertIsDisplayed()
        onNodeWithText("Places").performClick()
        onNodeWithContentDescription("Remove Seoul").assertIsDisplayed()
    }
}
