package com.example.demo

import androidx.compose.foundation.layout.*
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import demo.app.shared.generated.resources.*
import org.jetbrains.compose.resources.stringArrayResource
import org.jetbrains.compose.resources.stringResource

@Composable
internal fun UsesScreen() {
    var category by rememberSaveable { mutableStateOf<UseCategory?>(null) }

    Page {
        FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            FilterChip(
                selected = category == null,
                onClick = { category = null },
                label = { Text(stringResource(Res.string.all)) },
            )
            UseCategory.entries.forEach { option ->
                FilterChip(
                    selected = category == option,
                    onClick = { category = option },
                    label = { Text(stringResource(option.label)) },
                )
            }
        }
        coffeeUses.filter { category == null || it.category == category }.forEach { use ->
            key(use.id) { UseCard(use) }
        }
    }
}

@Composable
private fun UseCard(use: CoffeeUse) {
    var expanded by rememberSaveable { mutableStateOf(false) }

    Card(onClick = { expanded = !expanded }, modifier = Modifier.fillMaxWidth()) {
        Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Text(stringResource(use.name), style = MaterialTheme.typography.titleMedium)
            Text(stringResource(use.summary), color = MaterialTheme.colorScheme.onSurfaceVariant)
            if (expanded) {
                SectionTitle(stringResource(Res.string.you_need))
                BulletList(stringArrayResource(use.items))
                SectionTitle(stringResource(Res.string.how_to))
                NumberedList(stringArrayResource(use.steps))
                use.note?.let { Note(stringResource(it)) }
            }
            Text(
                stringResource(if (expanded) Res.string.hide_details else Res.string.show_details),
                color = MaterialTheme.colorScheme.primary,
                style = MaterialTheme.typography.labelLarge,
            )
        }
    }
}
