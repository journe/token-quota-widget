package com.tokenquota.widget.app

import org.junit.Assert.assertEquals
import org.junit.Test
import java.awt.Dimension
import java.awt.Frame

class WidgetWindowSettingsTest {
    @Test
    fun `window minimum width is 300 pixels`() {
        val window = Frame()

        window.applyMinimumWidth()

        assertEquals(Dimension(300, 0), window.minimumSize)
        window.dispose()
    }
}