package com.tokenquota.widget.data.providers

import com.tokenquota.widget.domain.ProviderConfig
import com.tokenquota.widget.domain.QuotaLoadState
import io.ktor.client.HttpClient
import io.ktor.client.engine.mock.MockEngine
import io.ktor.client.engine.mock.MockRequestHandleScope
import io.ktor.client.engine.mock.respond
import io.ktor.client.plugins.contentnegotiation.ContentNegotiation
import io.ktor.client.request.HttpRequestData
import io.ktor.client.request.HttpResponseData
import io.ktor.http.ContentType
import io.ktor.http.HttpHeaders
import io.ktor.http.HttpStatusCode
import io.ktor.http.headersOf
import io.ktor.serialization.kotlinx.json.json
import java.math.BigDecimal
import kotlinx.coroutines.test.runTest
import kotlinx.serialization.json.Json
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class OneTokenProviderTest {
    @Test
    fun `queries usage endpoint with bearer api key and parses quota mode`() = runTest {
        val requests = mutableListOf<HttpRequestData>()
        val client = httpClient(requests) {
            respond(
                """{"mode":"quota_limited","status":"active","unit":"USD","quota":{"limit":100,"used":25.5,"remaining":74.5},"usage":{"today":{"actual_cost":2.27091959,"cache_creation_tokens":0,"cache_read_tokens":77715200,"cost":11.354598,"input_tokens":8364942,"output_tokens":358838,"requests":358,"total_tokens":86438980},"total":{"actual_cost":5.94258664,"cache_creation_tokens":0,"cache_read_tokens":172890761,"cost":29.71293252,"input_tokens":16245958,"output_tokens":1136669,"requests":1097,"total_tokens":190273388}}}""",
                HttpStatusCode.OK,
                jsonHeaders,
            )
        }

        val snapshot = OneTokenProvider(client).fetch(providerConfig())

        assertEquals(
            "https://proxy.onetoken.uk/v1/usage?days=30&timezone=Asia%2FShanghai",
            requests.single().url.toString(),
        )
        assertEquals("Bearer local-only-key", requests.single().headers[HttpHeaders.Authorization])
        assertEquals(0, BigDecimal("74.5").compareTo(snapshot.remainingAmount))
        assertEquals(0, BigDecimal("25.5").compareTo(snapshot.usedAmount))
        assertEquals(0, BigDecimal("100").compareTo(snapshot.totalAmount))
        assertEquals("CNY", snapshot.currency)
        assertEquals(QuotaLoadState.Success, snapshot.state)
        val today = snapshot.todayUsage
        val total = snapshot.totalUsage
        assertEquals(BigDecimal("2.27091959"), today?.actualCost)
        assertEquals(0L, today?.cacheCreationTokens)
        assertEquals(77_715_200L, today?.cacheReadTokens)
        assertEquals(BigDecimal("11.354598"), today?.cost)
        assertEquals(8_364_942L, today?.inputTokens)
        assertEquals(358_838L, today?.outputTokens)
        assertEquals(358L, today?.requests)
        assertEquals(86_438_980L, today?.totalTokens)
        assertEquals(BigDecimal("5.94258664"), total?.actualCost)
        assertEquals(0L, total?.cacheCreationTokens)
        assertEquals(172_890_761L, total?.cacheReadTokens)
        assertEquals(BigDecimal("29.71293252"), total?.cost)
        assertEquals(16_245_958L, total?.inputTokens)
        assertEquals(1_136_669L, total?.outputTokens)
        assertEquals(1_097L, total?.requests)
        assertEquals(190_273_388L, total?.totalTokens)
    }

    @Test
    fun `parses wallet balance mode and total cost`() = runTest {
        val client = httpClient {
            respond(
                """{"mode":"wallet","remaining":18.25,"usage":{"total":{"actual_cost":81.75}}}""",
                HttpStatusCode.OK,
                jsonHeaders,
            )
        }

        val snapshot = OneTokenProvider(client).fetch(providerConfig())

        assertEquals(0, BigDecimal("18.25").compareTo(snapshot.remainingAmount))
        assertEquals(0, BigDecimal("81.75").compareTo(snapshot.usedAmount))
        assertEquals(null, snapshot.totalAmount)
        assertEquals("CNY", snapshot.currency)
        assertEquals(QuotaLoadState.Success, snapshot.state)
    }

    @Test
    fun `unauthorized response returns authentication error`() = runTest {
        val client = httpClient { respond("""{"code":"API_KEY_REQUIRED"}""", HttpStatusCode.Unauthorized, jsonHeaders) }

        val snapshot = OneTokenProvider(client).fetch(providerConfig())

        val state = snapshot.state
        assertTrue(state is QuotaLoadState.Error && state.message == "认证失败，请检查 API Key")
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
        id = "onetoken-provider",
        name = "中转站",
        type = "onetoken",
        baseUrl = "https://proxy.onetoken.uk",
        endpoint = "/v1/usage",
        apiKey = "local-only-key",
    )
}
