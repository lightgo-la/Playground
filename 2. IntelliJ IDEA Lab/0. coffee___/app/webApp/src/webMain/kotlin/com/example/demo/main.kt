package com.example.demo

import androidx.compose.runtime.LaunchedEffect
import androidx.compose.ui.ExperimentalComposeUiApi
import androidx.compose.ui.text.intl.Locale
import androidx.compose.ui.window.ComposeViewport
import web.dom.document

@OptIn(ExperimentalComposeUiApi::class)
fun main() {
    ComposeViewport {
        val title = appTitle()
        val language = Locale.current.language
        LaunchedEffect(title, language) {
            if (title.isNotEmpty()) document.title = title
            document.documentElement.lang = language
        }
        WithFontResourcesLoaded {
            App(rememberBrowserNavigator())
        }
    }
}
