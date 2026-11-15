package com.tokenquota.widget.data.providers

import com.tokenquota.widget.data.QuotaProvider
import com.tokenquota.widget.domain.ProviderConfig
import com.tokenquota.widget.domain.QuotaLoadState
import com.tokenquota.widget.domain.QuotaSnapshot
import io.ktor.client.HttpClient
import io.ktor.client.call.body
import io.ktor.client.request.get
import io.ktor.client.request.header
import io.ktor.http.HttpStatusCode
import io.ktor.http.isSuccess
import io.ktor.serialization.JsonConvertException
import java.math.BigDecimal
import java.time.Instant
import java.time.LocalDate
import java.time.format.DateTimeParseException
import kotlinx.coroutines.CancellationException
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive

class CustomJsonProvider(
    private val client: HttpClient,
) : QuotaProvider {
    override suspend fun fetch(config: ProviderConfig): QuotaSnapshot = try {
        fetchSnapshot(config)
    } catch (exception: Throwable) {
        if (exception is CancellationException) {
            throw exception
        }
        errorSnapshot(config.id, exception.toUserMessage())
    }

    private suspend fun fetchSnapshot(config: ProviderConfig): QuotaSnapshot {
        val response = client.get(config.baseUrl + config.endpoint) {
            header("Authorization", "Bearer ${config.apiKey}")
        }
        if (response.status == HttpStatusCode.Unauthorized || response.status == HttpStatusCode.Forbidden) {
            return errorSnapshot(config.id, AUTHENTICATION_ERROR)
        }
        if (!response.status.isSuccess()) {
            return errorSnapshot(config.id, NETWORK_ERROR)
        }
        val root = response.body<JsonObject>()
        return buildSnapshot(config, root)
    }

    private fun buildSnapshot(config: ProviderConfig, root: JsonObject): QuotaSnapshot {
        val mapping = config.mapping
        val remaining = mapping.remainingPath?.let { path -> root.amount(path) }
            ?: return errorSnapshot(config.id, PARSING_ERROR)

        return QuotaSnapshot(
            providerId = config.id,
            state = QuotaLoadState.Success,
            remainingAmount = remaining,
            usedAmount = mapping.usedPath?.let { path -> root.amount(path) },
            totalAmount = mapping.totalPath?.let { path -> root.amount(path) },
            currency = mapping.currencyPath?.let { path -> root.textValue(path) },
            expiresAt = mapping.expiresAtPath?.let { path -> root.localDate(path) },
            updatedAt = Instant.now(),
        )
    }

    private fun errorSnapshot(providerId: String, message: String) = QuotaSnapshot(
        providerId = providerId,
        state = QuotaLoadState.Error(message),
    )

    private fun JsonElement.at(path: String): JsonElement? {
        var current: JsonElement? = this
        for (key in path.split('.')) {
            current = when (val element = current) {
                is JsonObject -> element[key]
                is JsonArray -> key.toIntOrNull()?.let(element::getOrNull)
                else -> null
            }
        }
        return current
    }

    private fun JsonObject.amount(path: String): BigDecimal? {
        val primitive = at(path) as? JsonPrimitive ?: return null
        return primitive.content.toBigDecimalOrNull()
    }

    private fun JsonObject.textValue(path: String): String? {
        val primitive = at(path) as? JsonPrimitive ?: return null
        return primitive.content.ifBlank { null }
    }

    private fun JsonObject.localDate(path: String): LocalDate? {
        val value = textValue(path) ?: return null
        return try {
            LocalDate.parse(value)
        } catch (_: DateTimeParseException) {
            null
        }
    }

    private fun Throwable.toUserMessage(): String = when (this) {
        is JsonConvertException -> PARSING_ERROR
        else -> NETWORK_ERROR
    }

    private companion object {
        const val AUTHENTICATION_ERROR = "认证失败，请检查 API Key"
        const val NETWORK_ERROR = "网络请求失败"
        const val PARSING_ERROR = "接口响应无法解析"
    }
}
