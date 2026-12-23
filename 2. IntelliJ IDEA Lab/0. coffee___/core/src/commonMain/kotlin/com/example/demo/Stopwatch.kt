package com.example.demo

/**
 * A stopwatch that can be paused. It has no clock of its own: callers pass the time in epoch milliseconds.
 *
 * The elapsed time always comes from [startedAt], never from counting ticks, so it stays right
 * after the app was in the background, and a late tick cannot bring back a time that was reset.
 */
data class Stopwatch(val banked: Long = 0, val startedAt: Long? = null) {
    val isRunning: Boolean get() = startedAt != null

    fun elapsed(now: Long): Long = banked + (startedAt?.let { (now - it).coerceAtLeast(0) } ?: 0)

    fun start(now: Long): Stopwatch = if (isRunning) this else copy(startedAt = now)

    fun pause(now: Long, limit: Long = Long.MAX_VALUE): Stopwatch = Stopwatch(banked = elapsed(now).coerceAtMost(limit))
}
