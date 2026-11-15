package com.tokenquota.widget.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsHoveredAsState
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.selection.selectable
import androidx.compose.material3.FilterChipDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.compositeOver
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp

private val ChipHorizontalPadding = 16.dp
private const val HoverStateLayerAlpha = 0.08f

@Composable
internal fun ProviderTemplateChip(
    text: String,
    selected: Boolean,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val colorScheme = MaterialTheme.colorScheme
    val shape = FilterChipDefaults.shape
    val containerColor = if (selected) colorScheme.secondaryContainer else Color.Transparent
    val contentColor = if (selected) colorScheme.onSecondaryContainer else colorScheme.onSurfaceVariant
    val borderColor = if (selected) Color.Transparent else colorScheme.outlineVariant
    val borderWidth = if (selected) 0.dp else 1.dp
    val interactionSource = remember { MutableInteractionSource() }
    val hovered by interactionSource.collectIsHoveredAsState()
    val hoverColor = colorScheme.onSurface.copy(alpha = HoverStateLayerAlpha)
    val effectiveContainerColor = if (hovered) hoverColor.compositeOver(containerColor) else containerColor

    Box(
        modifier = modifier
            .defaultMinSize(minHeight = FilterChipDefaults.Height)
            .clip(shape)
            .background(effectiveContainerColor)
            .then(
                if (borderWidth > 0.dp) {
                    Modifier.border(borderWidth, borderColor, shape)
                } else {
                    Modifier
                },
            )
            .selectable(
                selected = selected,
                interactionSource = interactionSource,
                indication = null,
                role = Role.Checkbox,
                onClick = onClick,
            ),
        contentAlignment = Alignment.Center,
    ) {
        Text(
            text = text,
            color = contentColor,
            style = MaterialTheme.typography.labelLarge,
            maxLines = 1,
            modifier = Modifier.padding(horizontal = ChipHorizontalPadding),
        )
    }
}
