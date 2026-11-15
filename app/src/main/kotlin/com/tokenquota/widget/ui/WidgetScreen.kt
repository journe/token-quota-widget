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
import androidx.compose.material3.Button
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.tokenquota.widget.domain.QuotaSnapshot
import java.time.Instant
import java.time.ZoneId

data class QuotaDisplayItem(
    val providerName: String,
    val snapshot: QuotaSnapshot,
)

data class WidgetUiState(
    val items: List<QuotaDisplayItem> = emptyList(),
    val isRefreshing: Boolean = false,
    val lastUpdatedAt: Instant? = null,
)

@Composable
fun WidgetScreen(
    state: WidgetUiState,
    onRefresh: () -> Unit,
) {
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
            )
            if (state.items.isEmpty()) {
                EmptyState()
            } else {
                ProviderList(state.items)
            }
        }
    }
}

@Composable
private fun Header(
    title: String,
    updatedAt: Instant?,
    isRefreshing: Boolean,
    onRefresh: () -> Unit,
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
        Button(
            onClick = onRefresh,
            enabled = !isRefreshing,
        ) {
            Text(text = if (isRefreshing) "刷新中" else "刷新")
        }
    }
}

@Composable
private fun EmptyState() {
    Text(
        text = "暂无供应商配置。请在用户目录添加 config.json 后重启应用。",
        color = Color(0xFFB8C0CC),
        fontSize = 14.sp,
        modifier = Modifier.padding(top = 24.dp),
    )
}

@Composable
private fun ColumnScope.ProviderList(items: List<QuotaDisplayItem>) {
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .verticalScroll(rememberScrollState())
            .padding(top = 16.dp),
        verticalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        items.forEach { item ->
            QuotaCard(item)
        }
    }
}
