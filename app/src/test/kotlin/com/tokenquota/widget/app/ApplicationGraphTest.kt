package com.tokenquota.widget.app

import com.tokenquota.widget.data.ConfigStore
import com.tokenquota.widget.data.QuotaProvider
import com.tokenquota.widget.data.QuotaRepository
import com.tokenquota.widget.domain.CustomJsonMapping
import com.tokenquota.widget.domain.ProviderConfig
import com.tokenquota.widget.domain.QuotaLoadState
import com.tokenquota.widget.domain.QuotaSnapshot
import com.tokenquota.widget.domain.WidgetConfig
import java.nio.file.Path
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.UnconfinedTestDispatcher
import kotlinx.coroutines.test.advanceTimeBy
import kotlinx.coroutines.test.advanceUntilIdle
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

@OptIn(ExperimentalCoroutinesApi::class)
class ApplicationGraphTest {
    @get:Rule
    val temporaryFolder = TemporaryFolder()

    @Test
    fun `open config folder delegates to injected opener before dispose`() = runTest {
        var openCount = 0
        val viewModel = WidgetViewModel(
            configStore = FakeConfigStore(initialConfig()),
            repository = QuotaRepository(mapOf("custom-json" to FakeQuotaProvider())),
            scope = CoroutineScope(UnconfinedTestDispatcher(testScheduler)),
            openConfigFolder = { openCount++ },
        )

        viewModel.openConfigFolder()
        assertEquals(1, openCount)

        viewModel.dispose()
        viewModel.openConfigFolder()
        assertEquals(1, openCount)
    }

    @Test
    fun `add provider generates readable id from base url and api key suffix`() = runTest {
        val provider = FakeQuotaProvider()
        val configStore = FakeConfigStore(initialConfig())
        val viewModel = WidgetViewModel(
            configStore = configStore,
            repository = QuotaRepository(mapOf("custom-json" to provider)),
            scope = CoroutineScope(UnconfinedTestDispatcher(testScheduler)),
        )
        advanceUntilIdle()

        val result = viewModel.addProvider(customProvider(id = "").copy(baseUrl = "https://api.new.example.com", apiKey = "sk-local-97531"))

        assertTrue(result)
        assertEquals("api-new-example-com-7531", configStore.savedConfigs.single().providers.last().id)
        viewModel.dispose()
    }

    @Test
    fun `generated provider id appends sequence when candidate already exists`() = runTest {
        val provider = FakeQuotaProvider()
        val existingConfig = initialConfig().copy(
            providers = listOf(
                customProvider(id = "api-new-example-com-7531")
                    .copy(baseUrl = "https://api.new.example.com", apiKey = "sk-local-97531"),
            ),
        )
        val configStore = FakeConfigStore(existingConfig)
        val viewModel = WidgetViewModel(
            configStore = configStore,
            repository = QuotaRepository(mapOf("custom-json" to provider)),
            scope = CoroutineScope(UnconfinedTestDispatcher(testScheduler)),
        )
        advanceUntilIdle()

        val result = viewModel.addProvider(customProvider(id = "").copy(baseUrl = "https://api.new.example.com", apiKey = "sk-local-97531"))

        assertTrue(result)
        assertEquals("api-new-example-com-7531-2", configStore.savedConfigs.single().providers.last().id)
        viewModel.dispose()
    }

    @Test
    fun `default view model initializes desktop main dispatcher`() {
        val provider = FakeQuotaProvider()
        val viewModel = WidgetViewModel(
            configStore = FakeConfigStore(WidgetConfig()),
            repository = QuotaRepository(mapOf("custom-json" to provider)),
        )

        assertTrue(viewModel.uiState.value.isRefreshing)

        viewModel.dispose()
    }

    @Test
    fun `initial load triggers one refresh`() = runTest {
        val provider = FakeQuotaProvider()
        val viewModel = widgetViewModel(WidgetConfig(refreshIntervalMinutes = 1), provider)

        advanceUntilIdle()

        assertEquals(1, provider.requestedIds.size)
        val item = viewModel.uiState.value.items.single()
        assertEquals("provider-main", item.snapshot.providerId)
        assertEquals("供应商", item.providerName)
        assertEquals(QuotaLoadState.Success, item.snapshot.state)
        viewModel.dispose()
    }

