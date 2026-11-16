package com.tokenquota.widget.ui

import com.tokenquota.widget.domain.CustomJsonMapping
import com.tokenquota.widget.domain.ProviderConfig
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class AddProviderFormStateTest {
    @Test
    fun `complete form maps to custom json provider`() {
        val state = AddProviderFormState(
            name = "新供应商",
            baseUrl = "https://api.example.com",
            endpoint = "/v1/quota",
            apiKey = "local-only-key",
            remainingPath = "data.remaining",
        )

        assertTrue(state.isComplete)
        val provider = state.toProvider()
        assertEquals("", provider.id)
        assertEquals("新供应商", provider.name)
        assertEquals("custom-json", provider.type)
        assertEquals("https://api.example.com", provider.baseUrl)
        assertEquals("/v1/quota", provider.endpoint)
        assertEquals("local-only-key", provider.apiKey)
        assertEquals("data.remaining", provider.mapping.remainingPath)
    }

    @Test
    fun `incomplete form cannot map to provider`() {
        val state = AddProviderFormState(
            name = "新供应商",
            baseUrl = "https://api.example.com",
            endpoint = "/v1/quota",
            apiKey = "",
            remainingPath = "data.remaining",
        )

        assertFalse(state.isComplete)
    }
    @Test
    fun `existing provider prefills editable form`() {
        val provider = ProviderConfig(
            id = "provider-main",
            name = "供应商",
            type = "custom-json",
            baseUrl = "https://api.example.com",
            endpoint = "/v1/quota",
            apiKey = "local-only-key",
            mapping = CustomJsonMapping(remainingPath = "data.remaining"),
        )

        val state = AddProviderFormState.fromProvider(provider)

        assertEquals("provider-main", state.id)
        assertEquals("供应商", state.name)
        assertEquals("https://api.example.com", state.baseUrl)
        assertEquals("/v1/quota", state.endpoint)
        assertEquals("local-only-key", state.apiKey)
        assertEquals("data.remaining", state.remainingPath)
        assertTrue(state.isComplete)
        assertEquals("provider-main", state.toProvider().id)
    }

    @Test
    fun `deep seek template applies official defaults and balance mapping`() {
        val state = AddProviderFormState(name = "DeepSeek", apiKey = "local-only-key")
            .withTemplate(ProviderTemplate.DEEP_SEEK)

        assertTrue(state.isComplete)
        val provider = state.toProvider()
        assertEquals("https://api.deepseek.com", provider.baseUrl)
        assertEquals("/user/balance", provider.endpoint)
        assertEquals("balance_infos.0.total_balance", provider.mapping.remainingPath)
        assertEquals("balance_infos.0.currency", provider.mapping.currencyPath)
    }

    @Test
    fun `deep seek template only requires name and api key`() {
        val state = AddProviderFormState(name = "DeepSeek", apiKey = "local-only-key")
            .withTemplate(ProviderTemplate.DEEP_SEEK)
            .copy(baseUrl = "", endpoint = "", remainingPath = "")

        assertTrue(state.isComplete)
    }

    @Test
    fun `existing deep seek provider selects deep seek template`() {
        val provider = ProviderConfig(
            id = "deepseek-main",
            name = "DeepSeek",
            type = "custom-json",
            baseUrl = "https://api.deepseek.com",
            endpoint = "/user/balance",
            apiKey = "local-only-key",
            mapping = CustomJsonMapping(remainingPath = "balance_infos.0.total_balance"),
        )

        val state = AddProviderFormState.fromProvider(provider)

        assertEquals(ProviderTemplate.DEEP_SEEK, state.template)
    }

    @Test
    fun `one token template only requires name and api key`() {
        val state = AddProviderFormState(name = "中转站", apiKey = "local-only-key")
            .withTemplate(ProviderTemplate.ONE_TOKEN)
            .copy(baseUrl = "", endpoint = "", remainingPath = "")

        assertTrue(state.isComplete)
        val provider = state.toProvider()
        assertEquals("onetoken", provider.type)
        assertEquals("https://proxy.onetoken.uk", provider.baseUrl)
        assertEquals("/v1/usage", provider.endpoint)
    }

    @Test
    fun `provider templates use stable display labels`() {
        assertEquals("DeepSeek", ProviderTemplate.DEEP_SEEK.label)
        assertEquals("onetoken", ProviderTemplate.ONE_TOKEN.label)
        assertEquals("自定义", ProviderTemplate.CUSTOM.label)
    }

    @Test
    fun `zai coding plan template only requires name and api key`() {
        val state = AddProviderFormState(name = "z.ai Coding Plan", apiKey = "local-only-key")
            .withTemplate(ProviderTemplate.ZAI_CODING_PLAN)
            .copy(baseUrl = "", endpoint = "", remainingPath = "")

        assertTrue(state.isComplete)
        val provider = state.toProvider()
        assertEquals("zai-coding-plan", provider.type)
        assertEquals("https://open.bigmodel.cn/api/coding/paas/v4", provider.baseUrl)
        assertEquals("/api/monitor/usage/quota/limit", provider.endpoint)
    }

    @Test
    fun `cpa template defaults to local deepseek usage endpoint`() {
        val state = AddProviderFormState(name = "CPA DeepSeek", apiKey = "local-only-key")
            .withTemplate(ProviderTemplate.CPA_TOKEN_USAGE)

        assertTrue(state.isComplete)
        val provider = state.toProvider()
        assertEquals("cpa-token-usage", provider.type)
        assertEquals("http://127.0.0.1:8317", provider.baseUrl)
        assertEquals(
            "/v0/management/plugins/cap-token-usage-tracker/stats?source=https%3A%2F%2Fapi.deepseek.com",
            provider.endpoint,
        )
    }

    @Test
    fun `existing cpa provider selects cpa template`() {
        val provider = ProviderConfig(
            id = "cpa-deepseek",
            name = "CPA DeepSeek",
            type = "cpa-token-usage",
            baseUrl = "http://127.0.0.1:8317",
            endpoint = "/v0/management/plugins/cap-token-usage-tracker/stats?source=https%3A%2F%2Fapi.deepseek.com",
            apiKey = "local-only-key",
        )

        assertEquals(ProviderTemplate.CPA_TOKEN_USAGE, AddProviderFormState.fromProvider(provider).template)
    }
}
