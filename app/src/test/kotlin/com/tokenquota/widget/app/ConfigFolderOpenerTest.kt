package com.tokenquota.widget.app

import java.nio.file.Files
import java.nio.file.Path
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

class ConfigFolderOpenerTest {
    @get:Rule
    val temporaryFolder = TemporaryFolder()

    @Test
    fun `open config folder opens parent instead of config file`() {
        val configDirectory = temporaryFolder.newFolder("TokenQuotaWidget").toPath()
        val configPath = configDirectory.resolve("config.json")
        var openedPath: Path? = null

        val result = openConfigFolder(configPath) { path -> openedPath = path }

        assertTrue(result)
        assertEquals(configDirectory.toAbsolutePath(), openedPath?.toAbsolutePath())
    }

    @Test
    fun `open config folder creates missing parent directory`() {
        val configPath = temporaryFolder.root.toPath().resolve("TokenQuotaWidget").resolve("config.json")
        var openedPath: Path? = null

        val result = openConfigFolder(configPath) { path -> openedPath = path }

        assertTrue(result)
        assertTrue(Files.isDirectory(openedPath))
    }
}