package com.example.weathertin

import androidx.compose.ui.ExperimentalComposeUiApi
import androidx.compose.ui.window.ComposeViewport
import web.storage.localStorage

private object LocalStorageStore : StateStore {
    override fun read(): String? = localStorage.getItem("weathertin")
    override fun write(state: String) = localStorage.setItem("weathertin", state)
}

@OptIn(ExperimentalComposeUiApi::class)
fun main() {
    ComposeViewport {
        WithFontResourcesLoaded {
            App(LocalStorageStore)
        }
    }
}
