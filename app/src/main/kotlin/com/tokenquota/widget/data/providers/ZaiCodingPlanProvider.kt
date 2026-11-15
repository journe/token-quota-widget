package com.tokenquota.widget.data.providers

import com.tokenquota.widget.data.QuotaProvider
import com.tokenquota.widget.domain.ProviderConfig
import com.tokenquota.widget.domain.QuotaLoadState
import com.tokenquota.widget.domain.QuotaSnapshot
import com.tokenquota.widget.domain.QuotaWindow
import com.tokenquota.widget.domain.QuotaDetail
import io.ktor.client.HttpClient
import io.ktor.client.call.body
import io.ktor.client.request.get
import io.ktor.client.request.header
import io.ktor.http.HttpStatusCode
import io.ktor.http.isSuccess
import java.math.BigDecimal
import java.net.URI
import java.time.Instant
import kotlinx.coroutines.CancellationException
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive

class ZaiCodingPlanProvider(
    private val client: HttpClient,
) : QuotaProvider {
    override suspend fun fetch(config: ProviderConfig): QuotaSnapshot = try {
        fetchSnapshot(config)
    } catch (exception: Throwable) {
        if (exception is CancellationException) throw exception
        errorSnapshot(config.id, exception.toUserMessage())
    }

    private suspend fun fetchSnapshot(config: ProviderConfig): QuotaSnapshot {
        val origin = config.baseUrl.toOrigin()
        val quotaRoot = getJsonObject(origin + config.endpoint, config)
        val quotaData = quotaRoot.obj("data") ?: throw ParsingException
        val limits = (quotaData["limits"] as? JsonArray)
            ?.filterIsInstance<JsonObject>()
            ?: throw ParsingException
        val fiveHourLimit = limits.findLimit(FIVE_HOUR_UNIT) ?: throw ParsingException
        val weeklyLimit = limits.findLimit(WEEKLY_UNIT) ?: throw ParsingException
        val mcpLimit = limits.findTimeLimit()
        val subscription = runCatching { getJsonObject(origin + SUBSCRIPTION_PATH, config) }.getOrNull()
        val planName = subscription?.subscriptionPlanName() ?: quotaData.textValue("level")

        return QuotaSnapshot(
            providerId = config.id,
            state = QuotaLoadState.Success,
            remainingAmount = BigDecimal(100) - (weeklyLimit.number("percentage") ?: BigDecimal.ZERO),
            totalAmount = BigDecimal(100),
            planName = planName,
            quotaWindows = buildList {
                add(fiveHourLimit.toQuotaWindow("5 小时限额"))
                add(weeklyLimit.toQuotaWindow("周限额"))
                mcpLimit?.let { add(it.toQuotaWindow("MCP 工具额度")) }
            },
            updatedAt = Instant.now(),
        )
    }

    private suspend fun getJsonObject(url: String, config: ProviderConfig): JsonObject {
        val response = client.get(url) {
            header("Authorization", config.authorization())
        }
        if (response.status == HttpStatusCode.Unauthorized || response.status == HttpStatusCode.Forbidden) {
            throw AuthenticationException
        }
        if (!response.status.isSuccess()) throw NetworkException
        val root = response.body<JsonObject>()
        val code = root.number("code")?.toInt()
        if (code == 401 || code == 1001) throw AuthenticationException
        if (code != 200) throw NetworkException
        return root
    }

    private fun ProviderConfig.authorization(): String =
        if (URI(baseUrl).host.endsWith("bigmodel.cn")) apiKey else "Bearer $apiKey"

    private fun String.toOrigin(): String {
        val uri = URI(this)
        val port = if (uri.port > 0) ":${uri.port}" else ""
        return "${uri.scheme}://${uri.host}$port"
    }

    private fun JsonObject.subscriptionPlanName(): String? {
        val records = this["data"] as? JsonArray ?: return null
        val first = records.firstOrNull() as? JsonObject ?: return null
        return first.textValue("productName")
    }

    private fun List<JsonObject>.findLimit(unit: Int): JsonObject? =
        firstOrNull { limit ->
            (limit.textValue("type") == TOKENS_LIMIT || limit.textValue("type") == CREDIT_LIMIT) &&
                limit.number("unit")?.toInt() == unit
        }

    private fun JsonObject.toQuotaWindow(label: String) = QuotaWindow(
        label = label,
        usedPercentage = number("percentage"),
        resetsAt = number("nextResetTime")?.toLong()?.let(Instant::ofEpochMilli),
        usedAmount = number("currentValue"),
        totalAmount = number("usage"),
        details = (this["usageDetails"] as? JsonArray)
            ?.mapNotNull { detail ->
                val item = detail as? JsonObject ?: return@mapNotNull null
                val modelCode = item.textValue("modelCode") ?: return@mapNotNull null
                QuotaDetail(modelCode = modelCode, usage = item.number("usage")?.toLong())
            }
            .orEmpty(),
    )


    private fun JsonElement.obj(key: String): JsonObject? = (this as? JsonObject)?.get(key) as? JsonObject

    private fun JsonObject.number(key: String): BigDecimal? {
        val primitive = this[key] as? JsonPrimitive ?: return null
        return primitive.content.toBigDecimalOrNull()
    }

    private fun List<JsonObject>.findTimeLimit(): JsonObject? =
        firstOrNull { it.textValue("type") == TIME_LIMIT }

    private fun JsonObject.textValue(key: String): String? {
        val primitive = this[key] as? JsonPrimitive ?: return null
        return primitive.content.ifBlank { null }
    }

    private fun Throwable.toUserMessage(): String = when (this) {
        AuthenticationException -> AUTHENTICATION_ERROR
        ParsingException -> PARSING_ERROR
        else -> NETWORK_ERROR
    }

    private fun errorSnapshot(providerId: String, message: String) = QuotaSnapshot(
        providerId = providerId,
        state = QuotaLoadState.Error(message),
    )

    private object AuthenticationException : RuntimeException()
    private object ParsingException : RuntimeException()
    private object NetworkException : RuntimeException()

    private companion object {
        const val SUBSCRIPTION_PATH = "/api/biz/subscription/list"
        const val TIME_LIMIT = "TIME_LIMIT"
        const val TOKENS_LIMIT = "TOKENS_LIMIT"
        const val CREDIT_LIMIT = "CREDIT_LIMIT"
        const val FIVE_HOUR_UNIT = 3
        const val WEEKLY_UNIT = 6
        const val AUTHENTICATION_ERROR = "认证失败，请检查 API Key"
        const val NETWORK_ERROR = "网络请求失败"
        const val PARSING_ERROR = "接口响应无法解析"
    }
}
