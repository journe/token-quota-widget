import {
  animateGhost,
  createDragGhost,
  removeGhost,
  translateGhost,
} from "./ghost";
import {
  findCard,
  layoutOffset,
  measureDragRects,
  rowMajorInsertIndex,
  type DragRect,
} from "./geometry";

export const DRAG_FLIP_MS = 180;

const ACTIVATE_DISTANCE = 3;
const DROP_MS = DRAG_FLIP_MS + 30;

interface ActiveDrag {
  pointerId: number;
  id: string;
  fromIndex: number;
  toIndex: number;
  list: HTMLElement;
  ids: string[];
  rects: Map<string, DragRect>;
  startX: number;
  startY: number;
  startLeft: number;
  startTop: number;
  lastX: number;
  lastY: number;
  activated: boolean;
}

type DropHandler = (from: number, to: number) => Promise<void> | void;

export function createCardDrag(onDrop: DropHandler) {
  let draggingId = $state<string | null>(null);
  let previewIds = $state<string[]>([]);
  let drag: ActiveDrag | null = null;
  let ghost: HTMLElement | null = null;
  let dropTimer: number | null = null;
  let wakeSleep: (() => void) | null = null;

  function begin(event: PointerEvent, id: string, list: HTMLElement) {
    if (drag || event.button !== 0) {
      return;
    }
    const source = findCard(list, id);
    const ids = Array.from(
      list.querySelectorAll<HTMLElement>("[data-provider-id]"),
      (element) => element.dataset.providerId ?? "",
    ).filter(Boolean);
    if (!source || ids.length < 2) {
      return;
    }

    event.preventDefault();
    event.stopPropagation();
    const handle = event.currentTarget;
    if (handle instanceof HTMLElement) {
      try {
        handle.setPointerCapture(event.pointerId);
      } catch {
        // 指针捕获不可用时仍依赖 window 监听完成拖拽。
      }
    }
    const rect = source.getBoundingClientRect();

    drag = {
      pointerId: event.pointerId,
      id,
      fromIndex: ids.indexOf(id),
      toIndex: ids.indexOf(id),
      list,
      ids,
      rects: measureDragRects(list, ids),
      startX: event.clientX,
      startY: event.clientY,
      startLeft: rect.left,
      startTop: rect.top,
      lastX: event.clientX,
      lastY: event.clientY,
      activated: false,
    };
    window.addEventListener("pointermove", handleMove, { passive: false });
    window.addEventListener("pointerup", handleUp);
    window.addEventListener("pointercancel", handleCancel);
    window.addEventListener("blur", handleBlur);
    window.addEventListener("keydown", handleKeyDown);
  }

  function handleMove(event: PointerEvent) {
    const state = drag;
    if (!state || event.pointerId !== state.pointerId) {
      return;
    }
    if (!state.activated) {
      const moved = Math.hypot(
        event.clientX - state.startX,
        event.clientY - state.startY,
      );
      if (moved < ACTIVATE_DISTANCE) {
        return;
      }
      activate(state);
    }

    event.preventDefault();
    state.lastX = event.clientX;
    state.lastY = event.clientY;
    moveGhost(state);
    updatePreview(state);
  }

  function activate(state: ActiveDrag) {
    const source = findCard(state.list, state.id);
    if (!source) {
      return;
    }
    const clone = createDragGhost(source);
    document.body.appendChild(clone);

    state.activated = true;
    ghost = clone;
    draggingId = state.id;
    previewIds = [...state.ids];
    document.body.classList.add("card-dragging");
    moveGhost(state);
  }

  function moveGhost(state: ActiveDrag) {
    if (!ghost) return;
    const x = state.lastX - state.startX;
    const y = state.lastY - state.startY;
    translateGhost(ghost, x, y, 1.015);
  }

  function updatePreview(state: ActiveDrag) {
    const target = rowMajorInsertIndex(state.ids, state.id, state.rects, {
      x: state.lastX,
      y: state.lastY,
    });
    const without = state.ids.filter((id) => id !== state.id);
    const next = without.slice();
    next.splice(target, 0, state.id);
    state.toIndex = target;
    if (next.some((id, index) => previewIds[index] !== id)) {
      previewIds = next;
    }
  }

  function handleUp(event: PointerEvent) {
    const state = drag;
    if (!state || event.pointerId !== state.pointerId) {
      return;
    }
    if (!state.activated) {
      detachListeners();
      drag = null;
      return;
    }
    state.lastX = event.clientX;
    state.lastY = event.clientY;
    updatePreview(state);
    void settle(state);
  }

  async function settle(state: ActiveDrag) {
    detachListeners();
    animateGhostToSlot(state);
    const moved = state.fromIndex !== state.toIndex;
    try {
      const commit = moved
        ? onDrop(state.fromIndex, state.toIndex)
        : undefined;
      await Promise.all([sleep(DROP_MS), Promise.resolve(commit)]);
    } catch {
      // 排序失败由视图层重新加载并提示，浮层仍需回收。
    } finally {
      if (drag === state) {
        reset();
      }
    }
  }

  function animateGhostToSlot(state: ActiveDrag) {
    if (!ghost) return;
    const slot = findCard(state.list, state.id);
    const listRect = state.list.getBoundingClientRect();
    const offset = slot
      ? layoutOffset(slot, state.list)
      : { left: 0, top: 0 };
    const x = listRect.left + offset.left - state.startLeft;
    const y = listRect.top + offset.top - state.startTop;
    animateGhost(ghost, x, y, DRAG_FLIP_MS);
  }

  function handleCancel(event: PointerEvent) {
    const state = drag;
    if (!state || event.pointerId !== state.pointerId) {
      return;
    }
    void cancel(state);
  }

  function handleBlur() {
    if (drag) {
      void cancel(drag);
    }
  }

  function handleKeyDown(event: KeyboardEvent) {
    if (event.key === "Escape" && drag?.activated) {
      event.preventDefault();
      void cancel(drag);
    }
  }

  async function cancel(state: ActiveDrag) {
    detachListeners();
    if (!state.activated) {
      drag = null;
      return;
    }
    previewIds = [...state.ids];
    if (ghost) {
      animateGhost(ghost, 0, 0, DRAG_FLIP_MS);
    }
    await sleep(DROP_MS);
    if (drag === state) {
      reset();
    }
  }

  function detachListeners() {
    window.removeEventListener("pointermove", handleMove);
    window.removeEventListener("pointerup", handleUp);
    window.removeEventListener("pointercancel", handleCancel);
    window.removeEventListener("blur", handleBlur);
    window.removeEventListener("keydown", handleKeyDown);
  }

  function sleep(ms: number): Promise<void> {
    return new Promise((resolve) => {
      wakeSleep = resolve;
      dropTimer = window.setTimeout(() => {
        dropTimer = null;
        wakeSleep = null;
        resolve();
      }, ms);
    });
  }

  function reset() {
    detachListeners();
    if (dropTimer !== null) {
      window.clearTimeout(dropTimer);
      dropTimer = null;
    }
    wakeSleep?.();
    wakeSleep = null;
    const clone = ghost;
    ghost = null;
    drag = null;
    draggingId = null;
    previewIds = [];
    document.body.classList.remove("card-dragging");
    if (clone) {
      removeGhost(clone);
    }
  }

  function dispose() {
    reset();
  }

  return {
    get draggingId() {
      return draggingId;
    },
    get previewIds() {
      return previewIds;
    },
    begin,
    dispose,
  };
}