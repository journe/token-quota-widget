package com.tokenquota.widget.ui.reorder

import org.junit.Assert.assertEquals
import org.junit.Test

class ProviderReorderMathTest {
    private val cardBounds = listOf(
        ProviderCardBounds(top = 0f, height = 80f),
        ProviderCardBounds(top = 90f, height = 80f),
        ProviderCardBounds(top = 180f, height = 80f),
    )

    @Test
    fun `drag downward keeps index until dragged center passes next center`() {
        assertEquals(0, resolveProviderTargetIndex(cardBounds, fromIndex = 0, draggedOffsetY = 89f))
        assertEquals(1, resolveProviderTargetIndex(cardBounds, fromIndex = 0, draggedOffsetY = 91f))
    }

    @Test
    fun `drag upward keeps index until dragged center passes previous center`() {
        assertEquals(2, resolveProviderTargetIndex(cardBounds, fromIndex = 2, draggedOffsetY = -89f))
        assertEquals(1, resolveProviderTargetIndex(cardBounds, fromIndex = 2, draggedOffsetY = -91f))
    }

    @Test
    fun `long drag jumps across multiple cards`() {
        assertEquals(2, resolveProviderTargetIndex(cardBounds, fromIndex = 0, draggedOffsetY = 200f))
        assertEquals(0, resolveProviderTargetIndex(cardBounds, fromIndex = 2, draggedOffsetY = -200f))
    }

    @Test
    fun `invalid source index returns itself`() {
        assertEquals(5, resolveProviderTargetIndex(cardBounds, fromIndex = 5, draggedOffsetY = 120f))
    }

    @Test
    fun `items between source and target shift by dragged extent`() {
        assertEquals(-90f, providerReorderShift(1, fromIndex = 0, targetIndex = 2, draggedExtent = 90f))
        assertEquals(-90f, providerReorderShift(2, fromIndex = 0, targetIndex = 2, draggedExtent = 90f))
        assertEquals(0f, providerReorderShift(0, fromIndex = 0, targetIndex = 2, draggedExtent = 90f))
        assertEquals(0f, providerReorderShift(3, fromIndex = 3, targetIndex = 2, draggedExtent = 90f))
    }

    @Test
    fun `items below source shift down when dragging upward`() {
        assertEquals(90f, providerReorderShift(0, fromIndex = 2, targetIndex = 0, draggedExtent = 90f))
        assertEquals(90f, providerReorderShift(1, fromIndex = 2, targetIndex = 0, draggedExtent = 90f))
        assertEquals(0f, providerReorderShift(2, fromIndex = 2, targetIndex = 0, draggedExtent = 90f))
    }

    @Test
    fun `no shift when target equals source`() {
        assertEquals(0f, providerReorderShift(0, fromIndex = 1, targetIndex = 1, draggedExtent = 90f))
        assertEquals(0f, providerReorderShift(2, fromIndex = 1, targetIndex = 1, draggedExtent = 90f))
    }

    @Test
    fun `auto scroll triggers near viewport edges only`() {
        assertEquals(-1, resolveAutoScrollDirection(10f, viewportHeight = 600f, edgeSize = 48f, scrollValue = 100, maxScrollValue = 500))
        assertEquals(1, resolveAutoScrollDirection(590f, viewportHeight = 600f, edgeSize = 48f, scrollValue = 100, maxScrollValue = 500))
        assertEquals(0, resolveAutoScrollDirection(300f, viewportHeight = 600f, edgeSize = 48f, scrollValue = 100, maxScrollValue = 500))
    }

    @Test
    fun `auto scroll respects scroll bounds`() {
        assertEquals(0, resolveAutoScrollDirection(10f, viewportHeight = 600f, edgeSize = 48f, scrollValue = 0, maxScrollValue = 500))
        assertEquals(0, resolveAutoScrollDirection(590f, viewportHeight = 600f, edgeSize = 48f, scrollValue = 500, maxScrollValue = 500))
    }
}