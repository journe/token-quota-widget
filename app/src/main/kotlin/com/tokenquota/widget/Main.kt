package com.tokenquota.widget

import androidx.compose.ui.unit.DpSize
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Window
import androidx.compose.ui.window.application
import androidx.compose.ui.window.rememberWindowState
import com.tokenquota.widget.ui.WidgetScreen
import com.tokenquota.widget.ui.WidgetUiState

fun main() = application {
    val windowState = rememberWindowState(size = DpSize(340.dp, 420.dp))

    Window(
        onCloseRequest = ::exitApplication,
        state = windowState,
        title = "Token 额度面板",
        resizable = false,
    ) {
        WidgetScreen(
            state = WidgetUiState(),
            onRefresh = {},
        )
    }
}