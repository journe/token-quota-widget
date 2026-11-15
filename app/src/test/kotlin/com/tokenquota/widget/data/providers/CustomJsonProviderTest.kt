package com.tokenquota.widget.data.providers

import com.tokenquota.widget.domain.CustomJsonMapping
import com.tokenquota.widget.domain.ProviderConfig
import com.tokenquota.widget.domain.QuotaLoadState
import io.ktor.client.HttpClient
import io.ktor.client.request.HttpResponseData
import io.ktor.client.engine.mock.MockEngine
import io.ktor.client.engine.mock.MockRequestHandleScope
import io.ktor.client.engine.mock.respond
import io.ktor.client.plugins.contentnegotiation.ContentNegotiation
import io.ktor.client.request.HttpRequestData
import io.ktor.http.ContentType
import io.ktor.http.HttpHeaders
import io.ktor.http.HttpStatusCode
import io.ktor.http.headersOf
import io.ktor.serialization.kotlinx.json.json
import kotlinx.coroutines.test.runTest
import kotlinx.serialization.json.Json
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import java.math.BigDecimal
import java.time.LocalDate

class CustomJsonProviderTest {
    @Test
    fun `forbidden response returns authentication error`() = runTest {
        val provider = CustomJsonProvider(httpClient { respond("{}", HttpStatusCode.Forbidden, jsonHeaders) })

        val snapshot = provider.fetch(providerConfig())

        val state = snapshot.state
        assertTrue(state is QuotaLoadState.Error && state.message == "认证失败，请检查 API Key")
    }

    @Test
    fun `sends authorization and parses configured json paths`() = runTest {
        val requests = mutableListOf<HttpRequestData>()
        val client = httpClient(requests) {
            respond(
                """{"data":{"remaining":"12.4","used":7.6,"total":2e1,"currency":"USD","expires_at":"2026-12-31"}}""",
                HttpStatusCode.OK,
                jsonHeaders,
            )
        }
        val provider = CustomJsonProvider(client)

        val snapshot = provider.fetch(providerConfig())

        assertEquals("https://api.example.com/v1/quota", requests.single().url.toString())
        assertEquals("Bearer local-only-key", requests.single().headers[HttpHeaders.Authorization])
        assertEquals(0, BigDecimal("12.4").compareTo(snapshot.remainingAmount))
        assertEquals(0, BigDecimal("7.6").compareTo(snapshot.usedAmount))
        assertEquals(0, BigDecimal("20").compareTo(snapshot.totalAmount))
        assertEquals("USD", snapshot.currency)
        assertEquals(LocalDate.of(2026, 12, 31), snapshot.expiresAt)
        assertEquals(QuotaLoadState.Success, snapshot.state)
    }

    @Test
    fun `unauthorized response returns authentication error`() = runTest {
        val provider = CustomJsonProvider(httpClient { respond("{}", HttpStatusCode.Unauthorized, jsonHeaders) })

        val snapshot = provider.fetch(providerConfig())

        val state = snapshot.state
        assertTrue(state is QuotaLoadState.Error && state.message == "认证失败，请检查 API Key")
    }

    @Test
    fun `missing remaining field returns parsing error`() = runTest {
        val provider = CustomJsonProvider(
            httpClient { respond("""{"data":{"used":"7.6"}}""", HttpStatusCode.OK, jsonHeaders) },
        )

        val snapshot = provider.fetch(providerConfig())

        val state = snapshot.state
        assertTrue(state is QuotaLoadState.Error && state.message == "接口响应无法解析")
    }

    @Test
    fun `parses deep seek balance array fields`() = runTest {
        val provider = CustomJsonProvider(
            httpClient {
                respond(
                    """{"is_available":true,"balance_infos":[{"currency":"CNY","total_balance":"110.00","granted_balance":"10.00","topped_up_balance":"100.00"}]}""",
                    HttpStatusCode.OK,
                    jsonHeaders,
                )
            },
        )

        val snapshot = provider.fetch(deepSeekConfig())

        assertEquals(QuotaLoadState.Success, snapshot.state)
        assertEquals(0, BigDecimal("110.00").compareTo(snapshot.remainingAmount))
        assertEquals("CNY", snapshot.currency)
    }

    private fun httpClient(
        requests: MutableList<HttpRequestData> = mutableListOf(),
        responseProvider: MockRequestHandleScope.() -> HttpResponseData,
    ): HttpClient {
        val engine = MockEngine { request ->
            requests.add(request)
            responseProvider()
        }
        return HttpClient(engine) {
            install(ContentNegotiation) {
                json(Json { ignoreUnknownKeys = true })
            }
        }
    }

    private val jsonHeaders = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())

    private fun providerConfig() = ProviderConfig(
        id = "custom-provider",
        name = "自定义供应商",
        type = "custom-json",
        baseUrl = "https://api.example.com",
        endpoint = "/v1/quota",
        apiKey = "local-only-key",
        mapping = CustomJsonMapping(
            remainingPath = "data.remaining",
            usedPath = "data.used",
            totalPath = "data.total",
            currencyPath = "data.currency",
            expiresAtPath = "data.expires_at",
        ),
    )

    private fun deepSeekConfig() = ProviderConfig(
        id = "deepseek-provider",
        name = "DeepSeek",
        type = "custom-json",
        baseUrl = "https://api.deepseek.com",
        endpoint = "/user/balance",
        apiKey = "local-only-key",
        mapping = CustomJsonMapping(
            remainingPath = "balance_infos.0.total_balance",
            currencyPath = "balance_infos.0.currency",
        ),
    )
}
