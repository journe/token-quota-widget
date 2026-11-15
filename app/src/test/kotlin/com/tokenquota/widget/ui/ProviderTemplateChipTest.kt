package com.tokenquota.widget.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.toAwtImage
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performMouseInput
import androidx.compose.ui.unit.dp
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Rule
import org.junit.Test

class ProviderTemplateChipTest {
    @get:Rule
    val composeRule = createComposeRule()

    @Test
    fun `hover highlight covers the whole chip`() {
        composeRule.setContent { Host() }

        val chip = composeRule.onNodeWithTag(CHIP_TAG)
        val before = chip.captureToImage().toAwtImage()

        chip.performMouseInput { moveTo(center) }
        composeRule.waitForIdle()

        val after = chip.captureToImage().toAwtImage()
        val centerY = before.height / 2
        val edgeX = (before.width * 0.04f).toInt()
        val innerY = (before.height * 0.12f).toInt()

        assertNotEquals(
            "悬停后边缘像素应出现高亮",
            before.getRGB(edgeX, centerY),
            after.getRGB(edgeX, centerY),
        )
        assertEquals(
            "悬停高亮应充满整个控件，边缘与内部颜色需一致",
            after.getRGB(before.width / 2, innerY),
            after.getRGB(edgeX, centerY),
        )
    }

    @Composable
    private fun Host() {
        MaterialTheme(
            colorScheme = darkColorScheme(
                background = Color(0xFF1E1E1E),
                surface = Color(0xFF262626),
                primary = Color.White,
            ),
        ) {
            Box(
                modifier = Modifier
                    .background(MaterialTheme.colorScheme.surface)
                    .padding(12.dp),
            ) {
                ProviderTemplateChip(
                    text = "DeepSeek",
                    selected = false,
                    onClick = {},
                    modifier = Modifier.testTag(CHIP_TAG),
                )
            }
        }
    }

    private companion object {
        const val CHIP_TAG = "template-chip"
    }
}
