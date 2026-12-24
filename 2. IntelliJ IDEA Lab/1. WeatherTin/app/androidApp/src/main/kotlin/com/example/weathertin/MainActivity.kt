package com.example.weathertin

import android.content.Context
import android.graphics.Color
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.SystemBarStyle
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.runtime.Composable
import androidx.compose.ui.tooling.preview.Preview

private class PreferencesStore(context: Context) : StateStore {
    private val preferences = context.getSharedPreferences("weathertin", Context.MODE_PRIVATE)
    override fun read(): String? = preferences.getString("state", null)
    override fun write(state: String) = preferences.edit().putString("state", state).apply()
}

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        // Light icons on both bars: the sky behind them is always dark enough for white.
        enableEdgeToEdge(SystemBarStyle.dark(Color.TRANSPARENT), SystemBarStyle.dark(Color.TRANSPARENT))
        super.onCreate(savedInstanceState)

        val store = PreferencesStore(applicationContext)
        setContent {
            App(store)
        }
    }
}

@Preview
@Composable
fun AppAndroidPreview() {
    App(MemoryStore())
}
