package com.example.weathertin

enum class Coffee {
    DECAF, COLD_BREW, ICED_LATTE, MOCHA, POUR_OVER, FLAT_WHITE, LATTE, AMERICANO;

    companion object {
        /** Late hours decide first, then heat, then the sky, then how cold it feels. */
        fun forWeather(sky: Sky, feelsLike: Double, hour: Int): Coffee = when {
            hour >= 20 || hour < 5 -> DECAF
            feelsLike >= 28 -> COLD_BREW
            feelsLike >= 22 -> ICED_LATTE
            sky == Sky.SNOW -> MOCHA
            sky == Sky.FOG || sky == Sky.DRIZZLE || sky == Sky.RAIN || sky == Sky.THUNDERSTORM -> POUR_OVER
            feelsLike <= 3 -> FLAT_WHITE
            feelsLike <= 12 -> LATTE
            else -> AMERICANO
        }
    }
}
