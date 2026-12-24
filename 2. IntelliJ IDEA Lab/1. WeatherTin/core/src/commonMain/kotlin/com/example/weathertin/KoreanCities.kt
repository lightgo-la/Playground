package com.example.weathertin

/**
 * Open-Meteo's place search misplaces some Korean cities (Yongin finds only villages) and names others by their suffix
 * (Goyang-si). These are matched here first. Coordinates come from the same index.
 */
object KoreanCities {
    fun find(query: String): List<Place> {
        val name = query.trim()
        return if (name.isEmpty()) emptyList() else cities.filter { it.name.startsWith(name, ignoreCase = true) }
    }

    /** Gives a place saved by an earlier version, which could use Korean names, its English name. */
    fun inEnglish(place: Place): Place = cities.find { it.id == place.id } ?: place

    private fun city(name: String, latitude: Double, longitude: Double) =
        Place(name, country = "South Korea", latitude = latitude, longitude = longitude)

    private val cities = listOf(
        city("Seoul", 37.566, 126.978),
        city("Busan", 35.102, 129.030),
        city("Daegu", 35.871, 128.601),
        city("Incheon", 37.456, 126.705),
        city("Gwangju", 35.155, 126.916),
        city("Daejeon", 36.350, 127.385),
        city("Ulsan", 35.539, 129.312),
        city("Sejong", 36.592, 127.292),
        city("Suwon", 37.278, 127.032),
        city("Seongnam", 37.439, 127.138),
        city("Goyang", 37.656, 126.835),
        city("Yongin", 37.241, 127.178),
        city("Bucheon", 37.499, 126.783),
        city("Ansan", 37.324, 126.822),
        city("Anyang", 37.392, 126.927),
        city("Hwaseong", 37.207, 126.817),
        city("Pyeongtaek", 36.995, 127.089),
        city("Uijeongbu", 37.742, 127.047),
        city("Paju", 37.761, 126.773),
        city("Gimpo", 37.624, 126.714),
        city("Icheon", 37.279, 127.442),
        city("Chuncheon", 37.883, 127.729),
        city("Wonju", 37.351, 127.945),
        city("Gangneung", 37.753, 128.872),
        city("Sokcho", 38.207, 128.592),
        city("Donghae", 37.544, 129.107),
        city("Cheongju", 36.637, 127.490),
        city("Chungju", 36.977, 127.929),
        city("Jecheon", 37.136, 128.212),
        city("Cheonan", 36.806, 127.152),
        city("Asan", 36.784, 127.004),
        city("Gongju", 36.456, 127.125),
        city("Seosan", 36.782, 126.452),
        city("Jeonju", 35.825, 127.148),
        city("Gunsan", 35.979, 126.711),
        city("Iksan", 35.944, 126.954),
        city("Namwon", 35.410, 127.386),
        city("Mokpo", 34.813, 126.392),
        city("Yeosu", 34.761, 127.662),
        city("Suncheon", 34.950, 127.488),
        city("Gwangyang", 34.941, 127.696),
        city("Pohang", 36.029, 129.365),
        city("Gyeongju", 35.843, 129.212),
        city("Gumi", 36.114, 128.336),
        city("Andong", 36.568, 128.730),
        city("Gimcheon", 36.122, 128.120),
        city("Changwon", 35.228, 128.681),
        city("Jinju", 35.193, 128.085),
        city("Gimhae", 35.234, 128.881),
        city("Geoje", 34.814, 128.706),
        city("Tongyeong", 34.850, 128.428),
        city("Jeju", 33.510, 126.522),
        city("Seogwipo", 33.253, 126.562),
    )
}
