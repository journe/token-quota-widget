package com.tokenquota.widget.app

import com.tokenquota.widget.data.ConfigStore
import com.tokenquota.widget.data.QuotaRepository
import com.tokenquota.widget.domain.ProviderConfig
import com.tokenquota.widget.domain.WidgetConfig
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.UnconfinedTestDispatcher
import kotlinx.coroutines.test.advanceUntilIdle
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class ZaiCodingPlanViewModelTest {
    @Test
    fun `add provider accepts complete zai coding plan config`() = runTest {
        val configStore = FakeConfigStore(WidgetConfig())
        val viewModel = WidgetViewModel(
            configStore = configStore,
            repository = QuotaRepository(emptyMap()),
            scope = kotlinx.coroutines.CoroutineScope(UnconfinedTestDispatcher(testScheduler)),
        )
        advanceUntilIdle()

        val result = viewModel.addProvider(
            ProviderConfig(
                id = "",
                name = "z.ai Coding Plan",
                type = "zai-coding-plan",
                baseUrl = "https://open.bigmodel.cn/api/coding/paas/v4",
                endpoint = "/api/monitor/usage/quota/limit",
                apiKey = "local-only-key",
            ),
        )

        assertTrue(result)
        assertEquals("zai-coding-plan", configStore.savedConfigs.single().providers.single().type)
        viewModel.dispose()
    }

    private class FakeConfigStore(
        var config: WidgetConfig,
    ) : ConfigStore {
        val savedConfigs = mutableListOf<WidgetConfig>()

        override fun load() = Result.success(config)

        override fun save(config: WidgetConfig): Result<Unit> {
            savedConfigs.add(config)
            this.config = config
            return Result.success(Unit)
        }
    }
}