    @Test
    fun `refresh interval minutes takes effect`() = runTest {
        val provider = FakeQuotaProvider()
        val viewModel = widgetViewModel(WidgetConfig(refreshIntervalMinutes = 2), provider)
        advanceUntilIdle()

        viewModel.startAutoRefresh(CoroutineScope(UnconfinedTestDispatcher(testScheduler)))
        try {
            advanceTimeBy(120_000)
            runCurrent()
            assertEquals(2, provider.requestedIds.size)
            advanceTimeBy(120_000)
            runCurrent()
            assertEquals(3, provider.requestedIds.size)
        } finally {
            viewModel.dispose()
        }
    }

    @Test
    fun `dispose cancels auto refresh`() = runTest {
        val provider = FakeQuotaProvider()
        val viewModel = widgetViewModel(WidgetConfig(refreshIntervalMinutes = 1), provider)
        advanceUntilIdle()
        viewModel.startAutoRefresh(CoroutineScope(UnconfinedTestDispatcher(testScheduler)))
        advanceTimeBy(60_000)
        runCurrent()
        assertEquals(2, provider.requestedIds.size)

        viewModel.dispose()
        advanceTimeBy(180_000)

        assertEquals(2, provider.requestedIds.size)
    }

    @Test
    fun `refresh ignores repeated request while one is running`() = runTest {
        val gate = CompletableDeferred<Unit>()
        val provider = FakeQuotaProvider(gate = gate)
        val viewModel = widgetViewModel(WidgetConfig(refreshIntervalMinutes = 1), provider)

        viewModel.refresh()
        viewModel.refresh()
        advanceUntilIdle()
        assertEquals(1, provider.requestedIds.size)

        gate.complete(Unit)
        advanceUntilIdle()

        assertEquals(1, provider.requestedIds.size)
        viewModel.dispose()
    }

    @Test
    fun `add provider saves merged config and refreshes immediately`() = runTest {
        val provider = FakeQuotaProvider()
        val configStore = FakeConfigStore(initialConfig())
        val viewModel = WidgetViewModel(
            configStore = configStore,
            repository = QuotaRepository(mapOf("custom-json" to provider)),
            scope = CoroutineScope(UnconfinedTestDispatcher(testScheduler)),
        )
        advanceUntilIdle()
        assertEquals(listOf("provider-main"), provider.requestedIds)
        provider.requestedIds.clear()

        val result = viewModel.addProvider(customProvider(id = "new-provider", name = "新供应商"))

        assertTrue(result)
        assertEquals(listOf("provider-main", "new-provider"), configStore.savedConfigs.single().providers.map { it.id })
        advanceUntilIdle()
        assertEquals(listOf("provider-main", "new-provider"), provider.requestedIds)
        assertEquals(listOf("供应商", "新供应商"), viewModel.uiState.value.items.map { it.providerName })
        viewModel.dispose()
    }

    @Test
    fun `add provider rejects incomplete custom json fields`() = runTest {
        val provider = FakeQuotaProvider()
        val configStore = FakeConfigStore(initialConfig())
        val viewModel = WidgetViewModel(
            configStore = configStore,
            repository = QuotaRepository(mapOf("custom-json" to provider)),
            scope = CoroutineScope(UnconfinedTestDispatcher(testScheduler)),
        )
        advanceUntilIdle()

        val result = viewModel.addProvider(customProvider(id = "incomplete", apiKey = ""))

        assertFalse(result)
        assertTrue(configStore.savedConfigs.isEmpty())
        assertEquals(listOf("provider-main"), provider.requestedIds)
        viewModel.dispose()
    }

    @Test
    fun `update provider saves changed config and refreshes immediately`() = runTest {
        val provider = FakeQuotaProvider()
        val configStore = FakeConfigStore(initialConfig())
        val viewModel = WidgetViewModel(
            configStore = configStore,
            repository = QuotaRepository(mapOf("custom-json" to provider)),
            scope = CoroutineScope(UnconfinedTestDispatcher(testScheduler)),
        )
        advanceUntilIdle()
        provider.requestedIds.clear()

        val result = viewModel.updateProvider(
            customProvider(id = "provider-main", name = "修改供应商").copy(apiKey = "local-only-key-2"),
        )

        assertTrue(result)
        val savedProvider = configStore.savedConfigs.single().providers.single()
        assertEquals("provider-main", savedProvider.id)
        assertEquals("修改供应商", savedProvider.name)
        assertEquals("local-only-key-2", savedProvider.apiKey)
        advanceUntilIdle()
        assertEquals(listOf("provider-main"), provider.requestedIds)
        assertEquals("修改供应商", viewModel.uiState.value.items.single().providerName)
        viewModel.dispose()
    }

