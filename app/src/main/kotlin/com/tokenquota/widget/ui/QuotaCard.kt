package com.tokenquota.widget.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.tokenquota.widget.domain.QuotaLoadState
import java.time.ZoneId

@Composable
fun QuotaCard(
    item: QuotaDisplayItem,
    onDelete: () -> Unit,
    onEdit: () -> Unit,
    onRefresh: () -> Unit,
) {
    if (item.provider.type == "zai-coding-plan") {
        ZaiCodingPlanCard(
            item = item,
            onDelete = onDelete,
            onEdit = onEdit,
            onRefresh = onRefresh,
        )
        return
    }
    val isError = item.snapshot.state is QuotaLoadState.Error
    val usageRows = QuotaDisplayText.usageRows(item.snapshot)
    val quotaWindowRows = QuotaDisplayText.quotaWindowRows(item.snapshot, ZoneId.of("Asia/Shanghai"))
    Card(
        modifier = Modifier.fillMaxWidth(),
        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
    ) {
        Column {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(14.dp),
                horizontalArrangement = Arrangement.spacedBy(12.dp),
                verticalAlignment = Alignment.Top,
            ) {
                Column(
                    modifier = Modifier.weight(1f),
                ) {
                    Text(
                        text = item.providerName,
                        color = MaterialTheme.colorScheme.primary,
                        fontSize = 15.sp,
                        fontWeight = FontWeight.Medium,
                    )
                    item.snapshot.planName?.let { planName ->
                        Text(
                            text = planName,
                            color = Color(0xFF8D98A7),
                            fontSize = 12.sp,
                        )
                    }
                    Text(
                        text = QuotaDisplayText.amount(item.snapshot),
                        color = if (isError) {
                            MaterialTheme.colorScheme.error
                        } else {
                            MaterialTheme.colorScheme.primary
                        },
                        fontSize = 18.sp,
                    )
                    Text(
                        text = "更新 ${QuotaDisplayText.updatedAt(item.snapshot, ZoneId.of("Asia/Shanghai"))}",
                        color = Color(0xFF8D98A7),
                        fontSize = 12.sp,
                    )
                }
                Row(
                    horizontalArrangement = Arrangement.spacedBy(4.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    TextButton(onClick = onEdit) {
                        Text(text = "修改")
                    }
                    TextButton(onClick = onDelete) {
                        Text(
                            text = "删除",
                            color = MaterialTheme.colorScheme.error,
                        )
                    }
                }
            }
            if (quotaWindowRows.isNotEmpty()) {
                QuotaWindowTable(quotaWindowRows)
            }
            if (usageRows.isNotEmpty()) {
                UsageTable(usageRows)
            }
        }
    }
}

@Composable
private fun QuotaWindowTable(rows: List<QuotaWindowDisplayRow>) {
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .padding(start = 14.dp, end = 14.dp, bottom = 14.dp),
        verticalArrangement = Arrangement.spacedBy(5.dp),
    ) {
        Row(modifier = Modifier.fillMaxWidth()) {
            Text(
                text = "额度周期",
                color = Color(0xFF8D98A7),
                fontSize = 11.sp,
                modifier = Modifier.weight(1.2f),
            )
            Text(
                text = "已用",
                color = Color(0xFF8D98A7),
                fontSize = 11.sp,
                textAlign = TextAlign.End,
                modifier = Modifier.weight(0.7f),
            )
            Text(
                text = "重置时间",
                color = Color(0xFF8D98A7),
                fontSize = 11.sp,
                textAlign = TextAlign.End,
                modifier = Modifier.weight(1f),
            )
        }
        rows.forEach { row ->
            Row(modifier = Modifier.fillMaxWidth()) {
                Text(
                    text = row.label,
                    color = Color(0xFFB8C0CC),
                    fontSize = 11.sp,
                    modifier = Modifier.weight(1.2f),
                )
                Text(
                    text = row.used,
                    color = MaterialTheme.colorScheme.primary,
                    fontSize = 11.sp,
                    textAlign = TextAlign.End,
                    modifier = Modifier.weight(0.7f),
                )
                Text(
                    text = row.resetsAt,
                    color = MaterialTheme.colorScheme.primary,
                    fontSize = 11.sp,
                    textAlign = TextAlign.End,
                    modifier = Modifier.weight(1f),
                )
            }
        }
    }
}

@Composable
private fun UsageTable(rows: List<UsageDisplayRow>) {
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .padding(start = 14.dp, end = 14.dp, bottom = 14.dp),
        verticalArrangement = Arrangement.spacedBy(5.dp),
    ) {
        UsageRow(
            label = "指标",
            today = "今日",
            total = "累计",
            labelColor = Color(0xFF8D98A7),
            valueColor = Color(0xFF8D98A7),
        )
        rows.forEach { row ->
            UsageRow(
                label = row.label,
                today = row.today,
                total = row.total,
                labelColor = Color(0xFFB8C0CC),
                valueColor = MaterialTheme.colorScheme.primary,
            )
        }
    }
}

@Composable
private fun UsageRow(
    label: String,
    today: String,
    total: String,
    labelColor: Color,
    valueColor: Color,
) {
    Row(modifier = Modifier.fillMaxWidth()) {
        Text(
            text = label,
            color = labelColor,
            fontSize = 11.sp,
            modifier = Modifier.weight(1.45f),
        )
        Text(
            text = today,
            color = valueColor,
            fontSize = 11.sp,
            textAlign = TextAlign.End,
            modifier = Modifier.weight(1f),
        )
        Text(
            text = total,
            color = valueColor,
            fontSize = 11.sp,
            textAlign = TextAlign.End,
            modifier = Modifier.weight(1f),
        )
    }
}
