package com.tokenquota.widget.data

import com.tokenquota.widget.domain.CustomJsonMapping
import com.tokenquota.widget.domain.ProviderConfig
import com.tokenquota.widget.domain.WidgetConfig
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import java.nio.file.Files

class ConfigStoreTest {
    @get:Rule
    val temporaryFolder = TemporaryFolder()

    @Test
    fun `load returns default config when file missing`() {
        val store = JsonConfigStore(temporaryFolder.root.toPath().resolve("config.json"))

        val result = store.load()

        assertEquals(Result.success(WidgetConfig()), result)
    }

    @Test
    fun `save and load round trips provider config`() {
        val path = temporaryFolder.root.toPath().resolve("config.json")
        val store = JsonConfigStore(path)
        val config = WidgetConfig(
            refreshIntervalMinutes = 10,
            providers = listOf(
                ProviderConfig(
                    id = "provider-main",
                    name = "供应商",
                    type = "custom-json",
                    baseUrl = "https://api.example.com",
                    endpoint = "/quota",
                    apiKey = "local-only-key",
                    mapping = CustomJsonMapping(
                        remainingPath = "data.remaining",
                        currencyPath = "data.currency",
                    ),
                ),
            ),
        )

        val saveResult = store.save(config)
        val loadResult = store.load()

        assertTrue(saveResult.isSuccess)
        assertEquals(config, loadResult.getOrNull())
    }

    @Test
    fun `invalid json returns failure`() {
        val path = temporaryFolder.root.toPath().resolve("config.json")
        Files.writeString(path, "{invalid", Charsets.UTF_8)
        val store = JsonConfigStore(path)

        val result = store.load()

        assertTrue(result.isFailure)
    }
}
