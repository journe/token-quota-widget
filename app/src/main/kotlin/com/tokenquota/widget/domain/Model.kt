package com.tokenquota.widget.domain

import kotlinx.serialization.Serializable
import java.math.BigDecimal
import java.time.Instant
import java.time.LocalDate

@Serializable
data class WidgetConfig(
    val refreshIntervalMinutes: Int = 5,
    val providers: List<ProviderConfig> = emptyList(),
) {
    fun normalized(): WidgetConfig {
        val uniqueIds = uniqueProviderIds()
        return copy(
            refreshIntervalMinutes = refreshIntervalMinutes.coerceIn(MIN_REFRESH_MINUTES, MAX_REFRESH_MINUTES),
            providers = providers.filter { provider ->
                provider.enabled && provider.hasRequiredFields() && provider.id in uniqueIds
            },
        )
    }

    fun validate(): List<String> = buildList {
        if (refreshIntervalMinutes < MIN_REFRESH_MINUTES) {
            add("刷新间隔不能小于 $MIN_REFRESH_MINUTES 分钟")
        }
        if (refreshIntervalMinutes > MAX_REFRESH_MINUTES) {
            add("刷新间隔不能大于 $MAX_REFRESH_MINUTES 分钟")
        }
        providers
            .filterNot { provider -> provider.hasRequiredFields() }
            .forEach { provider ->
                add("供应商配置不完整：${provider.name.ifBlank { provider.id.ifBlank { "未命名" } } }")
            }
        duplicateProviderIds().forEach { id ->
            add("供应商 id 重复：$id")
        }
    }

    private fun uniqueProviderIds(): Set<String> = providers
        .groupBy { provider -> provider.id }
        .filterValues { providersWithId -> providersWithId.size == 1 }
        .keys

    private fun duplicateProviderIds(): Set<String> = providers
        .groupBy { provider -> provider.id }
        .filterKeys { id -> id.isNotBlank() }
        .filterValues { providersWithId -> providersWithId.size > 1 }
        .keys

    companion object {
        private const val MIN_REFRESH_MINUTES = 1
        private const val MAX_REFRESH_MINUTES = 60
    }
}

@Serializable
data class ProviderConfig(
    val id: String,
    val name: String,
    val type: String,
    val baseUrl: String = "",
    val endpoint: String = "",
    val apiKey: String = "",
    val enabled: Boolean = true,
    val mapping: CustomJsonMapping = CustomJsonMapping(),
) {
    internal fun hasRequiredFields(): Boolean =
        id.isNotBlank() && name.isNotBlank() && type.isNotBlank()
}

@Serializable
data class CustomJsonMapping(
    val remainingPath: String? = null,
    val usedPath: String? = null,
    val totalPath: String? = null,
    val currencyPath: String? = null,
    val expiresAtPath: String? = null,
)

data class QuotaDetail(
    val modelCode: String,
    val usage: Long?,
)

data class QuotaWindow(
    val label: String,
    val usedPercentage: BigDecimal?,
    val resetsAt: Instant? = null,
    val usedAmount: BigDecimal? = null,
    val totalAmount: BigDecimal? = null,
    val details: List<QuotaDetail> = emptyList(),
)

data class UsageStatistics(
    val actualCost: BigDecimal? = null,
    val cacheCreationTokens: Long? = null,
    val cacheReadTokens: Long? = null,
    val cost: BigDecimal? = null,
    val inputTokens: Long? = null,
    val outputTokens: Long? = null,
    val requests: Long? = null,
    val totalTokens: Long? = null,
)

data class QuotaSnapshot(
    val providerId: String,
    val state: QuotaLoadState = QuotaLoadState.Loading,
    val remainingAmount: BigDecimal? = null,
    val usedAmount: BigDecimal? = null,
    val totalAmount: BigDecimal? = null,
    val currency: String? = null,
    val todayUsage: UsageStatistics? = null,
    val totalUsage: UsageStatistics? = null,
    val planName: String? = null,
    val quotaWindows: List<QuotaWindow> = emptyList(),
    val expiresAt: LocalDate? = null,
    val updatedAt: Instant = Instant.EPOCH,
)

sealed interface QuotaLoadState {
    data object Loading : QuotaLoadState

    data object Success : QuotaLoadState

    data class Error(
        val message: String,
    ) : QuotaLoadState
}