    @Test
    fun `delete provider saves filtered config and clears item`() = runTest {
        val provider = FakeQuotaProvider()
        val configStore = FakeConfigStore(initialConfig())
        val viewModel = WidgetViewModel(
            configStore = configStore,
            repository = QuotaRepository(mapOf("custom-json" to provider)),
            scope = CoroutineScope(UnconfinedTestDispatcher(testScheduler)),
        )
        advanceUntilIdle()
        provider.requestedIds.clear()

        val result = viewModel.deleteProvider("provider-main")

        assertTrue(result)
        assertTrue(configStore.savedConfigs.single().providers.isEmpty())
        assertTrue(viewModel.uiState.value.items.isEmpty())
        advanceUntilIdle()
        assertTrue(provider.requestedIds.isEmpty())
        viewModel.dispose()
    }

    @Test
    fun `delete provider rejects unknown id without saving`() = runTest {
        val provider = FakeQuotaProvider()
        val configStore = FakeConfigStore(initialConfig())
        val viewModel = WidgetViewModel(
            configStore = configStore,
            repository = QuotaRepository(mapOf("custom-json" to provider)),
            scope = CoroutineScope(UnconfinedTestDispatcher(testScheduler)),
        )
        advanceUntilIdle()

        val result = viewModel.deleteProvider("unknown-provider")

        assertFalse(result)
        assertTrue(configStore.savedConfigs.isEmpty())
        viewModel.dispose()
    }

    @Test
    fun `add provider accepts complete onetoken config`() = runTest {
        val configStore = FakeConfigStore(WidgetConfig())
        val viewModel = WidgetViewModel(
            configStore = configStore,
            repository = QuotaRepository(emptyMap()),
            scope = CoroutineScope(UnconfinedTestDispatcher(testScheduler)),
        )
        advanceUntilIdle()

        val result = viewModel.addProvider(
            ProviderConfig(
                id = "",
                name = "中转站",
                type = "onetoken",
                baseUrl = "https://proxy.onetoken.uk",
                endpoint = "/v1/usage",
                apiKey = "local-only-key",
            )
        )

        assertTrue(result)
        val saved = configStore.savedConfigs.single().providers.single()
        assertEquals("onetoken", saved.type)
        viewModel.dispose()
    }

    @Test
    fun `add provider accepts complete cpa local usage config`() = runTest {
        val configStore = FakeConfigStore(WidgetConfig())
        val viewModel = WidgetViewModel(
            configStore = configStore,
            repository = QuotaRepository(emptyMap()),
            scope = CoroutineScope(UnconfinedTestDispatcher(testScheduler)),
        )
        advanceUntilIdle()

        val result = viewModel.addProvider(
            ProviderConfig(
                id = "",
                name = "CPA 本地用量",
                type = "cpa-token-usage",
                baseUrl = "http://127.0.0.1:8317",
                endpoint = "/v0/management/plugins/cap-token-usage-tracker/stats",
                apiKey = "local-only-management-key",
            )
        )

        assertTrue(result)
        val saved = configStore.savedConfigs.single().providers.single()
        assertEquals("cpa-token-usage", saved.type)
        viewModel.dispose()
    }
    @Test
    fun `system property overrides config path`() {
        val overridePath = temporaryFolder.root.toPath().resolve("custom-config.json").toAbsolutePath().toString()
        System.setProperty("tokenquota.config", overridePath)

        try {
            assertEquals(Path.of(overridePath), configPath())
        } finally {
            System.clearProperty("tokenquota.config")
        }
    }

    private fun TestScope.widgetViewModel(
        config: WidgetConfig,
        provider: FakeQuotaProvider,
    ): WidgetViewModel {
        val configWithProvider = config.copy(
            providers = listOf(
                ProviderConfig(
                    id = "provider-main",
                    name = "供应商",
                    type = "custom-json",
                ),
            ),
        )
        val repository = QuotaRepository(mapOf("custom-json" to provider))
        return WidgetViewModel(
            configStore = FakeConfigStore(configWithProvider),
            repository = repository,
            scope = CoroutineScope(UnconfinedTestDispatcher(testScheduler)),
        )
    }

