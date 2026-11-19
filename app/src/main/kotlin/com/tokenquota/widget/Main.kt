package com.tokenquota.widget

import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.unit.DpSize
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Window
import androidx.compose.ui.window.application
import androidx.compose.ui.window.rememberWindowState
import com.tokenquota.widget.app.applyMinimumWidth
import com.tokenquota.widget.app.createWidgetViewModel
import com.tokenquota.widget.generated.resources.Res
import com.tokenquota.widget.generated.resources.app
import com.tokenquota.widget.ui.WidgetScreen
import org.jetbrains.compose.resources.painterResource

fun main() = application {
    val windowState = rememberWindowState(size = DpSize(600.dp, 800.dp))
    val scope = rememberCoroutineScope()
    val viewModel = remember { createWidgetViewModel() }
    val uiState by viewModel.uiState.collectAsState()

    DisposableEffect(Unit) {
        viewModel.startAutoRefresh(scope)
        onDispose { viewModel.dispose() }
    }

    Window(
        onCloseRequest = ::exitApplication,
        state = windowState,
        title = "Token 额度面板",
        icon = painterResource(Res.drawable.app),
        resizable = true,
    ) {
        DisposableEffect(window) {
            window.applyMinimumWidth()
            onDispose { }
        }
        WidgetScreen(
            state = uiState,
            onRefresh = viewModel::refresh,
            onOpenConfigFolder = viewModel::openConfigFolder,
            onUpdateProvider = viewModel::updateProvider,
            onAddProvider = viewModel::addProvider,
            onDeleteProvider = viewModel::deleteProvider,
            onMoveProvider = viewModel::moveProvider,
        )
    }
}
