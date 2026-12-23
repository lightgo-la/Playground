package com.example.demo

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight

private val LightColors = lightColorScheme(
    primary = Color(0xFF6B4226),
    onPrimary = Color.White,
    primaryContainer = Color(0xFFF0DCCB),
    onPrimaryContainer = Color(0xFF2E1708),
    secondaryContainer = Color(0xFFEBDDD2),
    onSecondaryContainer = Color(0xFF2B1B10),
    background = Color(0xFFFAFAF9),
    onBackground = Color(0xFF1F1B18),
    surface = Color(0xFFFAFAF9),
    onSurface = Color(0xFF1F1B18),
    onSurfaceVariant = Color(0xFF5A514B),
    surfaceContainerHighest = Color(0xFFF0EEEC),
    outline = Color(0xFF857A73),
    outlineVariant = Color(0xFFD9D3CE),
)

private val DarkColors = darkColorScheme(
    primary = Color(0xFFE3B48F),
    onPrimary = Color(0xFF3F230E),
    primaryContainer = Color(0xFF54351F),
    onPrimaryContainer = Color(0xFFFBDDC6),
    secondaryContainer = Color(0xFF4A3A2F),
    onSecondaryContainer = Color(0xFFF2DFD1),
    background = Color(0xFF161412),
    onBackground = Color(0xFFEAE5E1),
    surface = Color(0xFF161412),
    onSurface = Color(0xFFEAE5E1),
    onSurfaceVariant = Color(0xFFC3B9B2),
    surfaceContainerHighest = Color(0xFF26221F),
    outline = Color(0xFF8F857E),
    outlineVariant = Color(0xFF47403B),
)

// Korean fonts often have no medium weight, which leaves the default titles looking like body text.
private val CoffeeTypography = Typography().run {
    copy(
        headlineMedium = headlineMedium.copy(fontWeight = FontWeight.Bold),
        titleMedium = titleMedium.copy(fontWeight = FontWeight.Bold),
    )
}

@Composable
fun CoffeeTheme(dark: Boolean = isSystemInDarkTheme(), content: @Composable () -> Unit) {
    MaterialTheme(
        colorScheme = if (dark) DarkColors else LightColors,
        typography = CoffeeTypography,
        content = content,
    )
}