    @Test
    fun `move provider saves new order without refetching quotas`() = runTest {
        val provider = FakeQuotaProvider()
        val configStore = FakeConfigStore(
            WidgetConfig(
                refreshIntervalMinutes = 1,
                providers = listOf(
                    customProvider(id = "provider-a", name = "A"),
                    customProvider(id = "provider-b", name = "B"),
                    customProvider(id = "provider-c", name = "C"),
                ),
            ),
        )
        val viewModel = WidgetViewModel(
            configStore = configStore,
            repository = QuotaRepository(mapOf("custom-json" to provider)),
            scope = CoroutineScope(UnconfinedTestDispatcher(testScheduler)),
        )
        advanceUntilIdle()
        val requestCountBeforeMove = provider.requestedIds.size

        val moved = viewModel.moveProvider(providerId = "provider-c", targetIndex = 0)

        assertTrue(moved)
        assertEquals(
            listOf("provider-c", "provider-a", "provider-b"),
            configStore.savedConfigs.last().providers.map { it.id },
        )
        assertEquals(
            listOf("provider-c", "provider-a", "provider-b"),
            viewModel.uiState.value.items.map { it.provider.id },
        )
        assertEquals(requestCountBeforeMove, provider.requestedIds.size)
        assertEquals(QuotaLoadState.Success, viewModel.uiState.value.items.first().snapshot.state)
        viewModel.dispose()
    }

    @Test
    fun `move provider ignores unknown provider and clamps target index`() = runTest {
        val provider = FakeQuotaProvider()
        val configStore = FakeConfigStore(
            WidgetConfig(
                refreshIntervalMinutes = 1,
                providers = listOf(
                    customProvider(id = "provider-a", name = "A"),
                    customProvider(id = "provider-b", name = "B"),
                ),
            ),
        )
        val viewModel = WidgetViewModel(
            configStore = configStore,
            repository = QuotaRepository(mapOf("custom-json" to provider)),
            scope = CoroutineScope(UnconfinedTestDispatcher(testScheduler)),
        )
        advanceUntilIdle()

        assertFalse(viewModel.moveProvider(providerId = "missing", targetIndex = 0))
        assertTrue(configStore.savedConfigs.isEmpty())

        assertTrue(viewModel.moveProvider(providerId = "provider-a", targetIndex = 99))
        assertEquals(
            listOf("provider-b", "provider-a"),
            configStore.savedConfigs.last().providers.map { it.id },
        )
        viewModel.dispose()
    }

    private class FakeConfigStore(
        var config: WidgetConfig,
    ) : ConfigStore {
        val savedConfigs = mutableListOf<WidgetConfig>()

        override fun load(): Result<WidgetConfig> = Result.success(config)

        override fun save(config: WidgetConfig): Result<Unit> {
            savedConfigs.add(config)
            this.config = config
            return Result.success(Unit)
        }
    }

    private fun initialConfig() = WidgetConfig(
        refreshIntervalMinutes = 1,
        providers = listOf(
            ProviderConfig(
                id = "provider-main",
                name = "供应商",
                type = "custom-json",
                baseUrl = "https://api.example.com",
                endpoint = "/v1/quota",
                apiKey = "local-only-key",
                mapping = CustomJsonMapping(remainingPath = "data.remaining"),
            ),
        ),
    )

    private fun customProvider(
        id: String,
        name: String = "自定义供应商",
        apiKey: String = "local-only-key",
    ) = ProviderConfig(
        id = id,
        name = name,
        type = "custom-json",
        baseUrl = "https://api.new.example.com",
        endpoint = "/v1/quota",
        apiKey = apiKey,
        mapping = CustomJsonMapping(remainingPath = "data.remaining"),
    )

    private class FakeQuotaProvider(
        private val gate: CompletableDeferred<Unit>? = null,
    ) : QuotaProvider {
        val requestedIds = mutableListOf<String>()

        override suspend fun fetch(config: ProviderConfig): QuotaSnapshot {
            requestedIds.add(config.id)
            gate?.await()
            return QuotaSnapshot(
                providerId = config.id,
                state = QuotaLoadState.Success,
            )
        }
    }
}
