package com.example.weathertin

/** [argb] is the swatch shown on screen. */
enum class ClothColor(val argb: Long) {
    WHITE(0xFFFFFFFF), IVORY(0xFFF6EFDC), LIGHT_GREY(0xFFC9CDD2), CHARCOAL(0xFF4A4F57),
    SKY_BLUE(0xFF9CCBEB), NAVY(0xFF22345C), MINT(0xFFA9E0CB), LAVENDER(0xFFC5B8E3),
    BUTTER(0xFFF7E3A1), YELLOW(0xFFF5C330), CORAL(0xFFF4907B), RED(0xFFC8323A), BURGUNDY(0xFF7A2336),
    BEIGE(0xFFDCC7A1), CAMEL(0xFFBE8C54), OLIVE(0xFF7C7F45), FOREST_GREEN(0xFF2F5D45),
}

/** Colors run from the main piece to the accent. */
enum class ColorTone(val colors: List<ClothColor>) {
    RAINY(listOf(ClothColor.NAVY, ClothColor.CHARCOAL, ClothColor.YELLOW)),
    SNOWY(listOf(ClothColor.IVORY, ClothColor.FOREST_GREEN, ClothColor.RED)),
    COOL(listOf(ClothColor.WHITE, ClothColor.SKY_BLUE, ClothColor.MINT)),
    DEEP(listOf(ClothColor.CAMEL, ClothColor.BURGUNDY, ClothColor.IVORY)),
    PASTEL(listOf(ClothColor.LIGHT_GREY, ClothColor.LAVENDER, ClothColor.BUTTER)),
    FRESH(listOf(ClothColor.IVORY, ClothColor.SKY_BLUE, ClothColor.CORAL)),
    EARTHY(listOf(ClothColor.BEIGE, ClothColor.OLIVE, ClothColor.CAMEL));

    companion object {
        /** Rain and snow decide first, then heat and cold, then how grey the sky is. */
        fun forWeather(sky: Sky, feelsLike: Double): ColorTone = when {
            sky == Sky.DRIZZLE || sky == Sky.RAIN || sky == Sky.THUNDERSTORM -> RAINY
            sky == Sky.SNOW -> SNOWY
            feelsLike >= 26 -> COOL
            feelsLike < 8 -> DEEP
            sky == Sky.CLOUDY || sky == Sky.FOG -> PASTEL
            feelsLike >= 17 -> FRESH
            else -> EARTHY
        }
    }
}

enum class Clothing {
    LINEN, T_SHIRT, LONG_SLEEVES, JACKET, COAT, PADDED_COAT;

    companion object {
        fun forWeather(feelsLike: Double): Clothing = when {
            feelsLike >= 28 -> LINEN
            feelsLike >= 23 -> T_SHIRT
            feelsLike >= 17 -> LONG_SLEEVES
            feelsLike >= 9 -> JACKET
            feelsLike >= 3 -> COAT
            else -> PADDED_COAT
        }
    }
}
