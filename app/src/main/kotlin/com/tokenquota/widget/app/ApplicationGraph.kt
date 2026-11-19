package com.tokenquota.widget.app

import com.tokenquota.widget.data.ConfigStore
import com.tokenquota.widget.data.JsonConfigStore
import com.tokenquota.widget.data.QuotaRepository
import com.tokenquota.widget.data.providers.CpaTokenUsageProvider
import com.tokenquota.widget.data.providers.CustomJsonProvider
import com.tokenquota.widget.data.providers.OneTokenProvider
import com.tokenquota.widget.data.providers.ZaiCodingPlanProvider
import com.tokenquota.widget.domain.ProviderConfig
import com.tokenquota.widget.domain.QuotaLoadState
import com.tokenquota.widget.domain.QuotaSnapshot
import com.tokenquota.widget.domain.WidgetConfig
import com.tokenquota.widget.ui.QuotaDisplayItem
import com.tokenquota.widget.ui.WidgetUiState
import io.ktor.client.HttpClient
import io.ktor.client.engine.cio.CIO
import io.ktor.client.plugins.contentnegotiation.ContentNegotiation
import io.ktor.serialization.kotlinx.json.json
import java.net.URI
import java.nio.file.Path
import java.time.Instant
import java.util.concurrent.atomic.AtomicBoolean
import java.util.concurrent.atomic.AtomicReference
import kotlin.time.Duration.Companion.minutes
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.delay
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.update
import kotlinx.serialization.json.Json

