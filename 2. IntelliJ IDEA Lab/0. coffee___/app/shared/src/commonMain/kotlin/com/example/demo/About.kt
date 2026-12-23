package com.example.demo

import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import demo.app.shared.generated.resources.*
import org.jetbrains.compose.resources.ExperimentalResourceApi
import org.jetbrains.compose.resources.stringResource

internal enum class Platform { ANDROID, IOS, DESKTOP, WEB }

internal expect val platform: Platform

private const val APACHE = "Apache License 2.0"
private const val BSD = "BSD 3-Clause License"
private val notAndroid = setOf(Platform.IOS, Platform.DESKTOP, Platform.WEB)

/** Open-source code that ships inside the app. [file] is in composeResources/files/licenses. */
internal class OpenSource(val name: String, val license: String, val file: String?, val platforms: Set<Platform>)

internal val openSource = listOf(
    OpenSource("Kotlin, kotlinx.coroutines", APACHE, "apache-2.0.txt", Platform.entries.toSet()),
    OpenSource("Compose Multiplatform, Jetpack Compose, AndroidX", APACHE, "apache-2.0.txt", Platform.entries.toSet()),
    OpenSource("Skiko", APACHE, "apache-2.0.txt", notAndroid),
    OpenSource("Skia", BSD, "skia.txt", notAndroid),
    OpenSource("Kotlin Wrappers", APACHE, "apache-2.0.txt", setOf(Platform.WEB)),
    OpenSource("js-joda", BSD, "js-joda.txt", setOf(Platform.WEB)),
    OpenSource("Noto Sans KR", "SIL Open Font License 1.1", "noto-sans-kr.txt", setOf(Platform.WEB)),
    // jpackage copies the runtime's own license files into runtime/legal.
    OpenSource("OpenJDK", "GPL v2 with the Classpath Exception", null, setOf(Platform.DESKTOP)),
)

@Composable
internal fun AboutSection() {
    var showLicenses by rememberSaveable { mutableStateOf(false) }

    SectionTitle(stringResource(Res.string.about))
    Text(stringResource(Res.string.about_privacy))
    Text(stringResource(Res.string.about_trademark), color = MaterialTheme.colorScheme.onSurfaceVariant)
    TextButton(onClick = { showLicenses = true }) { Text(stringResource(Res.string.licenses)) }
    if (showLicenses) LicensesDialog(onClose = { showLicenses = false })
}

@Composable
private fun LicensesDialog(onClose: () -> Unit) {
    AlertDialog(
        onDismissRequest = onClose,
        confirmButton = { TextButton(onClick = onClose) { Text(stringResource(Res.string.close)) } },
        title = { Text(stringResource(Res.string.licenses)) },
        text = {
            Column(Modifier.verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(16.dp)) {
                Text(stringResource(Res.string.licenses_intro))
                openSource.filter { platform in it.platforms }.forEach { key(it.name) { OpenSourceEntry(it) } }
            }
        },
    )
}

@Composable
private fun OpenSourceEntry(entry: OpenSource) {
    var expanded by rememberSaveable { mutableStateOf(false) }

    Column {
        Text(entry.name, style = MaterialTheme.typography.titleSmall)
        Text(entry.license, color = MaterialTheme.colorScheme.onSurfaceVariant)
        TextButton(onClick = { expanded = !expanded }, contentPadding = PaddingValues(0.dp)) {
            Text(stringResource(if (expanded) Res.string.hide_details else Res.string.show_license))
        }
        if (expanded) {
            val text = entry.file?.let { licenseText(it) } ?: stringResource(Res.string.runtime_licenses)
            Text(text, style = MaterialTheme.typography.bodySmall)
        }
    }
}

/** The text of a license file, with its paragraphs joined up so that they fit narrow screens. */
@OptIn(ExperimentalResourceApi::class)
@Composable
private fun licenseText(file: String): String {
    val text by produceState("", file) { value = Res.readBytes("files/licenses/$file").decodeToString() }
    return text.replace("\r", "").split(Regex("\n\\s*\n")).joinToString("\n\n") { paragraph ->
        paragraph.lines().joinToString(" ") { it.trim() }.trim()
    }
}
