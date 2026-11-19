package com.tokenquota.widget.ui.reorder

import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.test.MouseButton
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performMouseInput
import com.tokenquota.widget.domain.ProviderConfig
import com.tokenquota.widget.domain.QuotaLoadState
import com.tokenquota.widget.domain.QuotaSnapshot
import com.tokenquota.widget.ui.QuotaDisplayItem
import java.math.BigDecimal
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test

class ProviderListTest {
    @get:Rule
    val composeRule = createComposeRule()

    @Test
    fun `long press drag downward requests reorder`() {
        var reorder: Pair<String, Int>? = null
        composeRule.setContent {
            ProviderList(
                items = listOf(
                    displayItem(id = "a", name = "A"),
                    displayItem(id = "b", name = "B"),
                    displayItem(id = "c", name = "C"),
                ),
                onDelete = { true },
                onEdit = {},
                onRefresh = {},
                onReorder = { providerId, targetIndex -> reorder = providerId to targetIndex },
            )
        }

        composeRule.onNodeWithTag("provider-card-a").performMouseInput {
            moveTo(center)
            press(MouseButton.Primary)
            advanceEventTime(700)
            moveBy(Offset(0f, 260f))
            advanceEventTime(100)
            release(MouseButton.Primary)
        }
        composeRule.waitForIdle()

        assertNotNull(reorder)
        assertEquals("a", reorder?.first)
        assertTrue((reorder?.second ?: 0) >= 1)
    }

    @Test
    fun `short press drag does not request reorder`() {
        var reorder: Pair<String, Int>? = null
        composeRule.setContent {
            ProviderList(
                items = listOf(
                    displayItem(id = "a", name = "A"),
                    displayItem(id = "b", name = "B"),
                ),
                onDelete = { true },
                onEdit = {},
                onRefresh = {},
                onReorder = { providerId, targetIndex -> reorder = providerId to targetIndex },
            )
        }

        composeRule.onNodeWithTag("provider-card-a").performMouseInput {
            moveTo(center)
            press(MouseButton.Primary)
            moveBy(Offset(0f, 260f))
            release(MouseButton.Primary)
        }
        composeRule.waitForIdle()

        assertEquals(null, reorder)
    }

    private fun displayItem(id: String, name: String) = QuotaDisplayItem(
        provider = ProviderConfig(id = id, name = name, type = "custom-json"),
        snapshot = QuotaSnapshot(
            providerId = id,
            state = QuotaLoadState.Success,
            remainingAmount = BigDecimal.TEN,
        ),
    )
}