class WidgetViewModel(
    private val configStore: ConfigStore,
    private val repository: QuotaRepository,
    private val scope: CoroutineScope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate),
    openConfigFolder: () -> Unit = {},
    private val onOpenConfigFolder: () -> Unit = openConfigFolder,
    private val onDispose: () -> Unit = {},
) {
    private val mutableUiState = MutableStateFlow(WidgetUiState(isRefreshing = true))
    val uiState: StateFlow<WidgetUiState> = mutableUiState
    private var config = WidgetConfig()
    private val configLoaded = CompletableDeferred<Unit>()
    private val currentRefreshJob = AtomicReference<Job?>(null)
    private var autoRefreshJob: Job? = null
    private val disposed = AtomicBoolean(false)

    init {
        scope.launch {
            config = configStore.load().getOrDefault(WidgetConfig()).normalized()
            mutableUiState.update { state ->
                state.copy(items = loadingItems(config))
            }
            configLoaded.complete(Unit)
            refresh()
        }
    }

    fun addProvider(provider: ProviderConfig): Boolean {
        if (disposed.get() || !provider.isCompleteProvider()) return false
        val providerWithId = if (provider.id.isBlank()) {
            provider.copy(id = generatedProviderId(provider, config.providers.map { it.id }.toSet()))
        } else {
            provider
        }
        if (config.providers.any { it.id == providerWithId.id }) return false
        val nextConfig = config.copy(providers = config.providers + providerWithId).normalized()
        return saveConfigAndRefresh(nextConfig)
    }

    fun updateProvider(provider: ProviderConfig): Boolean {
        if (disposed.get() || !provider.isCompleteProvider() || provider.id.isBlank()) return false
        val providerIndex = config.providers.indexOfFirst { it.id == provider.id }
        if (providerIndex < 0) return false
        val nextProviders = config.providers.mapIndexed { index, existing ->
            if (index == providerIndex) provider else existing
        }
        val nextConfig = config.copy(providers = nextProviders).normalized()
        return saveConfigAndRefresh(nextConfig)
    }

    fun deleteProvider(providerId: String): Boolean {
        if (disposed.get() || providerId.isBlank()) return false
        if (config.providers.none { it.id == providerId }) return false
        val nextConfig = config.copy(providers = config.providers.filterNot { it.id == providerId }).normalized()
        return saveConfigAndRefresh(nextConfig)
    }

    fun moveProvider(providerId: String, targetIndex: Int): Boolean {
        if (disposed.get() || providerId.isBlank()) return false
        val fromIndex = config.providers.indexOfFirst { it.id == providerId }
        if (fromIndex < 0) return false
        val boundedTarget = targetIndex.coerceIn(0, config.providers.lastIndex)
        if (fromIndex == boundedTarget) return true
        val reordered = config.providers.toMutableList().apply {
            add(boundedTarget, removeAt(fromIndex))
        }
        val nextConfig = config.copy(providers = reordered)
        if (configStore.save(nextConfig).isFailure) return false

        config = nextConfig
        mutableUiState.update { state ->
            val itemsById = state.items.associateBy { item -> item.provider.id }
            state.copy(
                items = reordered.map { provider ->
                    itemsById[provider.id] ?: QuotaDisplayItem(
                        provider = provider,
                        snapshot = QuotaSnapshot(providerId = provider.id, state = QuotaLoadState.Loading),
                    )
                },
            )
        }
        return true
    }

    private fun saveConfigAndRefresh(nextConfig: WidgetConfig): Boolean {
        if (configStore.save(nextConfig).isFailure) return false

        config = nextConfig
        mutableUiState.update { state ->
            state.copy(items = loadingItems(nextConfig), lastUpdatedAt = null)
        }
        currentRefreshJob.getAndSet(null)?.cancel()
        refresh()
        return true
    }

    fun refresh() {
        if (disposed.get()) return
        val refreshJob = scope.launch(start = kotlinx.coroutines.CoroutineStart.LAZY) {
            try {
                mutableUiState.update { state -> state.copy(isRefreshing = true) }
                val snapshots = repository.refreshAll(config)
                mutableUiState.value = successState(config, snapshots)
            } catch (exception: CancellationException) {
                mutableUiState.update { state -> state.copy(isRefreshing = false) }
                throw exception
            } finally {
                mutableUiState.update { state -> state.copy(isRefreshing = false) }
            }
        }
        if (currentRefreshJob.compareAndSet(null, refreshJob)) {
            refreshJob.invokeOnCompletion {
                currentRefreshJob.compareAndSet(refreshJob, null)
            }
            refreshJob.start()
        } else {
            refreshJob.cancel()
        }
    }

    fun startAutoRefresh(scope: CoroutineScope) {
        if (disposed.get()) return
        autoRefreshJob?.cancel()
        autoRefreshJob = scope.launch {
            configLoaded.await()
            while (isActive) {
                delay(config.refreshIntervalMinutes.minutes)
                refresh()
            }
        }
    }

    fun dispose() {
        if (!disposed.compareAndSet(false, true)) return
        autoRefreshJob?.cancel()
        currentRefreshJob.get()?.cancel()
        scope.cancel()
        onDispose()
    }

    fun openConfigFolder() {
        if (disposed.get()) return
        onOpenConfigFolder()
    }

    private fun loadingItems(config: WidgetConfig): List<QuotaDisplayItem> =
        config.providers.map { provider ->
            QuotaDisplayItem(
                provider = provider,
                snapshot = QuotaSnapshot(providerId = provider.id, state = QuotaLoadState.Loading),
            )
        }

    private fun successState(config: WidgetConfig, snapshots: List<QuotaSnapshot>): WidgetUiState {
        val snapshotsById = snapshots.associateBy(QuotaSnapshot::providerId)
        return WidgetUiState(
            items = config.providers.map { provider ->
                QuotaDisplayItem(
                    provider = provider,
                    snapshot = snapshotsById[provider.id] ?: QuotaSnapshot(provider.id),
                )
            },
            isRefreshing = false,
            lastUpdatedAt = Instant.now(),
        )
    }

    private fun ProviderConfig.isCompleteProvider(): Boolean =
        name.isNotBlank() &&
            apiKey.isNotBlank() &&
            when (type) {
                "custom-json" -> baseUrl.isNotBlank() &&
                    endpoint.isNotBlank() &&
                    mapping.remainingPath?.isNotBlank() == true
                "zai-coding-plan" -> baseUrl.isNotBlank() && endpoint.isNotBlank()
                "onetoken" -> baseUrl.isNotBlank() && endpoint.isNotBlank()
                "cpa-token-usage" -> baseUrl.isNotBlank() && endpoint.isNotBlank()
                else -> false
            }

    private fun generatedProviderId(provider: ProviderConfig, existingIds: Set<String>): String {
        val baseId = "${provider.baseUrl.toIdHost()}-${provider.apiKey.toIdSuffix()}"
        var candidateId = baseId
        var sequence = 2
        while (candidateId in existingIds) {
            candidateId = "$baseId-$sequence"
            sequence++
        }
        return candidateId
    }

    private fun String.toIdHost(): String {
        val normalizedUrl = if (contains("://")) this else "https://$this"
        val host = runCatching { URI(normalizedUrl).host }.getOrNull()
            ?.removePrefix("www.")
            ?.lowercase()
        return host
            ?.replace(Regex("[^a-z0-9-]"), "-")
            ?.trim('-')
            ?.take(48)
            ?.ifBlank { "provider" }
            ?: "provider"
    }

    private fun String.toIdSuffix(): String =
        lowercase()
            .filter { it in 'a'..'z' || it in '0'..'9' }
            .takeLast(4)
            .ifBlank { "key" }
}

fun configPath(): Path {
    System.getProperty("tokenquota.config")?.let(Path::of)?.let { return it }
    val appData = System.getenv("APPDATA") ?: System.getProperty("user.home")
    return Path.of(appData, "TokenQuotaWidget", "config.json")
}

fun createWidgetViewModel(): WidgetViewModel {
    val client = HttpClient(CIO) {
        install(ContentNegotiation) {
            json(Json { ignoreUnknownKeys = true })
        }
    }
    return WidgetViewModel(
        openConfigFolder = { openConfigFolder(configPath()) },
        configStore = JsonConfigStore(configPath()),
        repository = QuotaRepository(
            mapOf(
                "custom-json" to CustomJsonProvider(client),
                "cpa-token-usage" to CpaTokenUsageProvider(client),
                "onetoken" to OneTokenProvider(client),
                "zai-coding-plan" to ZaiCodingPlanProvider(client),
            )
        ),
        onDispose = client::close,
    )
}
