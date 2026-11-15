package com.tokenquota.widget.domain

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class ModelTest {
    @Test
    fun `normalized clamps refresh interval and drops disabled invalid duplicate ids`() {
        val blankId = ProviderConfig(
            id = "",
            name = "无效配置",
            type = "custom-json",
        )
        val firstOpenAi = ProviderConfig(
            id = "openai-main",
            name = "OpenAI",
            type = "custom-json",
        )
        val duplicateOpenAi = firstOpenAi.copy(name = "重复配置")
        val disabled = ProviderConfig(
            id = "disabled-provider",
            name = "已停用",
            type = "custom-json",
            enabled = false,
        )
        val deepSeek = ProviderConfig(
            id = "deepseek-main",
            name = "DeepSeek",
            type = "custom-json",
        )
        val config = WidgetConfig(
            refreshIntervalMinutes = 0,
            providers = listOf(blankId, firstOpenAi, duplicateOpenAi, disabled, deepSeek),
        )

        val normalized = config.normalized()

        assertEquals(1, normalized.refreshIntervalMinutes)
        assertEquals(listOf("deepseek-main"), normalized.providers.map { it.id })
        assertEquals(60, config.copy(refreshIntervalMinutes = 720).normalized().refreshIntervalMinutes)
        assertTrue(config.validate().any { it.contains("重复") && it.contains("openai-main") })
    }
}