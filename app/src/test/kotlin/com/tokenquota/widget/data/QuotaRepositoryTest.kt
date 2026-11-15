package com.tokenquota.widget.data

import com.tokenquota.widget.domain.ProviderConfig
import com.tokenquota.widget.domain.QuotaLoadState
import com.tokenquota.widget.domain.QuotaSnapshot
import com.tokenquota.widget.domain.WidgetConfig
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.delay
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.fail
import org.junit.Assert.assertTrue
import org.junit.Test

class QuotaRepositoryTest {

    @Test
    fun `refreshAll propagates cancellation`() = runTest {
        val provider = object : QuotaProvider {
            override suspend fun fetch(config: ProviderConfig): QuotaSnapshot {
                throw CancellationException("取消刷新")
            }
        }
        val repository = QuotaRepository(mapOf("custom-json" to provider))

        try {
            repository.refreshAll(WidgetConfig(providers = listOf(providerConfig("cancel"))))
            fail("刷新取消信号应向上传播")
        } catch (_: CancellationException) {
        }
    }

    @Test
    fun `refreshAll keeps config order when success and failure are mixed`() = runTest {
        val provider = FakeQuotaProvider(
            delaysById = mapOf("slow" to 100, "fast" to 0),
            failedIds = setOf("broken"),
        )
        val repository = QuotaRepository(mapOf("custom-json" to provider))
        val config = WidgetConfig(
            providers = listOf(

                providerConfig("slow"),
                providerConfig("fast"),
                providerConfig("broken"),
            ),
        )

        val snapshots = repository.refreshAll(config)

        assertEquals(listOf("slow", "fast", "broken"), snapshots.map { it.providerId })
        assertEquals(QuotaLoadState.Success, snapshots[0].state)
        assertEquals(QuotaLoadState.Success, snapshots[1].state)
        assertTrue(snapshots[2].state is QuotaLoadState.Error)
    }

    @Test
    fun `disabled provider is not requested`() = runTest {
        val provider = FakeQuotaProvider()
        val repository = QuotaRepository(mapOf("custom-json" to provider))
        val config = WidgetConfig(
            providers = listOf(
                providerConfig("enabled"),
                providerConfig("disabled").copy(enabled = false),
            ),
        )

        val snapshots = repository.refreshAll(config)

        assertEquals(listOf("enabled"), snapshots.map { it.providerId })
        assertEquals(listOf("enabled"), provider.requestedIds)
    }

    @Test
    fun `unknown type returns error snapshot`() = runTest {
        val repository = QuotaRepository(providers = emptyMap())

        val snapshots = repository.refreshAll(
            WidgetConfig(providers = listOf(providerConfig("unknown-provider").copy(type = "unknown"))),
        )

        assertEquals("unknown-provider", snapshots.single().providerId)
        val state = snapshots.single().state
        assertTrue(state is QuotaLoadState.Error && state.message.contains("unknown"))
    }

    private fun providerConfig(id: String) = ProviderConfig(
        id = id,
        name = id,
        type = "custom-json",
    )

    private class FakeQuotaProvider(
        private val delaysById: Map<String, Long> = emptyMap(),
        private val failedIds: Set<String> = emptySet(),
    ) : QuotaProvider {
        val requestedIds = mutableListOf<String>()

        override suspend fun fetch(config: ProviderConfig): QuotaSnapshot {
            requestedIds.add(config.id)
            delaysById[config.id]?.let { duration -> delay(duration) }
            if (config.id in failedIds) {
                throw IllegalStateException("模拟供应商失败")
            }
            return QuotaSnapshot(
                providerId = config.id,
                state = QuotaLoadState.Success,
            )
        }
    }
}
