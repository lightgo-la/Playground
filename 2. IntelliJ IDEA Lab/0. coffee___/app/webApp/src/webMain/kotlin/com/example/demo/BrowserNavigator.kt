@file:OptIn(ExperimentalWasmJsInterop::class)

package com.example.demo

import androidx.compose.runtime.*
import web.events.addEventHandler
import web.history.POP_STATE
import web.history.PopStateEvent
import web.history.history
import web.location.location
import web.window.window
import kotlin.js.ExperimentalWasmJsInterop
import kotlin.js.toJsString

/** Keeps the open method in the address (`#pour_over`), so that the browser's back button and links work. */
private class BrowserNavigator : Navigator {
    override var openMethodId by mutableStateOf(methodInAddress())
        private set

    override fun open(methodId: String) {
        history.pushState(OPENED_IN_APP.toJsString(), "", "#$methodId")
        followAddress()
    }

    override fun close() {
        if (history.state != null) {
            history.back()
        } else {
            // Opened from a link: there is no list to go back to in the history.
            history.replaceState(null, "", location.pathname + location.search)
            followAddress()
        }
    }

    fun followAddress() {
        openMethodId = methodInAddress()
    }

    private companion object {
        const val OPENED_IN_APP = "opened in app"

        fun methodInAddress() = location.hash.removePrefix("#").ifEmpty { null }
    }
}

@Composable
internal fun rememberBrowserNavigator(): Navigator {
    val navigator = remember { BrowserNavigator() }
    DisposableEffect(navigator) {
        val stop = window.addEventHandler(PopStateEvent.POP_STATE) { navigator.followAddress() }
        onDispose(stop)
    }
    return navigator
}
