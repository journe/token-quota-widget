package com.tokenquota.widget.ui

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.tokenquota.widget.domain.QuotaLoadState
import com.tokenquota.widget.domain.QuotaWindow
import java.math.BigDecimal
import java.time.Instant

@Composable
fun ZaiCodingPlanCard(
    item: QuotaDisplayItem,
    onDelete: () -> Unit,
    onEdit: () -> Unit,
    onRefresh: () -> Unit,
) {
    val now = Instant.now()
    val isError = item.snapshot.state is QuotaLoadState.Error
    Card(
        modifier = Modifier.fillMaxWidth(),
        shape = RoundedCornerShape(12.dp),
        border = BorderStroke(1.dp, Color(0xFF30343D)),
        colors = CardDefaults.cardColors(containerColor = Color(0xFF1C1E22)),
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            CardHeader(item, onDelete, onEdit)
            Row(
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(
                    text = "套餐",
                    color = Color(0xFFB7BDC8),
                    fontSize = 14.sp,
                    fontWeight = FontWeight.Medium,
                )
                Text(
                    text = item.snapshot.planName ?: "未知套餐",
                    color = Color(0xFFF3F4F6),
                    fontSize = 15.sp,
                    fontWeight = FontWeight.Bold,
                )
            }
            if (isError) {
                Text(
                    text = QuotaDisplayText.amount(item.snapshot),
                    color = MaterialTheme.colorScheme.error,
                    fontSize = 13.sp,
                )
            } else {
                item.snapshot.quotaWindows.forEach { window ->
                    ZaiQuotaRow(window = window, now = now)
                }
            }
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.End,
            ) {
                OutlinedButton(onClick = onRefresh) {
                    Text(text = "↻ 刷新额度")
                }
            }
        }
    }
}

@Composable
private fun CardHeader(
    item: QuotaDisplayItem,
    onDelete: () -> Unit,
    onEdit: () -> Unit,
) {
    Row(
        modifier = Modifier.fillMaxWidth(),
        horizontalArrangement = Arrangement.spacedBy(10.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(
            modifier = Modifier
                .size(30.dp)
                .clip(RoundedCornerShape(7.dp))
                .background(Color(0xFF2563EB)),
            contentAlignment = Alignment.Center,
        ) {
            Text(
                text = "Z",
                color = Color.White,
                fontSize = 16.sp,
                fontWeight = FontWeight.Bold,
            )
        }
        Text(
            text = item.providerName,
            color = Color(0xFFF3F4F6),
            fontSize = 17.sp,
            fontWeight = FontWeight.SemiBold,
            modifier = Modifier.weight(1f),
        )
        TextButton(onClick = onEdit) {
            Text(text = "✎", color = Color(0xFFD1D5DB), fontSize = 16.sp)
        }
        TextButton(onClick = onDelete) {
            Text(text = "删除", color = Color(0xFF9CA3AF), fontSize = 11.sp)
        }
    }
}

@Composable
private fun ZaiQuotaRow(window: QuotaWindow, now: Instant) {
    val remaining = QuotaDisplayText.remainingPercentage(window)
    val countdown = QuotaDisplayText.resetCountdown(window.resetsAt, now)
    val color = quotaColor(window)
    Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(
                text = window.label,
                color = Color(0xFFD1D5DB),
                fontSize = 14.sp,
                fontWeight = FontWeight.Medium,
                modifier = Modifier.weight(1f),
            )
            Text(
                text = "剩余 $remaining",
                color = color,
                fontSize = 14.sp,
                fontWeight = FontWeight.Bold,
            )
            Spacer(Modifier.size(6.dp))
            Text(
                text = countdown,
                color = Color(0xFF9CA3AF),
                fontSize = 11.sp,
            )
        }
        Box(
            modifier = Modifier
                .fillMaxWidth()
                .height(6.dp)
                .clip(RoundedCornerShape(3.dp))
                .background(Color(0xFF2A2D35)),
        ) {
            Box(
                modifier = Modifier
                    .fillMaxWidth(remainingFraction(window))
                    .fillMaxHeight()
                    .background(color),
            )
        }
        if (window.details.isNotEmpty()) {
            Text(
                text = mcpDetailText(window),
                color = Color(0xFF8E96A3),
                fontSize = 11.sp,
            )
        }
    }
}

private fun mcpDetailText(window: QuotaWindow): String {
    val used = window.usedAmount?.stripTrailingZeros()?.toPlainString() ?: "-"
    val total = window.totalAmount?.stripTrailingZeros()?.toPlainString() ?: "-"
    val details = window.details.joinToString(", ") { detail ->
        "${detail.modelCode} ${detail.usage ?: 0}"
    }
    return if (details.isBlank()) "$used / $total" else "$used / $total · $details"
}

private fun remainingFraction(window: QuotaWindow): Float {
    val used = window.usedPercentage ?: BigDecimal.ZERO
    val remaining = BigDecimal(100) - used.coerceIn(BigDecimal.ZERO, BigDecimal(100))
    return remaining.toFloat().coerceIn(0f, 100f) / 100f
}

private fun quotaColor(window: QuotaWindow): Color {
    val remaining = BigDecimal(100) -
        (window.usedPercentage?.coerceIn(BigDecimal.ZERO, BigDecimal(100)) ?: BigDecimal.ZERO)
    return when {
        remaining <= BigDecimal(10) -> Color(0xFFF87171)
        remaining <= BigDecimal(30) -> Color(0xFFFBBF24)
        else -> Color(0xFF4ADE80)
    }
}
