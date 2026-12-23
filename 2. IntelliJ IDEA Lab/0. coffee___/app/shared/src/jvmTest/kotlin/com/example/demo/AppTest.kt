package com.example.demo

import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.test.*
import androidx.compose.ui.test.v2.runSkikoComposeUiTest
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.DpOffset
import java.util.Locale
import kotlin.test.BeforeTest
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

@OptIn(ExperimentalTestApi::class)
class AppTest {
    private var now = 0L
    private var cues = 0
    private var planned = emptyList<StepAlert>()
    private val alerts = object : StepAlerts {
        override fun playCue() { cues++ }
        override fun schedule(methodId: String, alerts: List<StepAlert>) { if (methodId == "drip_bag") planned = alerts }
    }

    @BeforeTest
    fun useEnglish() = Locale.setDefault(Locale.ENGLISH)

    private fun app(fontScale: Float = 1f, width: Float = 360f, test: suspend SkikoComposeUiTest.() -> Unit) =
        runSkikoComposeUiTest(size = Size(width, 1600f), density = Density(1f, fontScale)) {
            mainClock.autoAdvance = false
            setContent {
                CompositionLocalProvider(LocalNow provides { now }, LocalStepAlerts provides alerts) { App() }
            }
            settle()
            test()
        }

    private fun SkikoComposeUiTest.settle() = mainClock.advanceTimeBy(1_000)

    private fun SkikoComposeUiTest.click(text: String) {
        onNodeWithText(text).performScrollTo().performClick()
        settle()
    }

    private fun SkikoComposeUiTest.openTab(name: String) {
        onNodeWithText(name).performClick()
        settle()
    }

    private fun SkikoComposeUiTest.passSeconds(seconds: Int) = repeat(seconds) {
        now += 1_000
        mainClock.advanceTimeBy(200)
    }

    @Test
    fun amountsFollowTheChosenStrength() = app {
        click("Pour over")
        onNodeWithText("240 ml").assertExists()
        click("Strong")
        onNodeWithText("225 ml").assertExists()
        onNodeWithText("to 45 ml").assertExists()
    }

    @Test
    fun timerWalksThroughTheStepsAndStops() = app {
        click("Drip bag")
        click("Start")
        passSeconds(25)
        onNodeWithText("0:25").assertExists()
        assertEquals(1, cues)
        passSeconds(100)
        onNodeWithText("2:00").assertExists()
        onNodeWithText("Done").assertExists()
        assertEquals(4, cues)
    }

    @Test
    fun resetSurvivesALateTick() = app {
        click("Drip bag")
        click("Start")
        passSeconds(5)
        onNodeWithText("Reset").performClick()
        now += 100
        settle()
        onNodeWithText("0:00").assertExists()
        onNodeWithText("Start").assertExists()
    }

    @Test
    fun alertsCanBeTurnedOff() = app {
        click("Drip bag")
        click("Sound at each step")
        click("Start")
        passSeconds(60)
        assertEquals(0, cues)
    }

    @Test
    fun laterStepsArePlannedForWhenTheAppIsOffScreen() = app {
        click("Drip bag")
        click("Start")
        assertEquals(listOf(20_000L, 50_000L, 80_000L, 120_000L), planned.map { it.at })
        assertEquals("Drip bag · to 90 ml: Pour slowly into the middle.", planned.first().let { "${it.title}: ${it.text}" })
        assertEquals("Drip bag: Done", planned.last().let { "${it.title}: ${it.text}" })
        passSeconds(25)
        click("Pause")
        assertEquals(emptyList(), planned)
        click("Resume")
        assertEquals(listOf(50_000L, 80_000L, 120_000L), planned.map { it.at })
    }

    @Test
    fun espressoIsTimedUntilItIsStopped() = app {
        click("Espresso")
        click("Start")
        passSeconds(38)
        click("Pause")
        passSeconds(10)
        onNodeWithText("0:38").assertExists()
    }

    @Test
    fun timerKeepsRunningBehindAnotherScreen() = app {
        click("Drip bag")
        click("Start")
        passSeconds(5)
        click("← All methods")
        now += 20_000
        settle()
        assertEquals(1, cues)
        click("Drip bag")
        onNodeWithText("0:25").assertExists()
        onNodeWithText("Pause").assertExists()
    }

    @Test
    fun usesTabStaysAsItWasLeft() = app {
        openTab("Use")
        click("Leftovers")
        click("Compost")
        openTab("Brew")
        openTab("Use")
        onNodeWithText("Caffè latte").assertDoesNotExist()
        onNodeWithText("Mix them in well with the dry leaves.").assertExists()
    }

    @Test
    fun licensesCanBeRead() = app {
        mainClock.autoAdvance = true // The button is at the end of the list, and scrolling there takes frames.
        click("Open-source licenses")
        onNodeWithText("OpenJDK").assertExists()
        onNodeWithText("js-joda").assertDoesNotExist()
        onAllNodesWithText("Show license").onFirst().performScrollTo().performClick()
        waitFor { onAllNodesWithText("TERMS AND CONDITIONS", substring = true).fetchSemanticsNodes().isNotEmpty() }
        onNodeWithText("Close").performClick()
        settle()
        onNodeWithText("OpenJDK").assertDoesNotExist()
    }

    /** For work outside the test clock, such as reading a file. */
    private fun SkikoComposeUiTest.waitFor(condition: () -> Boolean) {
        repeat(100) {
            if (condition()) return
            Thread.sleep(20)
            mainClock.advanceTimeBy(100)
        }
        assertTrue(condition())
    }

    @Test
    fun largeTextKeepsTheTimerOnOneLine() = app(fontScale = 2f) {
        click("Drip bag")
        click("Start")
        passSeconds(2)
        val time = onNodeWithText("0:02").getBoundsInRoot()
        val reset = onNodeWithText("Reset").getBoundsInRoot()
        assertTrue(time.right - time.left > time.bottom - time.top, "the time wrapped: $time")
        assertTrue(reset.top >= time.bottom || reset.left >= time.right, "the button covers the time")
        assertTrue(onNodeWithText("Pause").getBoundsInRoot().right.value <= 360f)
    }

    @Test
    fun startDoesNotBecomeResetUnderTheFinger() = app(fontScale = 1.5f) {
        click("Drip bag")
        val finger = onNodeWithText("Start").performScrollTo().getBoundsInRoot().let { DpOffset((it.left + it.right) / 2, (it.top + it.bottom) / 2) }
        click("Start")
        val reset = onNodeWithText("Reset").getBoundsInRoot()
        assertTrue(finger.x !in reset.left..reset.right || finger.y !in reset.top..reset.bottom)
    }

    @Test
    fun largeTextOnASmallPhoneKeepsLabelsWhole() = app(fontScale = 2f, width = 320f) {
        click("Drip bag")
        for (label in listOf("Drip bag", "Mild", "Regular", "Strong", "Reset", "Start")) assertEquals(1, linesOf(label), label)
    }

    private fun SkikoComposeUiTest.linesOf(text: String): Int {
        val layouts = mutableListOf<TextLayoutResult>()
        onNodeWithText(text, useUnmergedTree = true).performSemanticsAction(SemanticsActions.GetTextLayoutResult) { getLayout -> assertTrue(getLayout(layouts)) }
        return layouts.single().lineCount
    }
}
