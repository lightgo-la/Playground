package com.example.demo

import androidx.compose.runtime.Composable
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable

/** Knows which brewing method is open. The web app replaces the default with one that follows the address bar. */
interface Navigator {
    val openMethodId: String?
    fun open(methodId: String)
    fun close()
}

private class StateNavigator(private val state: MutableState<String?>) : Navigator {
    override val openMethodId get() = state.value
    override fun open(methodId: String) { state.value = methodId }
    override fun close() { state.value = null }
}

@Composable
fun rememberNavigator(): Navigator {
    val state = rememberSaveable { mutableStateOf<String?>(null) }
    return remember(state) { StateNavigator(state) }
}
