package com.tokenquota.widget.data

import com.tokenquota.widget.domain.WidgetConfig
import java.nio.file.Files
import java.nio.file.Path
import java.nio.charset.StandardCharsets.UTF_8
import kotlinx.serialization.json.Json

interface ConfigStore {
    fun load(): Result<WidgetConfig>

    fun save(config: WidgetConfig): Result<Unit>
}

class JsonConfigStore(
    private val path: Path,
) : ConfigStore {
    private val json = Json {
        encodeDefaults = true
        ignoreUnknownKeys = true
        prettyPrint = true
    }

    override fun load(): Result<WidgetConfig> = runCatching {
        if (!Files.exists(path)) {
            return@runCatching WidgetConfig()
        }
        json.decodeFromString(WidgetConfig.serializer(), Files.readString(path, UTF_8))
    }

    override fun save(config: WidgetConfig): Result<Unit> = runCatching {
        path.parent?.let(Files::createDirectories)
        Files.writeString(path, json.encodeToString(WidgetConfig.serializer(), config), UTF_8)
    }
}