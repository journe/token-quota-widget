package com.tokenquota.widget.data.providers

import com.tokenquota.widget.data.QuotaProvider
import com.tokenquota.widget.domain.ProviderConfig
import com.tokenquota.widget.domain.QuotaLoadState
import com.tokenquota.widget.domain.QuotaSnapshot
import com.tokenquota.widget.domain.UsageStatistics
import io.ktor.client.HttpClient
import io.ktor.client.call.body
import io.ktor.client.request.get
import io.ktor.client.request.header
import io.ktor.client.request.parameter
import io.ktor.http.HttpStatusCode
import io.ktor.http.isSuccess
import java.math.BigDecimal
import java.time.Instant
import kotlinx.coroutines.CancellationException
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive

class OneTokenProvider(
    private val client: HttpClient,
) : QuotaProvider {
    override suspend fun fetch(config: ProviderConfig): QuotaSnapshot = try {
        fetchSnapshot(config)
    } catch (exception: Throwable) {
        if (exception is CancellationException) throw exception
        errorSnapshot(config.id, NETWORK_ERROR)
    }

    private suspend fun fetchSnapshot(config: ProviderConfig): QuotaSnapshot {
        val response = client.get(config.baseUrl + config.endpoint) {
            header("Authorization", "Bearer ${config.apiKey}")
            parameter("days", USAGE_DAYS)
            parameter("timezone", TIMEZONE)
        }
        if (response.status == HttpStatusCode.Unauthorized || response.status == HttpStatusCode.Forbidden) {
            return errorSnapshot(config.id, AUTHENTICATION_ERROR)
        }
        if (!response.status.isSuccess()) return errorSnapshot(config.id, NETWORK_ERROR)

        val root = response.body<JsonObject>()
        return buildSnapshot(config.id, root)
    }

    private fun buildSnapshot(providerId: String, root: JsonObject): QuotaSnapshot {
        val quota = root.obj("quota")
        val usage = root.obj("usage")
        val remaining = quota?.amount("remaining") ?: root.amount("remaining")
        if (remaining == null || remaining < BigDecimal.ZERO) {
            return errorSnapshot(providerId, PARSING_ERROR)
        }
        return QuotaSnapshot(
            providerId = providerId,
            state = QuotaLoadState.Success,
            remainingAmount = remaining,
            usedAmount = quota?.amount("used") ?: usage?.obj("total")?.amount("actual_cost"),
            totalAmount = quota?.amount("limit"),
            currency = CURRENCY,
            todayUsage = usage?.usageStatistics("today"),
            totalUsage = usage?.usageStatistics("total"),
            updatedAt = Instant.now(),
        )
    }

    private fun errorSnapshot(providerId: String, message: String) = QuotaSnapshot(
        providerId = providerId,
        state = QuotaLoadState.Error(message),
    )

    private fun JsonElement.obj(key: String): JsonObject? = (this as? JsonObject)?.get(key) as? JsonObject

    private fun JsonObject.amount(key: String): BigDecimal? {
        val primitive = get(key) as? JsonPrimitive ?: return null
        return primitive.content.toBigDecimalOrNull()
    }

    private fun JsonObject.longValue(key: String): Long? {
        val primitive = get(key) as? JsonPrimitive ?: return null
        return primitive.content.toLongOrNull()
    }

    private fun JsonObject.usageStatistics(key: String): UsageStatistics? {
        val statistics = obj(key) ?: return null
        return UsageStatistics(
            actualCost = statistics.amount("actual_cost"),
            cacheCreationTokens = statistics.longValue("cache_creation_tokens"),
            cacheReadTokens = statistics.longValue("cache_read_tokens"),
            cost = statistics.amount("cost"),
            inputTokens = statistics.longValue("input_tokens"),
            outputTokens = statistics.longValue("output_tokens"),
            requests = statistics.longValue("requests"),
            totalTokens = statistics.longValue("total_tokens"),
        )
    }

    private companion object {
        const val USAGE_DAYS = 30
        const val TIMEZONE = "Asia/Shanghai"
        const val CURRENCY = "CNY"
        const val AUTHENTICATION_ERROR = "认证失败，请检查 API Key"
        const val NETWORK_ERROR = "网络请求失败"
        const val PARSING_ERROR = "接口响应无法解析"
    }
}