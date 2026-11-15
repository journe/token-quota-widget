package com.tokenquota.widget.ui

import androidx.compose.ui.tooling.preview.Preview
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import com.tokenquota.widget.domain.ProviderConfig
import com.tokenquota.widget.domain.QuotaDetail
import com.tokenquota.widget.domain.QuotaLoadState
import com.tokenquota.widget.domain.QuotaSnapshot
import com.tokenquota.widget.domain.QuotaWindow
import com.tokenquota.widget.domain.UsageStatistics
import java.math.BigDecimal
import java.time.Instant

@Preview
@Composable
private fun QuotaCardBasicPreview() {
    CardPreviewTheme {
        QuotaCard(
            item = previewItem(
                snapshot = QuotaSnapshot(
                    providerId = "basic",
                    state = QuotaLoadState.Success,
                    remainingAmount = BigDecimal("12.40"),
                    totalAmount = BigDecimal("20.00"),
                    currency = "USD",
                    updatedAt = Instant.parse("2026-11-16T08:30:00Z"),
                ),
            ),
            onDelete = {},
            onEdit = {},
            onRefresh = {},
        )
    }
}

@Preview
@Composable
private fun QuotaCardLoadingPreview() {
    CardPreviewTheme {
        QuotaCard(
            item = previewItem(
                snapshot = QuotaSnapshot(providerId = "loading", state = QuotaLoadState.Loading),
            ),
            onDelete = {},
            onEdit = {},
            onRefresh = {},
        )
    }
}

@Preview
@Composable
private fun QuotaCardErrorPreview() {
    CardPreviewTheme {
        QuotaCard(
            item = previewItem(
                snapshot = QuotaSnapshot(
                    providerId = "error",
                    state = QuotaLoadState.Error("认证失败，请检查 API Key"),
                    updatedAt = Instant.parse("2026-11-16T08:30:00Z"),
                ),
            ),
            onDelete = {},
            onEdit = {},
            onRefresh = {},
        )
    }
}

@Preview
@Composable
private fun QuotaCardUsagePreview() {
    CardPreviewTheme {
        QuotaCard(
            item = previewItem(
                snapshot = usageSnapshot(),
            ),
            onDelete = {},
            onEdit = {},
            onRefresh = {},
        )
    }
}

@Preview
@Composable
private fun QuotaCardQuotaWindowPreview() {
    CardPreviewTheme {
        QuotaCard(
            item = previewItem(snapshot = quotaWindowSnapshot()),
            onDelete = {},
            onEdit = {},
            onRefresh = {},
        )
    }
}

@Preview
@Composable
private fun ZaiCodingPlanCardSuccessPreview() {
    CardPreviewTheme {
        ZaiCodingPlanCard(
            item = previewItem(
                providerType = "zai-coding-plan",
                providerName = "智谱 Coding Plan",
                snapshot = zaiSnapshot(),
            ),
            onDelete = {},
            onEdit = {},
            onRefresh = {},
        )
    }
}

@Preview
@Composable
private fun ZaiCodingPlanCardErrorPreview() {
    CardPreviewTheme {
        ZaiCodingPlanCard(
            item = previewItem(
                providerType = "zai-coding-plan",
                providerName = "智谱 Coding Plan",
                snapshot = QuotaSnapshot(
                    providerId = "zai-error",
                    state = QuotaLoadState.Error("额度服务暂时不可用"),
                    updatedAt = Instant.parse("2026-11-16T08:30:00Z"),
                ),
            ),
            onDelete = {},
            onEdit = {},
            onRefresh = {},
        )
    }
}

@Composable
private fun CardPreviewTheme(content: @Composable () -> Unit) {
    MaterialTheme(
        colorScheme = darkColorScheme(
            background = Color(0xFF101418),
            surface = Color(0xFF182029),
            primary = Color.White,
            error = Color(0xFFFF8A80),
        ),
    ) {
        Box(
            modifier = Modifier
                .width(380.dp)
                .background(MaterialTheme.colorScheme.background)
                .padding(16.dp),
        ) {
            content()
        }
    }
}

private fun previewItem(
    snapshot: QuotaSnapshot,
    providerType: String = "custom-json",
    providerName: String = "供应商",
): QuotaDisplayItem = QuotaDisplayItem(
    provider = ProviderConfig(
        id = snapshot.providerId,
        name = providerName,
        type = providerType,
    ),
    snapshot = snapshot,
)

private fun usageSnapshot(): QuotaSnapshot = QuotaSnapshot(
    providerId = "usage",
    state = QuotaLoadState.Success,
    remainingAmount = BigDecimal("38.20"),
    totalAmount = BigDecimal("100.00"),
    currency = "CNY",
    todayUsage = UsageStatistics(
        actualCost = BigDecimal("2.27"),
        cacheReadTokens = 77_500,
        inputTokens = 836_900,
        outputTokens = 35_800,
        requests = 358,
        totalTokens = 864_300,
    ),
    totalUsage = UsageStatistics(
        actualCost = BigDecimal("5.94"),
        cacheReadTokens = 172_800,
        inputTokens = 1_672_000,
        outputTokens = 71_600,
        requests = 716,
        totalTokens = 1_728_600,
    ),
    updatedAt = Instant.parse("2026-11-16T08:30:00Z"),
)

private fun quotaWindowSnapshot(): QuotaSnapshot = QuotaSnapshot(
    providerId = "window",
    state = QuotaLoadState.Success,
    quotaWindows = listOf(
        QuotaWindow(
            label = "5 小时",
            usedPercentage = BigDecimal("42"),
            resetsAt = Instant.parse("2026-11-16T14:30:00Z"),
        ),
        QuotaWindow(
            label = "周额度",
            usedPercentage = BigDecimal("76"),
            resetsAt = Instant.parse("2026-11-20T14:30:00Z"),
        ),
    ),
    updatedAt = Instant.parse("2026-11-16T08:30:00Z"),
)

private fun zaiSnapshot(): QuotaSnapshot = QuotaSnapshot(
    providerId = "zai",
    state = QuotaLoadState.Success,
    planName = "Max",
    quotaWindows = listOf(
        QuotaWindow(
            label = "5 小时",
            usedPercentage = BigDecimal("42"),
            resetsAt = Instant.parse("2027-01-01T00:00:00Z"),
            usedAmount = BigDecimal("42"),
            totalAmount = BigDecimal("100"),
            details = listOf(QuotaDetail(modelCode = "MCP", usage = 18)),
        ),
    ),
    updatedAt = Instant.parse("2026-11-16T08:30:00Z"),
)
