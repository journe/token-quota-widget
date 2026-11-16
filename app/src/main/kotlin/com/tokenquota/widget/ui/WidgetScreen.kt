package com.tokenquota.widget.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.FolderOpen
import androidx.compose.material.icons.rounded.Refresh
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.tokenquota.widget.domain.ProviderConfig
import com.tokenquota.widget.domain.QuotaSnapshot
import java.time.Instant
import java.time.ZoneId

data class QuotaDisplayItem(
    val provider: ProviderConfig,
    val snapshot: QuotaSnapshot,
) {
    val providerName: String
        get() = provider.name
}

data class WidgetUiState(
    val items: List<QuotaDisplayItem> = emptyList(),
    val isRefreshing: Boolean = false,
    val lastUpdatedAt: Instant? = null,
)

@Composable
fun WidgetScreen(
    state: WidgetUiState,
    onAddProvider: (ProviderConfig) -> Boolean,
    onDeleteProvider: (String) -> Boolean,
    onOpenConfigFolder: () -> Unit,
    onRefresh: () -> Unit,
    onUpdateProvider: (ProviderConfig) -> Boolean,
) {
    var showAddDialog by remember { mutableStateOf(false) }
    var editingProvider by remember { mutableStateOf<ProviderConfig?>(null) }
    MaterialTheme(
        colorScheme = darkColorScheme(
            background = Color(0xFF101418),
            surface = Color(0xFF182029),
            primary = Color.White,
            error = Color(0xFFFF8A80),
        ),
    ) {
        Column(
            modifier = Modifier
                .fillMaxSize()
                .background(MaterialTheme.colorScheme.background)
                .padding(horizontal = 16.dp, vertical = 12.dp),
        ) {
            Header(
                title = "Token 额度面板",
                updatedAt = state.lastUpdatedAt,
                isRefreshing = state.isRefreshing,
                onRefresh = onRefresh,
                onAddClick = { showAddDialog = true },
                onOpenConfigFolder = onOpenConfigFolder,
            )
            if (showAddDialog) {
                AddProviderDialog(
                    visible = true,
                    onSave = onAddProvider,
                    onDismiss = { showAddDialog = false },
                )
            }
            val providerToEdit = editingProvider
            if (providerToEdit != null) {
                AddProviderDialog(
                    visible = true,
                    initialProvider = providerToEdit,
                    onSave = onUpdateProvider,
                    onDismiss = { editingProvider = null },
                )
            }
            if (state.items.isEmpty()) {
                EmptyState()
            } else {
                ProviderList(
                    items = state.items,
                    onDelete = onDeleteProvider,
                    onEdit = { editingProvider = it },
                    onRefresh = onRefresh,
                )
            }
        }
    }
}

@Composable
private fun Header(
    title: String,
    updatedAt: Instant?,
    isRefreshing: Boolean,
    onAddClick: () -> Unit,
    onRefresh: () -> Unit,
    onOpenConfigFolder: () -> Unit,
) {
    Row(
        modifier = Modifier.fillMaxWidth(),
        horizontalArrangement = Arrangement.SpaceBetween,
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Column {
            Text(
                text = title,
                color = MaterialTheme.colorScheme.primary,
                fontSize = 20.sp,
                fontWeight = FontWeight.SemiBold,
            )
            Text(
                text = if (updatedAt == null) "上次 --:--" else "上次更新 ${QuotaDisplayText.time(updatedAt, ZoneId.of("Asia/Shanghai"))}",
                color = Color(0xFF8D98A7),
                fontSize = 12.sp,
            )
        }
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            IconButton(onClick = onAddClick) {
                Icon(
                    imageVector = Icons.Rounded.Add,
                    contentDescription = "添加供应商",
                    tint = Color.White
                )
            }
            IconButton(onClick = onOpenConfigFolder) {
                Icon(
                    imageVector = Icons.Rounded.FolderOpen,
                    contentDescription = "打开配置目录",
                    tint = Color.White
                )
            }
            IconButton(
                onClick = onRefresh,
                enabled = !isRefreshing,
            ) {
                Icon(
                    imageVector = Icons.Rounded.Refresh,
                    contentDescription = if (isRefreshing) "正在刷新" else "刷新额度",
                    tint = Color.White
                )
            }
        }
    }
}

@Composable
private fun EmptyState() {
    Text(
        text = "暂无供应商配置。点击“添加”创建 config.json。",
        color = Color(0xFFB8C0CC),
        fontSize = 14.sp,
        modifier = Modifier.padding(top = 24.dp),
    )
}

@Composable
private fun ColumnScope.ProviderList(
    items: List<QuotaDisplayItem>,
    onDelete: (String) -> Boolean,
    onEdit: (ProviderConfig) -> Unit,
    onRefresh: () -> Unit,
) {
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .verticalScroll(rememberScrollState())
            .padding(top = 16.dp),
        verticalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        items.forEach { item ->
            QuotaCard(
                item = item,
                onDelete = { onDelete(item.provider.id) },
                onEdit = { onEdit(item.provider) },
                onRefresh = onRefresh,
            )
        }
    }
}
