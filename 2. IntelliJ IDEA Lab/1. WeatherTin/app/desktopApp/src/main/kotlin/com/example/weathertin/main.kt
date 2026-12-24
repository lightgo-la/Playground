package com.example.weathertin

import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Window
import androidx.compose.ui.window.application
import androidx.compose.ui.window.rememberWindowState
import java.nio.file.Files
import java.nio.file.Path
import java.nio.file.StandardCopyOption

private class FileStore(private val file: Path) : StateStore {
    override fun read(): String? = if (Files.exists(file)) Files.readString(file) else null

    /** Written beside the file and then swapped in, so a crash cannot leave half a file. */
    override fun write(state: String) {
        Files.createDirectories(file.parent)
        val temporary = file.resolveSibling("${file.fileName}.tmp")
        Files.writeString(temporary, state)
        Files.move(temporary, file, StandardCopyOption.REPLACE_EXISTING)
    }
}

private fun dataFolder(): Path {
    val home = Path.of(System.getProperty("user.home"))
    val os = System.getProperty("os.name")
    val base = when {
        os.startsWith("Windows") -> System.getenv("APPDATA")?.let(Path::of) ?: home.resolve("AppData/Roaming")
        os.startsWith("Mac") -> home.resolve("Library/Application Support")
        else -> System.getenv("XDG_CONFIG_HOME")?.let(Path::of) ?: home.resolve(".config")
    }
    return base.resolve("WeatherTin")
}

fun main() {
    val store = FileStore(dataFolder().resolve("state.json"))
    application {
        Window(
            onCloseRequest = ::exitApplication,
            title = "WeatherTin",
            state = rememberWindowState(width = 1040.dp, height = 760.dp),
        ) {
            App(store)
        }
    }
}
