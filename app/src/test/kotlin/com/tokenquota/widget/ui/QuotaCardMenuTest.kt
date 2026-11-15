package com.tokenquota.widget.ui

import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import com.tokenquota.widget.domain.ProviderConfig
import com.tokenquota.widget.domain.QuotaLoadState
import com.tokenquota.widget.domain.QuotaSnapshot
import org.junit.Assert.assertTrue
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test

class QuotaCardMenuTest {
    @get:Rule
    val composeRule = createComposeRule()

    @Test
    fun `generic quota card opens edit action from more menu`() {
        val editCalls = intArrayOf(0)

        composeRule.setContent {
            QuotaCard(
                item = QuotaDisplayItem(
                    provider = ProviderConfig(id = "onetoken", name = "OneToken", type = "onetoken"),
                    snapshot = QuotaSnapshot(providerId = "onetoken", state = QuotaLoadState.Success),
                ),
                onDelete = {},
                onEdit = { editCalls[0]++ },
                onRefresh = {},
            )
        }

        composeRule.onNodeWithContentDescription("更多操作").performClick()
        composeRule.onNodeWithText("修改").performClick()

        assertEquals(1, editCalls[0])
    }

    @Test
    fun `zai coding plan card opens delete action from more menu`() {
        val deleteCalls = intArrayOf(0)

        composeRule.setContent {
            ZaiCodingPlanCard(
                item = QuotaDisplayItem(
                    provider = ProviderConfig(id = "zai", name = "智谱", type = "zai-coding-plan"),
                    snapshot = QuotaSnapshot(providerId = "zai", state = QuotaLoadState.Success),
                ),
                onDelete = { deleteCalls[0]++ },
                onEdit = {},
                onRefresh = {},
            )
        }

        composeRule.onNodeWithContentDescription("更多操作").performClick()
        composeRule.onNodeWithText("删除").performClick()

        assertEquals(1, deleteCalls[0])
    }

    @Test
    fun `more menu stays anchored to its button`() {
        composeRule.setContent {
            ZaiCodingPlanCard(
                item = QuotaDisplayItem(
                    provider = ProviderConfig(id = "zai", name = "智谱", type = "zai-coding-plan"),
                    snapshot = QuotaSnapshot(providerId = "zai", state = QuotaLoadState.Success),
                ),
                onDelete = {},
                onEdit = {},
                onRefresh = {},
            )
        }

        val button = composeRule.onNodeWithContentDescription("更多操作").fetchSemanticsNode()
        val buttonPosition = button.positionInRoot
        val buttonSize = button.size

        composeRule.onNodeWithContentDescription("更多操作").performClick()

        val buttonAfterClick = composeRule.onNodeWithContentDescription("更多操作").fetchSemanticsNode()
        val menu = composeRule.onNodeWithTag("card-actions-menu").fetchSemanticsNode()
        val menuLeft = menu.positionInRoot.x
        val menuRight = menuLeft + menu.size.width
        val buttonLeft = buttonPosition.x
        val buttonRight = buttonLeft + buttonSize.width

        assertEquals(buttonPosition, buttonAfterClick.positionInRoot)
        assertEquals(buttonSize, buttonAfterClick.size)
        assertTrue(
            "菜单应横向覆盖按钮锚点，按钮=[$buttonLeft, $buttonRight]，菜单=[$menuLeft, $menuRight]",
            menuLeft <= buttonRight && menuRight >= buttonLeft,
        )
        assertTrue(
            "菜单应从按钮下方展开，按钮 bottom=${buttonPosition.y + buttonSize.height}，菜单 top=${menu.positionInRoot.y}",
            menu.positionInRoot.y >= buttonPosition.y + buttonSize.height,
        )
    }
}
