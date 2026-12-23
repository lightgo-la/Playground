package com.example.demo

import androidx.compose.runtime.*
import androidx.compose.ui.platform.LocalFontFamilyResolver
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.intl.Locale
import androidx.compose.ui.text.platform.Font
import demo.app.webapp.generated.resources.Res
import kotlinx.coroutines.CancellationException

private enum class FontState { LOADING, READY, FAILED }

/** Browsers give Compose no Korean font, so [content] waits for the bundled one. */
@Composable
internal fun WithFontResourcesLoaded(content: @Composable () -> Unit) {
    val fontFamilyResolver = LocalFontFamilyResolver.current
    var attempt by remember { mutableIntStateOf(0) }
    var state by remember { mutableStateOf(FontState.LOADING) }

    LaunchedEffect(fontFamilyResolver, attempt) {
        state = FontState.LOADING
        state = try {
            val font = Font("NotoSansKR", Res.readBytes("font/NotoSansKR.ttf"))
            fontFamilyResolver.preload(FontFamily(font))
            FontState.READY
        } catch (e: CancellationException) {
            throw e
        } catch (e: Throwable) {
            println("Could not load the Korean font: $e")
            FontState.FAILED
        }
    }

    when {
        state == FontState.READY -> content()
        state == FontState.LOADING -> Unit
        // English needs no extra font.
        Locale.current.language != "ko" -> content()
        // In English, because Korean cannot be drawn without the font.
        else -> RetryScreen(
            message = "The Korean font could not be loaded. Check your connection and try again.",
            action = "Try again",
            onRetry = { attempt++ },
        )
    }
}
