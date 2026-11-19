package com.tokenquota.widget.ui.reorder

internal data class ProviderCardBounds(
    val top: Float,
    val height: Float,
)

internal fun resolveProviderTargetIndex(
    bounds: List<ProviderCardBounds>,
    fromIndex: Int,
    draggedOffsetY: Float,
): Int {
    if (fromIndex !in bounds.indices) return fromIndex
    val draggedCenter = bounds[fromIndex].top + bounds[fromIndex].height / 2f + draggedOffsetY
    return bounds.indices.count { index ->
        index != fromIndex && bounds[index].top + bounds[index].height / 2f < draggedCenter
    }
}

internal fun providerReorderShift(
    index: Int,
    fromIndex: Int,
    targetIndex: Int,
    draggedExtent: Float,
): Float = when {
    index == fromIndex -> 0f
    fromIndex < targetIndex && index in (fromIndex + 1)..targetIndex -> -draggedExtent
    fromIndex > targetIndex && index in targetIndex until fromIndex -> draggedExtent
    else -> 0f
}

internal fun resolveAutoScrollDirection(
    pointerViewportY: Float,
    viewportHeight: Float,
    edgeSize: Float,
    scrollValue: Int,
    maxScrollValue: Int,
): Int = when {
    pointerViewportY < edgeSize && scrollValue > 0 -> -1
    pointerViewportY > viewportHeight - edgeSize && scrollValue < maxScrollValue -> 1
    else -> 0
}