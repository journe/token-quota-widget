package com.tokenquota.widget

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.DpSize
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.window.Window
import androidx.compose.ui.window.application
import androidx.compose.ui.window.rememberWindowState

fun main() = application {
    val windowState = rememberWindowState(size = DpSize(340.dp, 420.dp))

    Window(
        onCloseRequest = ::exitApplication,
        state = windowState,
        title = "Token 额度面板",
        resizable = false,
    ) {
        MaterialTheme {
            Column(
                modifier = Modifier
                    .fillMaxSize()
                    .background(Color(0xFF101418))
                    .padding(20.dp),
                verticalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                Text(text = "Token 额度面板", color = Color.White, fontSize = 20.sp)
                Text(
                    text = "项目骨架已就绪，等待接入供应商数据。",
                    color = Color(0xFFB8C0CC),
                    fontSize = 14.sp,
                )
            }
        }
    }
}