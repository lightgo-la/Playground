package com.example.weathertin

import androidx.compose.ui.window.ComposeUIViewController
import platform.Foundation.NSUserDefaults

private object UserDefaultsStore : StateStore {
    override fun read(): String? = NSUserDefaults.standardUserDefaults.stringForKey("state")
    override fun write(state: String) = NSUserDefaults.standardUserDefaults.setObject(state, "state")
}

fun MainViewController() = ComposeUIViewController { App(UserDefaultsStore) }
