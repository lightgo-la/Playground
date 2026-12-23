package com.example.demo

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse

class StopwatchTest {
    @Test
    fun pausedTimeIsNotCounted() {
        val paused = Stopwatch().start(1_000).pause(4_000)
        assertEquals(3_000, paused.elapsed(60_000))
        assertEquals(5_000, paused.start(60_000).elapsed(62_000))
    }

    @Test
    fun aGapBetweenTicksIsCounted() {
        assertEquals(240_000, Stopwatch().start(0).elapsed(240_000))
    }

    @Test
    fun startingTwiceKeepsTheFirstStart() {
        assertEquals(5_000, Stopwatch().start(0).start(3_000).elapsed(5_000))
    }

    @Test
    fun aTickFromBeforeTheStartIsNotNegative() {
        assertEquals(0, Stopwatch().start(1_000).elapsed(900))
    }

    @Test
    fun pausingStopsAtTheLimit() {
        val done = Stopwatch().start(0).pause(500_000, limit = 120_000)
        assertFalse(done.isRunning)
        assertEquals(120_000, done.elapsed(900_000))
    }
}
