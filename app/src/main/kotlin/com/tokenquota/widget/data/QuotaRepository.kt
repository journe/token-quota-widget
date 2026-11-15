package com.tokenquota.widget.data

import com.tokenquota.widget.domain.ProviderConfig
import com.tokenquota.widget.domain.QuotaLoadState
import com.tokenquota.widget.domain.QuotaSnapshot
import com.tokenquota.widget.domain.WidgetConfig
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.async
import kotlinx.coroutines.awaitAll
import kotlinx.coroutines.coroutineScope

typealias ProviderType = String

interface QuotaProvider {
    suspend fun fetch(config: ProviderConfig): QuotaSnapshot
}

class QuotaRepository(
    private val providers: Map<ProviderType, QuotaProvider>,
) {
    suspend fun refreshAll(config: WidgetConfig): List<QuotaSnapshot> = coroutineScope {
        config.normalized().providers.map { providerConfig ->
            async { refreshProvider(providerConfig) }
        }.awaitAll()
    }

    private suspend fun refreshProvider(config: ProviderConfig): QuotaSnapshot {
        val provider = providers[config.type]
            ?: return errorSnapshot(config.id, "未知供应商类型：${config.type}")
        return try {
            provider.fetch(config)
        } catch (exception: Throwable) {
            if (exception is CancellationException) {
                throw exception
            }
            errorSnapshot(config.id, "网络请求失败")
        }
    }

    private fun errorSnapshot(providerId: String, message: String) = QuotaSnapshot(
        providerId = providerId,
        state = QuotaLoadState.Error(message),
    )
}
