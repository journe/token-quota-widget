package com.tokenquota.widget.ui

import androidx.compose.material3.MaterialTheme
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import org.junit.Rule
import org.junit.Test

class AddProviderDialogCpaTemplateTest {
    @get:Rule
    val composeRule = createComposeRule()

    @Test
    fun `cpa local usage template is visible in add provider dialog`() {
        composeRule.setContent {
            MaterialTheme {
                AddProviderDialog(
                    visible = true,
                    onSave = { true },
                    onDismiss = {},
                )
            }
        }

        composeRule.onNodeWithText("CPA 本地用量").assertExists()
    }
}