package com.tokenquota.widget.app

import java.awt.Desktop
import java.nio.file.Files
import java.nio.file.Path

fun openConfigFolder(
    path: Path,
    openFolder: (Path) -> Unit = ::openFolderInFileExplorer,
): Boolean {
    val folder = path.parent ?: return false
    return try {
        Files.createDirectories(folder)
        openFolder(folder)
        true
    } catch (_: Exception) {
        false
    }
}

private fun openFolderInFileExplorer(folder: Path) {
    val desktop = if (Desktop.isDesktopSupported()) Desktop.getDesktop() else null
    if (desktop != null) {
        desktop.open(folder.toFile())
    } else {
        ProcessBuilder("explorer.exe", folder.toString()).start()
    }
}