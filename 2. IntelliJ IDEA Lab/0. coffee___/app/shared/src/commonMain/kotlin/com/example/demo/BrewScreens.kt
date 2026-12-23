package com.example.demo

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.text.TextAutoSize
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.keepScreenOn
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import demo.app.shared.generated.resources.*
import kotlinx.coroutines.delay
import org.jetbrains.compose.resources.stringArrayResource
import org.jetbrains.compose.resources.stringResource
import kotlin.math.roundToInt

@Composable
internal fun BrewListScreen(onOpen: (BrewMethod) -> Unit) {
    Page {
        brewMethods.forEach { method ->
            Card(onClick = { onOpen(method) }, modifier = Modifier.fillMaxWidth()) {
                Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                    FlowRow(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
                        Text(
                            stringResource(method.name),
                            Modifier.alignByBaseline(),
                            style = MaterialTheme.typography.titleMedium,
                        )
                        Text(
                            stringResource(method.time),
                            Modifier.alignByBaseline(),
                            color = MaterialTheme.colorScheme.primary,
                            style = MaterialTheme.typography.labelLarge,
                        )
                    }
                    Text(stringResource(method.summary), color = MaterialTheme.colorScheme.onSurfaceVariant)
                }
            }
        }
        SectionTitle(stringResource(Res.string.fix_taste))
        BulletList(stringArrayResource(Res.array.fix_taste_items))
        SectionTitle(stringResource(Res.string.good_to_know))
        BulletList(stringArrayResource(Res.array.good_to_know_items))
        AboutSection()
    }
}

@Composable
internal fun BrewDetailScreen(
    method: BrewMethod,
    brew: Brew,
    onBrew: (Brew) -> Unit,
    soundOn: Boolean,
    onSoundOn: (Boolean) -> Unit,
    onBack: () -> Unit,
) {
    val water = method.water(brew.dose, brew.strength)

    Page {
        TextButton(onClick = onBack) { Text(stringResource(Res.string.back_to_list)) }
        // A name is one word, so with very large text it shrinks to fit instead of breaking in two.
        val titleStyle = MaterialTheme.typography.headlineMedium
        BasicText(
            stringResource(method.name),
            Modifier.semantics { heading() },
            style = titleStyle.copy(color = LocalContentColor.current),
            maxLines = 1,
            autoSize = TextAutoSize.StepBased(maxFontSize = titleStyle.fontSize),
        )
        Text(stringResource(method.summary), color = MaterialTheme.colorScheme.onSurfaceVariant)

        Fact(stringResource(Res.string.grind), stringResource(method.grind))
        Fact(stringResource(Res.string.temperature), stringResource(method.temperature))
        Fact(stringResource(Res.string.time), stringResource(method.time))

        SectionTitle(stringResource(Res.string.amount))
        AmountPicker(method, brew, onBrew, water)

        val prep = stringArrayResource(method.prep)
        val finish = stringArrayResource(method.finish)
        if (method.timedSteps.isEmpty()) {
            SectionTitle(stringResource(Res.string.steps))
            NumberedList(prep + finish)
        } else {
            SectionTitle(stringResource(Res.string.get_ready))
            NumberedList(prep)
            SectionTitle(stringResource(Res.string.with_timer))
            BrewTimer(method, brew.stopwatch, { onBrew(brew.copy(stopwatch = it)) }, water, soundOn, onSoundOn)
            SectionTitle(stringResource(Res.string.finish_up))
            BulletList(finish)
        }
        method.note?.let { Note(stringResource(it)) }
    }
}

@Composable
private fun Fact(label: String, value: String) {
    Row {
        Text(label, Modifier.width(110.dp), color = MaterialTheme.colorScheme.onSurfaceVariant)
        Text(value, fontWeight = FontWeight.Medium)
    }
}

@Composable
internal fun Note(text: String) {
    Text(
        text,
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(8.dp))
            .background(MaterialTheme.colorScheme.primaryContainer)
            .padding(12.dp),
        color = MaterialTheme.colorScheme.onPrimaryContainer,
    )
}

