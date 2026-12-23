package com.example.demo

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

class BrewMethodTest {
    private val pourOver = brewMethods.first { it.id == "pour_over" }

    @Test
    fun waterFollowsDoseAndStrength() {
        assertEquals(240, pourOver.water(15, Strength.REGULAR))
        assertEquals(225, pourOver.water(15, Strength.STRONG))
        assertEquals(255, pourOver.water(15, Strength.MILD))
    }

    @Test
    fun stepChangesExactlyWhenThePreviousOneEnds() {
        assertEquals(0, pourOver.stepAt(0))
        assertEquals(0, pourOver.stepAt(39))
        assertEquals(1, pourOver.stepAt(40))
        assertEquals(3, pourOver.stepAt(179))
        assertEquals(pourOver.timedSteps.size, pourOver.stepAt(180))
    }

    @Test
    fun everyMethodIsConsistent() {
        for (method in brewMethods) {
            assertTrue(method.defaultDose in method.doses, method.id)
            assertTrue(Strength.REGULAR in method.ratios, method.id)
            assertTrue(method.ratios.size == 1 || method.ratios.size == Strength.entries.size, method.id)

            val ends = method.timedSteps.map { it.endSecond }
            assertEquals(ends.distinct().sorted(), ends, method.id)
            val shares = method.timedSteps.mapNotNull { it.pourShare }
            assertEquals(shares.distinct().sorted(), shares, method.id)
            if (shares.isNotEmpty()) assertEquals(1.0, shares.last(), method.id)
        }
    }

    @Test
    fun aeropressNeverOverflows() {
        val aeropress = brewMethods.first { it.id == "aeropress" }
        val most = aeropress.doses.last
        assertTrue(Strength.entries.all { aeropress.water(most, it) + most <= 296 })
    }

    @Test
    fun espressoTimerRunsLongEnoughToSpotASlowShot() {
        val espresso = brewMethods.first { it.id == "espresso" }
        assertTrue(espresso.timerLimitSeconds > 35)
        assertEquals(espresso.timedSteps.lastIndex, espresso.stepAt(40))
    }

    @Test
    fun timeIsShownAsMinutesAndSeconds() {
        assertEquals("0:05", formatTime(5))
        assertEquals("4:30", formatTime(270))
    }
}
