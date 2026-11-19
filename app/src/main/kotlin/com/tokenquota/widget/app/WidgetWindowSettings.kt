package com.tokenquota.widget.app

import java.awt.Dimension
import java.awt.Frame

internal const val MINIMUM_WINDOW_WIDTH = 320

internal fun Frame.applyMinimumWidth(
    minimumWidth: Int = MINIMUM_WINDOW_WIDTH,
) {
    minimumSize = Dimension(minimumWidth, minimumSize.height)
}