@Composable
private fun AmountPicker(method: BrewMethod, brew: Brew, onBrew: (Brew) -> Unit, water: Int) {
    val dose = brew.dose
    val coffeeLabel = stringResource(Res.string.coffee)
    Row(horizontalArrangement = Arrangement.spacedBy(32.dp)) {
        Quantity(coffeeLabel, stringResource(Res.string.grams, dose))
        Quantity(
            stringResource(if (method.measuresYield) Res.string.espresso_yield else Res.string.water),
            method.formatWater(water),
        )
    }
    // One stop per gram, so that the arrow keys move by a whole gram too.
    val slider = remember {
        SliderState(
            value = dose.toFloat(),
            steps = method.doses.last - method.doses.first - 1,
            trackRange = method.doses.first.toFloat()..method.doses.last.toFloat(),
        )
    }
    slider.value = dose.toFloat()
    Slider(
        state = slider,
        onValueChange = { onBrew(brew.copy(dose = it.roundToInt())) },
        modifier = Modifier.semantics { contentDescription = coffeeLabel },
        track = { SliderDefaults.Track(sliderState = it, drawTick = { _, _ -> }) },
    )
    if (method.ratios.size > 1) {
        FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            Strength.entries.forEach { option ->
                FilterChip(
                    selected = brew.strength == option,
                    onClick = { onBrew(brew.copy(strength = option)) },
                    label = { Text(stringResource(option.label)) },
                )
            }
        }
    }
}

@Composable
private fun Quantity(label: String, value: String) {
    Column {
        Text(label, color = MaterialTheme.colorScheme.onSurfaceVariant, style = MaterialTheme.typography.labelLarge)
        Text(value, style = MaterialTheme.typography.headlineSmall)
    }
}

@Composable
private fun BrewMethod.formatWater(amount: Int): String =
    stringResource(if (measuresYield) Res.string.grams else Res.string.millilitres, amount)

/** How much should be in the brewer when the step ends. */
@Composable
internal fun BrewMethod.pourTarget(step: TimedStep, water: Int): String? =
    step.pourShare?.let { stringResource(Res.string.up_to, formatWater((water * it).roundToInt())) }

@Composable
private fun BrewTimer(
    method: BrewMethod,
    stopwatch: Stopwatch,
    onStopwatch: (Stopwatch) -> Unit,
    water: Int,
    soundOn: Boolean,
    onSoundOn: (Boolean) -> Unit,
) {
    val now = LocalNow.current
    val limit = method.timerLimitSeconds * 1000L
    var time by remember { mutableLongStateOf(now()) }

    LaunchedEffect(stopwatch) {
        while (stopwatch.isRunning) {
            time = now()
            delay(100)
        }
    }

    val elapsed = stopwatch.elapsed(time).coerceAtMost(limit)
    val second = (elapsed / 1000).toInt()
    val started = elapsed > 0 || stopwatch.isRunning
    val currentStep = method.stepAt(second)

    Column(
        modifier = if (stopwatch.isRunning) Modifier.keepScreenOn() else Modifier,
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        // With large text the buttons do not fit beside the time, so they move below it.
        FlowRow(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            itemVerticalAlignment = Alignment.CenterVertically,
        ) {
            Text(formatTime(second), softWrap = false, style = MaterialTheme.typography.displayMedium)
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                // Always there, so that the other button does not move away under the finger.
                OutlinedButton(onClick = { onStopwatch(Stopwatch()) }, enabled = started) {
                    Text(stringResource(Res.string.reset))
                }
                if (elapsed >= limit) {
                    Text(stringResource(Res.string.timer_done), color = MaterialTheme.colorScheme.primary)
                } else {
                    Button(
                        onClick = { onStopwatch(if (stopwatch.isRunning) stopwatch.pause(now(), limit) else stopwatch.start(now())) },
                    ) {
                        Text(
                            stringResource(
                                when {
                                    stopwatch.isRunning -> Res.string.pause
                                    started -> Res.string.resume
                                    else -> Res.string.start
                                },
                            ),
                        )
                    }
                }
            }
        }
        LinearProgressIndicator(
            progress = { elapsed / (method.totalSeconds * 1000f) },
            modifier = Modifier.fillMaxWidth(),
        )
        method.timedSteps.forEachIndexed { index, step ->
            TimedStepRow(
                time = "${formatTime(method.startOf(index))}–${formatTime(step.endSecond)}",
                text = stringResource(step.text),
                target = method.pourTarget(step, water),
                current = started && index == currentStep,
            )
        }
        FilterChip(
            selected = soundOn,
            onClick = { onSoundOn(!soundOn) },
            label = { Text(stringResource(Res.string.step_alerts)) },
        )
    }
}

@Composable
private fun TimedStepRow(time: String, text: String, target: String?, current: Boolean) {
    val colors = MaterialTheme.colorScheme
    Column(
        Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(8.dp))
            .background(if (current) colors.primaryContainer else Color.Transparent)
            .padding(12.dp),
    ) {
        Row {
            Text(time, Modifier.weight(1f), color = colors.primary, style = MaterialTheme.typography.labelLarge)
            if (target != null) Text(target, style = MaterialTheme.typography.labelLarge)
        }
        Text(text, fontWeight = if (current) FontWeight.Bold else null)
    }
}

internal fun formatTime(seconds: Int): String = "${seconds / 60}:${(seconds % 60).toString().padStart(2, '0')}"
