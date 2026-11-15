package com.tokenquota.widget.ui

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.tokenquota.widget.domain.QuotaLoadState
import java.time.ZoneId

@Composable
fun QuotaCard(item: QuotaDisplayItem) {
    val isError = item.snapshot.state is QuotaLoadState.Error
    Card(
        modifier = Modifier.fillMaxWidth(),
        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(14.dp),
        ) {
            Text(
                text = item.providerName,
                color = MaterialTheme.colorScheme.primary,
                fontSize = 15.sp,
                fontWeight = FontWeight.Medium,
            )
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
    }
}