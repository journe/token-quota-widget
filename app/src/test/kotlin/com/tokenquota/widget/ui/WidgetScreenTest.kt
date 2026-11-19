package com.tokenquota.widget.ui

import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import org.junit.Rule
import org.junit.Test

class WidgetScreenTest {
    @get:Rule
    val composeRule = createComposeRule()

    @Test
    fun `header shows accessible icon actions`() {
        composeRule.setContent {
            WidgetScreen(
                state = WidgetUiState(),
                onAddProvider = { false },
                onDeleteProvider = { false },
                onMoveProvider = { _, _ -> false },
                onOpenConfigFolder = {},
                onRefresh = {},
                onUpdateProvider = { false },
            )
        }

        composeRule.onNodeWithContentDescription("添加供应商").assertExists()
        composeRule.onNodeWithContentDescription("打开配置目录").assertExists()
        composeRule.onNodeWithContentDescription("刷新额度").assertExists()
    }
}