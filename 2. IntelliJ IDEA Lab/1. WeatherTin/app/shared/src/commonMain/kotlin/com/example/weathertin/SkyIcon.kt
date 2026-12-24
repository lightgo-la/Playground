package com.example.weathertin

import androidx.compose.foundation.Canvas
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.BlendMode
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.CompositingStrategy
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.sin

private val Sun = Color(0xFFFFD166)
private val Moon = Color(0xFFF3E9C6)
private val LightCloud = Color(0xFFF4F7FA)
private val DarkCloud = Color(0xFFC3CEDA)
private val Drop = Color(0xFF8FD0FF)

/** Drawn rather than typed: emoji are missing from the web build's font. */
@Composable
fun SkyIcon(sky: Sky, isDay: Boolean, description: String?, modifier: Modifier = Modifier) {
    Canvas(
        modifier
            .graphicsLayer { compositingStrategy = CompositingStrategy.Offscreen }
            .semantics { if (description != null) contentDescription = description },
    ) {
        when (sky) {
            Sky.CLEAR -> if (isDay) sun(0.5f, 0.5f, 0.22f) else moon(0.5f, 0.5f, 0.3f)
            Sky.PARTLY_CLOUDY -> {
                if (isDay) sun(0.64f, 0.34f, 0.16f) else moon(0.66f, 0.32f, 0.2f)
                cloud(LightCloud, 0.12f)
            }
            Sky.CLOUDY -> cloud(LightCloud, 0.02f)
            Sky.FOG -> {
                cloud(DarkCloud, -0.1f)
                line(LightCloud, 0.2f, 0.76f, 0.8f, 0.76f)
                line(LightCloud, 0.3f, 0.9f, 0.7f, 0.9f)
            }
            Sky.DRIZZLE -> {
                cloud(LightCloud, -0.1f)
                for (x in listOf(0.36f, 0.62f)) line(Drop, x, 0.78f, x - 0.03f, 0.86f)
            }
            Sky.RAIN -> {
                cloud(DarkCloud, -0.1f)
                for (x in listOf(0.32f, 0.52f, 0.72f)) line(Drop, x, 0.76f, x - 0.07f, 0.94f)
            }
            Sky.SNOW -> {
                cloud(LightCloud, -0.1f)
                for ((x, y) in listOf(0.3f to 0.8f, 0.5f to 0.9f, 0.7f to 0.8f)) {
                    drawCircle(Color.White, size.minDimension * 0.045f, at(x, y))
                }
            }
            Sky.THUNDERSTORM -> {
                cloud(DarkCloud, -0.1f)
                val bolt = listOf(0.54f to 0.62f, 0.4f to 0.82f, 0.5f to 0.82f, 0.44f to 0.98f, 0.62f to 0.76f, 0.52f to 0.76f)
                drawPath(
                    Path().apply {
                        bolt.forEachIndexed { i, (x, y) -> at(x, y).let { if (i == 0) moveTo(it.x, it.y) else lineTo(it.x, it.y) } }
                        close()
                    },
                    Sun,
                )
            }
        }
    }
}

private fun DrawScope.at(x: Float, y: Float) = Offset(size.width * x, size.height * y)

private fun DrawScope.line(color: Color, x1: Float, y1: Float, x2: Float, y2: Float) =
    drawLine(color, at(x1, y1), at(x2, y2), size.minDimension * 0.06f, StrokeCap.Round)

private fun DrawScope.sun(x: Float, y: Float, radius: Float) {
    drawCircle(Sun, size.minDimension * radius, at(x, y))
    repeat(8) { i ->
        val angle = i * PI / 4
        val dx = cos(angle).toFloat()
        val dy = sin(angle).toFloat()
        line(Sun, x + dx * radius * 1.45f, y + dy * radius * 1.45f, x + dx * radius * 1.8f, y + dy * radius * 1.8f)
    }
}

private fun DrawScope.moon(x: Float, y: Float, radius: Float) {
    drawCircle(Moon, size.minDimension * radius, at(x, y))
    drawCircle(Color.Black, size.minDimension * radius * 0.85f, at(x + radius * 0.5f, y - radius * 0.35f), blendMode = BlendMode.Clear)
}

private fun DrawScope.cloud(color: Color, shift: Float) {
    drawCircle(color, size.minDimension * 0.15f, at(0.3f, 0.54f + shift))
    drawCircle(color, size.minDimension * 0.21f, at(0.5f, 0.45f + shift))
    drawCircle(color, size.minDimension * 0.16f, at(0.71f, 0.53f + shift))
    drawRoundRect(
        color, at(0.15f, 0.48f + shift), Size(size.width * 0.72f, size.height * 0.21f),
        CornerRadius(size.minDimension * 0.105f),
    )
}
