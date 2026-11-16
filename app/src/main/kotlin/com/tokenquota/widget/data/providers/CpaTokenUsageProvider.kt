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
import java.time.Clock
import java.time.Instant
import java.time.ZoneId
import java.time.ZonedDateTime
import java.time.format.DateTimeFormatter
import kotlinx.coroutines.CancellationException
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive

class CpaTokenUsageProvider(
    private val client: HttpClient,
    private val clock: Clock = Clock.systemDefaultZone(),
) : QuotaProvider {
    override suspend fun fetch(config: ProviderConfig): QuotaSnapshot = try {
        fetchSnapshot(config)
    } catch (exception: ManagementAuthenticationException) {
        errorSnapshot(config.id, AUTHENTICATION_ERROR)
    } catch (exception: Throwable) {
        if (exception is CancellationException) throw exception
        errorSnapshot(config.id, NETWORK_ERROR)
    }

    private suspend fun fetchSnapshot(config: ProviderConfig): QuotaSnapshot {
        val now = ZonedDateTime.now(clock).withZoneSameInstant(ZONE)
        val todayStart = now.toLocalDate().atStartOfDay(ZONE).toInstant()
        val today = requestStats(config, "custom") {
            parameter("start", DateTimeFormatter.ISO_INSTANT.format(todayStart))
            parameter("end", DateTimeFormatter.ISO_INSTANT.format(now.toInstant()))
        }
        val total = requestStats(config, "retention")
        val todaySummary = today.obj("summary") ?: return errorSnapshot(config.id, PARSING_ERROR)
        val totalSummary = total.obj("summary") ?: return errorSnapshot(config.id, PARSING_ERROR)
        val totalUsage = totalSummary.usageStatistics()
        return QuotaSnapshot(
            providerId = config.id,
            state = QuotaLoadState.Success,
            usedAmount = totalUsage.totalTokens?.let(BigDecimal::valueOf),
            planName = LOCAL_USAGE_PLAN,
            todayUsage = todaySummary.usageStatistics(),
            totalUsage = totalUsage,
            updatedAt = total.instant(GENERATED_AT) ?: Instant.now(clock),
        )
    }

    private suspend fun requestStats(
        config: ProviderConfig,
        range: String,
        parameters: io.ktor.client.request.HttpRequestBuilder.() -> Unit = {},
    ): JsonObject {
        val response = client.get(config.baseUrl + config.endpoint) {
            header(MANAGEMENT_KEY_HEADER, config.apiKey)
            parameter("range", range)
            parameters()
        }
        if (response.status == HttpStatusCode.Unauthorized || response.status == HttpStatusCode.Forbidden) {
            throw ManagementAuthenticationException
        }
        if (!response.status.isSuccess()) throw NetworkRequestException
        return response.body()
    }

    private fun errorSnapshot(providerId: String, message: String) = QuotaSnapshot(
        providerId = providerId,
        state = QuotaLoadState.Error(message),
    )

    private fun JsonElement.obj(key: String): JsonObject? = (this as? JsonObject)?.get(key) as? JsonObject

    private fun JsonObject.textValue(key: String): String? =
        (get(key) as? JsonPrimitive)?.content

    private fun JsonObject.longValue(key: String): Long? =
        textValue(key)?.toLongOrNull()

    private fun JsonObject.instant(key: String): Instant? =
        textValue(key)?.let(Instant::parse)

    private fun JsonObject.usageStatistics() = UsageStatistics(
        cacheCreationTokens = longValue("cache_creation_tokens"),
        cacheReadTokens = longValue("cache_read_tokens"),
        inputTokens = longValue("input_tokens"),
        outputTokens = longValue("output_tokens"),
        requests = longValue("requests"),
        totalTokens = longValue("total_tokens"),
    )

    private object ManagementAuthenticationException : Exception()
    private object NetworkRequestException : Exception()

    private companion object {
        const val MANAGEMENT_KEY_HEADER = "X-Management-Key"
        const val GENERATED_AT = "generated_at"
        const val LOCAL_USAGE_PLAN = "本地 Token 用量"
        val ZONE: ZoneId = ZoneId.of("Asia/Shanghai")
        const val AUTHENTICATION_ERROR = "认证失败，请检查管理密钥"
        const val NETWORK_ERROR = "网络请求失败"
        const val PARSING_ERROR = "CPA 用量响应无法解析"
    }
}