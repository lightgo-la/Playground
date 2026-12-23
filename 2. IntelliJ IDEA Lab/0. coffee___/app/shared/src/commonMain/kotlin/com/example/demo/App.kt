package com.example.demo

import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.saveable.rememberSaveableStateHolder
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.painter.Painter
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.tooling.preview.Preview
import androidx.compose.ui.unit.dp
import androidx.navigationevent.NavigationEventInfo
import androidx.navigationevent.compose.NavigationBackHandler
import androidx.navigationevent.compose.rememberNavigationEventState
import demo.app.shared.generated.resources.Res
import demo.app.shared.generated.resources.app_icon
import demo.app.shared.generated.resources.app_title
import demo.app.shared.generated.resources.tab_brew
import demo.app.shared.generated.resources.tab_uses
import org.jetbrains.compose.resources.painterResource
import org.jetbrains.compose.resources.stringResource

private val tabs = listOf(Res.string.tab_brew, Res.string.tab_uses)

@Composable
fun appTitle(): String = stringResource(Res.string.app_title)

@Composable
fun appIcon(): Painter = painterResource(Res.drawable.app_icon)

@Composable
@Preview
fun App(navigator: Navigator = rememberNavigator()) {
    CoffeeTheme {
        var tab by rememberSaveable { mutableIntStateOf(0) }
        val openMethod = brewMethods.find { it.id == navigator.openMethodId }

        val brews = rememberSaveable(saver = Brews.Saver) { Brews() }
        var soundOn by rememberSaveable { mutableStateOf(true) }
        val alerts = LocalStepAlerts.current ?: rememberStepAlerts()
        brewMethods.forEach { method ->
            if (method.timedSteps.isNotEmpty()) key(method.id) { TimerWatch(method, brews, soundOn, alerts) }
        }

        // Keeps each screen as it was left (scroll, filter) while another one is shown.
        val screens = rememberSaveableStateHolder()

        NavigationBackHandler(
            state = rememberNavigationEventState(NavigationEventInfo.None),
            isBackEnabled = openMethod != null,
            onBackCompleted = navigator::close,
        )

        Surface(Modifier.fillMaxSize()) {
            Column(Modifier.safeDrawingPadding()) {
                if (openMethod != null) {
                    screens.SaveableStateProvider(openMethod.id) {
                        BrewDetailScreen(
                            method = openMethod,
                            brew = brews[openMethod],
                            onBrew = { brews[openMethod] = it },
                            soundOn = soundOn,
                            onSoundOn = { soundOn = it },
                            onBack = navigator::close,
                        )
                    }
                } else {
                    PrimaryTabRow(selectedTabIndex = tab) {
                        tabs.forEachIndexed { index, title ->
                            Tab(
                                selected = tab == index,
                                onClick = { tab = index },
                                text = { Text(stringResource(title), style = MaterialTheme.typography.titleMedium) },
                            )
                        }
                    }
                    screens.SaveableStateProvider("tab $tab") {
                        when (tab) {
                            0 -> BrewListScreen(onOpen = { navigator.open(it.id) })
                            else -> UsesScreen()
                        }
                    }
                }
            }
        }
    }
}

@Composable
fun RetryScreen(message: String, action: String, onRetry: () -> Unit) {
    CoffeeTheme {
        Surface(Modifier.fillMaxSize()) {
            Column(
                modifier = Modifier.safeDrawingPadding().padding(24.dp),
                verticalArrangement = Arrangement.spacedBy(16.dp, Alignment.CenterVertically),
                horizontalAlignment = Alignment.CenterHorizontally,
            ) {
                Text(message)
                Button(onClick = onRetry) { Text(action) }
            }
        }
    }
}

/** A scrolling page whose content stays at a readable width on wide windows. */
@Composable
internal fun Page(content: @Composable ColumnScope.() -> Unit) {
    Box(Modifier.fillMaxSize().verticalScroll(rememberScrollState()), contentAlignment = Alignment.TopCenter) {
        Column(
            modifier = Modifier.widthIn(max = 680.dp).fillMaxWidth().padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
            content = content,
        )
    }
}

@Composable
internal fun SectionTitle(text: String) {
    Text(
        text,
        modifier = Modifier.padding(top = 12.dp).semantics { heading() },
        style = MaterialTheme.typography.titleMedium,
    )
}

@Composable
internal fun NumberedList(lines: List<String>) {
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        lines.forEachIndexed { index, line -> MarkedLine("${index + 1}.", line) }
    }
}

@Composable
internal fun BulletList(lines: List<String>) {
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        lines.forEach { MarkedLine("•", it) }
    }
}

@Composable
private fun MarkedLine(marker: String, text: String) {
    Row {
        Text(marker, Modifier.widthIn(min = 24.dp).padding(end = 4.dp), softWrap = false, color = MaterialTheme.colorScheme.primary)
        Text(text)
    }
}
