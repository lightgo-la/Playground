package com.example.weathertin

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import org.jetbrains.compose.resources.stringResource
import weathertin.app.shared.generated.resources.*

@Composable
fun OutfitCard(current: Current) {
    val tone = ColorTone.forWeather(current.sky, current.feelsLike)
    Card(stringResource(Res.string.todays_outfit)) {
        Text(toneName(tone), style = MaterialTheme.typography.titleLarge, color = MaterialTheme.colorScheme.primary)
        FlowRow(horizontalArrangement = Arrangement.spacedBy(20.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            tone.colors.forEach { color ->
                Column(horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(4.dp)) {
                    // The ring keeps navy and charcoal visible on the dark card.
                    Box(Modifier.size(44.dp).background(Color(color.argb), CircleShape).border(1.5.dp, Color.White.copy(alpha = 0.7f), CircleShape))
                    Text(colorName(color), style = MaterialTheme.typography.bodySmall)
                }
            }
        }
        Text(clothingName(Clothing.forWeather(current.feelsLike)), style = MaterialTheme.typography.titleMedium)
        Text(toneReason(tone))
    }
}

@Composable
private fun toneName(tone: ColorTone): String = stringResource(
    when (tone) {
        ColorTone.RAINY -> Res.string.tone_rainy
        ColorTone.SNOWY -> Res.string.tone_snowy
        ColorTone.COOL -> Res.string.tone_cool
        ColorTone.DEEP -> Res.string.tone_deep
        ColorTone.PASTEL -> Res.string.tone_pastel
        ColorTone.FRESH -> Res.string.tone_fresh
        ColorTone.EARTHY -> Res.string.tone_earthy
    },
)

@Composable
private fun toneReason(tone: ColorTone): String = stringResource(
    when (tone) {
        ColorTone.RAINY -> Res.string.tone_reason_rainy
        ColorTone.SNOWY -> Res.string.tone_reason_snowy
        ColorTone.COOL -> Res.string.tone_reason_cool
        ColorTone.DEEP -> Res.string.tone_reason_deep
        ColorTone.PASTEL -> Res.string.tone_reason_pastel
        ColorTone.FRESH -> Res.string.tone_reason_fresh
        ColorTone.EARTHY -> Res.string.tone_reason_earthy
    },
)

@Composable
private fun clothingName(clothing: Clothing): String = stringResource(
    when (clothing) {
        Clothing.LINEN -> Res.string.clothing_linen
        Clothing.T_SHIRT -> Res.string.clothing_t_shirt
        Clothing.LONG_SLEEVES -> Res.string.clothing_long_sleeves
        Clothing.JACKET -> Res.string.clothing_jacket
        Clothing.COAT -> Res.string.clothing_coat
        Clothing.PADDED_COAT -> Res.string.clothing_padded_coat
    },
)

@Composable
private fun colorName(color: ClothColor): String = stringResource(
    when (color) {
        ClothColor.WHITE -> Res.string.color_white
        ClothColor.IVORY -> Res.string.color_ivory
        ClothColor.LIGHT_GREY -> Res.string.color_light_grey
        ClothColor.CHARCOAL -> Res.string.color_charcoal
        ClothColor.SKY_BLUE -> Res.string.color_sky_blue
        ClothColor.NAVY -> Res.string.color_navy
        ClothColor.MINT -> Res.string.color_mint
        ClothColor.LAVENDER -> Res.string.color_lavender
        ClothColor.BUTTER -> Res.string.color_butter
        ClothColor.YELLOW -> Res.string.color_yellow
        ClothColor.CORAL -> Res.string.color_coral
        ClothColor.RED -> Res.string.color_red
        ClothColor.BURGUNDY -> Res.string.color_burgundy
        ClothColor.BEIGE -> Res.string.color_beige
        ClothColor.CAMEL -> Res.string.color_camel
        ClothColor.OLIVE -> Res.string.color_olive
        ClothColor.FOREST_GREEN -> Res.string.color_forest_green
    },
)
