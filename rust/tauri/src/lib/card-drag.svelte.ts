import { tick } from "svelte";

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
  centers: Map<string, number>;
  startX: number;
  startY: number;
  lastY: number;
  startTop: number;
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

  function findCard(list: HTMLElement, id: string): HTMLElement | null {
    return list.querySelector<HTMLElement>(
      `[data-provider-id="${CSS.escape(id)}"]`,
    );
  }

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
    const listRect = list.getBoundingClientRect();
    const centers = new Map<string, number>();
    for (const cardId of ids) {
      const element = findCard(list, cardId);
      if (!element) continue;
      const rect = element.getBoundingClientRect();
      centers.set(cardId, rect.top + rect.height / 2 - listRect.top);
    }
    const rect = source.getBoundingClientRect();

    drag = {
      pointerId: event.pointerId,
      id,
      fromIndex: ids.indexOf(id),
      toIndex: ids.indexOf(id),
      list,
      ids,
      centers,
      startX: event.clientX,
      startY: event.clientY,
      lastY: event.clientY,
      startTop: rect.top,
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
    state.lastY = event.clientY;
    moveGhost(state);
    updatePreview(state);
  }

  function activate(state: ActiveDrag) {
    const source = findCard(state.list, state.id);
    if (!source) {
      return;
    }
    const rect = source.getBoundingClientRect();
    const clone = source.cloneNode(true) as HTMLElement;
    clone.classList.remove("dragging");
    clone.removeAttribute("id");
    clone.setAttribute("aria-hidden", "true");
    clone.setAttribute("inert", "");
    clone.classList.add("card-drag-ghost");
    Object.assign(clone.style, {
      position: "fixed",
      left: `${rect.left}px`,
      top: `${rect.top}px`,
      width: `${rect.width}px`,
      height: `${rect.height}px`,
      margin: "0",
      zIndex: "1000",
      pointerEvents: "none",
      transformOrigin: "center top",
      willChange: "transform",
      boxShadow: "0 20px 44px rgba(0, 0, 0, 0.5)",
      transition: "box-shadow 160ms ease",
    });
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
    const offset = state.lastY - state.startY;
    ghost.style.transform = `translate3d(0, ${offset}px, 0) scale(1.015)`;
  }

  function updatePreview(state: ActiveDrag) {
    const listRect = state.list.getBoundingClientRect();
    const pointerY = state.lastY - listRect.top;
    const without = state.ids.filter((id) => id !== state.id);
    const target = without.filter(
      (id) => (state.centers.get(id) ?? 0) < pointerY,
    ).length;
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
    const listTop = state.list.getBoundingClientRect().top;
    const offset = slot
      ? listTop + layoutTop(slot, state.list) - state.startTop
      : 0;
    ghost.style.transition =
      `transform ${DRAG_FLIP_MS}ms cubic-bezier(0.2, 0, 0, 1), ` +
      `box-shadow ${DRAG_FLIP_MS}ms ease`;
    ghost.style.transform = `translate3d(0, ${offset}px, 0) scale(1)`;
    ghost.style.boxShadow = "0 6px 16px rgba(0, 0, 0, 0.28)";
  }

  function layoutTop(element: HTMLElement, list: HTMLElement): number {
    if (element.offsetParent === list) {
      return element.offsetTop;
    }
    if (element.offsetParent === list.offsetParent) {
      return element.offsetTop - list.offsetTop;
    }
    return element.getBoundingClientRect().top - list.getBoundingClientRect().top;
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
      ghost.style.transition =
        `transform ${DRAG_FLIP_MS}ms cubic-bezier(0.2, 0, 0, 1), ` +
        `box-shadow ${DRAG_FLIP_MS}ms ease`;
      ghost.style.transform = "translate3d(0, 0, 0) scale(1)";
      ghost.style.boxShadow = "0 6px 16px rgba(0, 0, 0, 0.28)";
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
      void tick().then(() => clone.remove());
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
