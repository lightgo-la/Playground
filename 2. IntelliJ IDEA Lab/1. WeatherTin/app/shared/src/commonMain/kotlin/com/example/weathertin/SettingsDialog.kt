package com.example.weathertin

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.RadioButton
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import org.jetbrains.compose.resources.stringResource
import weathertin.app.shared.generated.resources.*

@Composable
fun SettingsDialog(units: Units, serverAddress: String, onSave: (Units, String) -> Unit, onDismiss: () -> Unit) {
    var chosen by rememberSaveable { mutableStateOf(units) }
    var address by rememberSaveable { mutableStateOf(serverAddress) }
    val normalized = normalizeServerAddress(address)

    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(stringResource(Res.string.settings)) },
        text = {
            Column(Modifier.verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                Column(Modifier.selectableGroup()) {
                    Units.entries.forEach { unit ->
                        Row(
                            Modifier.fillMaxWidth().heightIn(min = 48.dp)
                                .selectable(unit == chosen, role = Role.RadioButton) { chosen = unit },
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            RadioButton(unit == chosen, onClick = null)
                            Text("  ${unit.temperatureSymbol}, ${unit.windSymbol}")
                        }
                    }
                }
                OutlinedTextField(
                    address, { address = it },
                    label = { Text(stringResource(Res.string.server_address)) },
                    placeholder = { Text("http://localhost:8080") },
                    supportingText = {
                        Text(stringResource(if (normalized == null) Res.string.server_invalid else Res.string.server_help))
                    },
                    isError = normalized == null,
                    singleLine = true,
                )
            }
        },
        confirmButton = {
            TextButton({ normalized?.let { onSave(chosen, it) } }, enabled = normalized != null) {
                Text(stringResource(Res.string.save))
            }
        },
        dismissButton = { TextButton(onDismiss) { Text(stringResource(Res.string.cancel)) } },
    )
}
