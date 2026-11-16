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
import io.ktor.client.request.header
import io.ktor.http.ContentType
import io.ktor.http.HttpHeaders
import io.ktor.http.HttpStatusCode
import io.ktor.http.headersOf
import io.ktor.http.parameters
import io.ktor.serialization.kotlinx.json.json
import java.time.Clock
import java.time.Instant
import java.time.ZoneId
import java.time.ZonedDateTime
import kotlinx.coroutines.test.runTest
import kotlinx.serialization.json.Json
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class CpaTokenUsageProviderTest {
    @Test
    fun `queries local today and retention usage across all sources`() = runTest {
        val requests = mutableListOf<HttpRequestData>()
        val client = httpClient(requests) {
            respond(
                """{"schema_version":1,"generated_at":"2026-11-16T02:00:00Z","range":"custom","summary":{"requests":2,"failed_requests":0,"input_tokens":1000,"output_tokens":200,"reasoning_tokens":0,"cached_tokens":0,"cache_read_tokens":300,"cache_creation_tokens":40,"total_tokens":1200,"total_latency_ns":1,"total_ttft_ns":1,"latency_samples":1,"ttft_samples":1},"groups":[],"series":[],"model_series":[],"sources":["https://api.deepseek.com","https://open.bigmodel.cn/api/coding/paas/v4"]}""",
                HttpStatusCode.OK,
                jsonHeaders,
            )
        }

        val snapshot = CpaTokenUsageProvider(
            client = client,
            clock = Clock.fixed(NOW, ZoneId.of("Asia/Shanghai")),
        ).fetch(providerConfig())

        assertEquals(2, requests.size)
        assertEquals("/v0/management/plugins/cap-token-usage-tracker/stats", requests[0].url.encodedPath)
        assertEquals("custom", requests[0].url.parameters["range"])
        assertTrue(requests[0].url.parameters["source"] == null)
        assertEquals("2026-11-15T16:00:00Z", requests[0].url.parameters["start"])
        assertEquals("2026-11-16T02:00:00Z", requests[0].url.parameters["end"])
        assertEquals("retention", requests[1].url.parameters["range"])
        assertTrue(requests[1].url.parameters["source"] == null)
        assertEquals("local-only-management-key", requests[0].headers["X-Management-Key"])
        assertEquals("local-only-management-key", requests[1].headers["X-Management-Key"])
        assertEquals(QuotaLoadState.Success, snapshot.state)
        assertEquals(Instant.parse("2026-11-16T02:00:00Z"), snapshot.updatedAt)
        assertEquals(0, java.math.BigDecimal("2500").compareTo(snapshot.usedAmount))
        assertEquals("本地 Token 用量", snapshot.planName)
        val today = snapshot.todayUsage
        val total = snapshot.totalUsage
        assertEquals(2L, today?.requests)
        assertEquals(1_000L, today?.inputTokens)
        assertEquals(200L, today?.outputTokens)
        assertEquals(300L, today?.cacheReadTokens)
        assertEquals(40L, today?.cacheCreationTokens)
        assertEquals(1_200L, today?.totalTokens)
        assertEquals(4L, total?.requests)
        assertEquals(2_000L, total?.inputTokens)
        assertEquals(500L, total?.outputTokens)
        assertEquals(2_500L, total?.totalTokens)
    }

    @Test
    fun `unauthorized response returns authentication error`() = runTest {
        val client = httpClient { respond("""{"error":"invalid management key"}""", HttpStatusCode.Unauthorized, jsonHeaders) }

        val snapshot = CpaTokenUsageProvider(client).fetch(providerConfig())

        val state = snapshot.state
        assertTrue(state is QuotaLoadState.Error && state.message == "认证失败，请检查管理密钥")
    }

    @Test
    fun `response without summary returns parsing error`() = runTest {
        val client = httpClient { respond("""{"schema_version":1}""", HttpStatusCode.OK, jsonHeaders) }

        val snapshot = CpaTokenUsageProvider(client).fetch(providerConfig())

        val state = snapshot.state
        assertTrue(state is QuotaLoadState.Error && state.message == "CPA 用量响应无法解析")
    }

    private fun httpClient(
        requests: MutableList<HttpRequestData> = mutableListOf(),
        firstResponse: MockRequestHandleScope.() -> HttpResponseData,
    ): HttpClient {
        var retentionResponse: (MockRequestHandleScope.() -> HttpResponseData)? = null
        val engine = MockEngine { request ->
            requests.add(request)
            val handler = retentionResponse
            if (handler == null) {
                retentionResponse = {
                    respond(
                        """{"schema_version":1,"generated_at":"2026-11-16T02:00:00Z","range":"retention","summary":{"requests":4,"failed_requests":0,"input_tokens":2000,"output_tokens":500,"reasoning_tokens":0,"cached_tokens":0,"cache_read_tokens":600,"cache_creation_tokens":80,"total_tokens":2500,"total_latency_ns":1,"total_ttft_ns":1,"latency_samples":1,"ttft_samples":1},"groups":[],"series":[],"model_series":[],"sources":["https://api.deepseek.com","https://open.bigmodel.cn/api/coding/paas/v4"]}""",
                        HttpStatusCode.OK,
                        jsonHeaders,
                    )
                }
                firstResponse()
            } else {
                handler()
            }
        }
        return HttpClient(engine) {
            install(ContentNegotiation) {
                json(Json { ignoreUnknownKeys = true })
            }
        }
    }

    private val jsonHeaders = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())

    private fun providerConfig() = ProviderConfig(
        id = "cpa-deepseek",
        name = "CPA 本地用量",
        type = "cpa-token-usage",
        baseUrl = "http://127.0.0.1:8317",
        endpoint = "/v0/management/plugins/cap-token-usage-tracker/stats",
        apiKey = "local-only-management-key",
    )

    private companion object {
        val NOW: Instant = ZonedDateTime.of(2026, 11, 16, 10, 0, 0, 0, ZoneId.of("Asia/Shanghai")).toInstant()
    }
}
