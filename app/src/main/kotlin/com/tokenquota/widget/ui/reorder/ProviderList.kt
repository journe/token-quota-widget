package com.tokenquota.widget.ui.reorder

import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.gestures.detectDragGesturesAfterLongPress
import androidx.compose.foundation.gestures.scrollBy
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.unit.dp
import androidx.compose.ui.zIndex
import com.tokenquota.widget.domain.ProviderConfig
import com.tokenquota.widget.ui.QuotaCard
import com.tokenquota.widget.ui.QuotaDisplayItem
import kotlinx.coroutines.delay

private val CardSpacing = 10.dp
private val ListTopPadding = 16.dp
private val DragEdgeSize = 48.dp
private val AutoScrollStep = 8.dp
private val DraggedCardShape = RoundedCornerShape(12.dp)
private const val DraggedCardScale = 1.02f
private const val AutoScrollFrameMillis = 16L
private const val CardShiftAnimationMillis = 160

private data class DragSession(
    val providerId: String,
    val itemTop: Float,
    val pointerOffset: Float,
    val offset: Float,
    val extent: Float,
    val targetIndex: Int,
    val autoScrollDirection: Int = 0,
)

@Composable
internal fun ProviderList(
    items: List<QuotaDisplayItem>,
    onDelete: (String) -> Boolean,
    onEdit: (ProviderConfig) -> Unit,
    onRefresh: () -> Unit,
    onReorder: (String, Int) -> Unit,
) {
    val scrollState = rememberScrollState()
    val density = LocalDensity.current
    val spacingPx = with(density) { CardSpacing.toPx() }
    val contentTopPx = with(density) { ListTopPadding.toPx() }
    val edgePx = with(density) { DragEdgeSize.toPx() }
    val autoScrollStepPx = with(density) { AutoScrollStep.toPx() }
    val cardHeights = remember { mutableStateMapOf<String, Float>() }
    val currentItems by rememberUpdatedState(items)
    var dragSession by remember { mutableStateOf<DragSession?>(null) }
    var viewportHeightPx by remember { mutableStateOf(0) }

    fun currentBounds(): List<ProviderCardBounds>? =
        orderedBounds(currentItems, cardHeights, spacingPx, contentTopPx)

    fun withTarget(session: DragSession): DragSession {
        val bounds = currentBounds() ?: return session
        val fromIndex = currentItems.indexOfFirst { it.provider.id == session.providerId }
        if (fromIndex < 0) return session
        return session.copy(
            targetIndex = resolveProviderTargetIndex(bounds, fromIndex, session.offset),
        )
    }

    fun withAutoScroll(session: DragSession): DragSession = session.copy(
        autoScrollDirection = resolveAutoScrollDirection(
            pointerViewportY = session.itemTop + session.pointerOffset + session.offset - scrollState.value,
            viewportHeight = viewportHeightPx.toFloat(),
            edgeSize = edgePx,
            scrollValue = scrollState.value,
            maxScrollValue = scrollState.maxValue,
        ),
    )

    fun withDerivedState(session: DragSession): DragSession = withAutoScroll(withTarget(session))

    LaunchedEffect(dragSession?.providerId) {
        while (dragSession?.providerId != null) {
            val session = dragSession
            if (session != null && session.autoScrollDirection != 0) {
                val consumed = scrollState.scrollBy(session.autoScrollDirection * autoScrollStepPx)
                dragSession = if (consumed == 0f) {
                    session.copy(autoScrollDirection = 0)
                } else {
                    withDerivedState(session.copy(offset = session.offset + consumed))
                }
            }
            delay(AutoScrollFrameMillis)
        }
    }

    Column(
        modifier = Modifier
            .fillMaxWidth()
            .onSizeChanged { viewportHeightPx = it.height }
            .verticalScroll(scrollState)
            .padding(top = ListTopPadding),
        verticalArrangement = Arrangement.spacedBy(CardSpacing),
    ) {
        val session = dragSession
        val fromIndex = session?.let { active -> items.indexOfFirst { it.provider.id == active.providerId } } ?: -1
        items.forEachIndexed { index, item ->
            key(item.provider.id) {
                val isDragging = session?.providerId == item.provider.id
                val draggingTranslation = session?.offset ?: 0f
                val shift = if (!isDragging && session != null && fromIndex >= 0) {
                    providerReorderShift(
                        index = index,
                        fromIndex = fromIndex,
                        targetIndex = session.targetIndex,
                        draggedExtent = session.extent,
                    )
                } else {
                    0f
                }
                val animatedShift by animateFloatAsState(
                    targetValue = shift,
                    animationSpec = tween(CardShiftAnimationMillis),
                    label = "providerCardShift",
                )
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .testTag("provider-card-${item.provider.id}")
                        .zIndex(if (isDragging) 1f else 0f)
                        .graphicsLayer {
                            translationY = if (isDragging) draggingTranslation else animatedShift
                            scaleX = if (isDragging) DraggedCardScale else 1f
                            scaleY = if (isDragging) DraggedCardScale else 1f
                            shadowElevation = if (isDragging) 12.dp.toPx() else 0f
                            shape = DraggedCardShape
                            clip = false
                        }
                        .onSizeChanged { cardHeights[item.provider.id] = it.height.toFloat() }
                        .pointerInput(item.provider.id) {
                            detectDragGesturesAfterLongPress(
                                onDragStart = { startOffset ->
                                    val bounds = currentBounds()
                                    val startIndex = currentItems.indexOfFirst { it.provider.id == item.provider.id }
                                    if (bounds != null && startIndex >= 0) {
                                        val startSession = DragSession(
                                            providerId = item.provider.id,
                                            itemTop = bounds[startIndex].top,
                                            pointerOffset = startOffset.y,
                                            offset = 0f,
                                            extent = bounds[startIndex].height + spacingPx,
                                            targetIndex = startIndex,
                                        )
                                        dragSession = withAutoScroll(startSession)
                                    }
                                },
                                onDrag = { change, dragAmount ->
                                    val active = dragSession
                                    if (active == null || active.providerId != item.provider.id) {
                                        return@detectDragGesturesAfterLongPress
                                    }
                                    change.consume()
                                    dragSession = withDerivedState(active.copy(offset = active.offset + dragAmount.y))
                                },
                                onDragEnd = {
                                    val active = dragSession
                                    val from = active?.let { session -> currentItems.indexOfFirst { it.provider.id == session.providerId } } ?: -1
                                    if (active != null && from >= 0 && active.targetIndex != from) {
                                        onReorder(active.providerId, active.targetIndex)
                                    }
                                    dragSession = null
                                },
                                onDragCancel = { dragSession = null },
                            )
                        },
                ) {
                    QuotaCard(
                        item = item,
                        onDelete = { onDelete(item.provider.id) },
                        onEdit = { onEdit(item.provider) },
                        onRefresh = onRefresh,
                    )
                }
            }
        }
    }
}

private fun orderedBounds(
    items: List<QuotaDisplayItem>,
    cardHeights: Map<String, Float>,
    spacing: Float,
    contentTop: Float,
): List<ProviderCardBounds>? {
    val bounds = ArrayList<ProviderCardBounds>(items.size)
    var top = contentTop
    for (item in items) {
        val height = cardHeights[item.provider.id] ?: return null
        bounds += ProviderCardBounds(top = top, height = height)
        top += height + spacing
    }
    return bounds
}