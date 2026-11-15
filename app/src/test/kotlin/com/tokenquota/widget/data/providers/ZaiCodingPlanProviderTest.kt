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
import java.time.Instant
import kotlinx.coroutines.test.runTest
import kotlinx.serialization.json.Json
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class ZaiCodingPlanProviderTest {
    @Test
    fun `fetches quota and subscription with raw china api key`() = runTest {
        val requests = mutableListOf<HttpRequestData>()
        val client = httpClient(
            requests,
            listOf(
                { respond(quotaResponse(), HttpStatusCode.OK, jsonHeaders) },
                { respond(subscriptionResponse(), HttpStatusCode.OK, jsonHeaders) },
            ),
        )

        val snapshot = ZaiCodingPlanProvider(client).fetch(providerConfig())

        assertEquals(
            listOf(
                "https://open.bigmodel.cn/api/monitor/usage/quota/limit",
                "https://open.bigmodel.cn/api/biz/subscription/list",
            ),
            requests.map { it.url.toString() },
        )
        assertEquals(
            "local-only-key",
            requests.single { it.url.encodedPath.endsWith("limit") }.headers[HttpHeaders.Authorization],
        )
        assertEquals(
            "local-only-key",
            requests.single { it.url.encodedPath.endsWith("list") }.headers[HttpHeaders.Authorization],
        )
        assertEquals("GLM Coding Plan Pro", snapshot.planName)
        assertEquals(0, BigDecimal("96").compareTo(snapshot.remainingAmount))
        assertEquals(0, BigDecimal("100").compareTo(snapshot.totalAmount))
        assertEquals(listOf("5 小时限额", "周限额", "MCP 工具额度"), snapshot.quotaWindows.map { it.label })
        assertEquals(
            listOf(BigDecimal("16.4"), BigDecimal("4"), BigDecimal("0")),
            snapshot.quotaWindows.map { it.usedPercentage },
        )
        assertEquals(
            listOf(
                Instant.ofEpochMilli(1_777_819_631_597),
                Instant.ofEpochMilli(1_778_262_784_969),
                Instant.ofEpochMilli(1_780_336_384_978),
            ),
            snapshot.quotaWindows.map { it.resetsAt },
)
        val mcpWindow = snapshot.quotaWindows.last()
        assertEquals(0, BigDecimal.ZERO.compareTo(mcpWindow.usedAmount))
        assertEquals(0, BigDecimal("4000").compareTo(mcpWindow.totalAmount))
        assertEquals(listOf("search-prime", "web-reader", "zread"), mcpWindow.details.map { it.modelCode })
        assertEquals(QuotaLoadState.Success, snapshot.state)
    }

    @Test
    fun `business unauthorized response returns authentication error`() = runTest {
        val client = httpClient(
            responses = listOf(
                {             respond("""{"code":401,"msg":"令牌已过期或验证不正确","success":false}""", HttpStatusCode.OK, jsonHeaders) },
            ),
        )

        val snapshot = ZaiCodingPlanProvider(client).fetch(providerConfig())

        val state = snapshot.state
        assertTrue(state is QuotaLoadState.Error && state.message == "认证失败，请检查 API Key")
    }

    private fun httpClient(
        requests: MutableList<HttpRequestData> = mutableListOf(),
        responses: List<MockRequestHandleScope.() -> HttpResponseData>,
    ): HttpClient {
        val pendingResponses = ArrayDeque(responses)
        val engine = MockEngine { request ->
            requests.add(request)
            pendingResponses.removeFirst()()
        }
        return HttpClient(engine) {
            install(ContentNegotiation) {
                json(Json { ignoreUnknownKeys = true })
            }
        }
    }

    private fun quotaResponse() =
        """{"code":200,"data":{"level":"pro","limits":[""" +
            """{"type":"TOKENS_LIMIT","unit":3,"percentage":16.4,"nextResetTime":1777819631597},""" +
            """{"type":"TOKENS_LIMIT","unit":6,"percentage":4,"nextResetTime":1778262784969},""" +
            """{"type":"TIME_LIMIT","unit":5,"number":1,"usage":4000,"currentValue":0,"remaining":4000,"percentage":0,"usageDetails":[{"modelCode":"search-prime","usage":0},{"modelCode":"web-reader","usage":0},{"modelCode":"zread","usage":0}],"nextResetTime":1780336384978}]}}"""

    private fun subscriptionResponse() =
        """{"code":200,"data":[{"productName":"GLM Coding Plan Pro","nextRenewTime":"2026-12-01 00:00:00"}]}"""

    private val jsonHeaders = headersOf(HttpHeaders.ContentType, ContentType.Application.Json.toString())

    private fun providerConfig() = ProviderConfig(
        id = "zai-coding-plan",
        name = "z.ai Coding Plan",
        type = "zai-coding-plan",
        baseUrl = "https://open.bigmodel.cn/api/coding/paas/v4",
        endpoint = "/api/monitor/usage/quota/limit",
        apiKey = "local-only-key",
    )
}
