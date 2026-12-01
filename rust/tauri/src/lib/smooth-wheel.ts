const MIN_DELTA = 0.1;
const SETTLE_PX = 0.5;

export interface SmoothWheelOptions {
  /** 每帧追赶剩余距离的比例，越大越跟手。 */
  damping?: number;
  /** 单次滚轮事件允许的最大位移，防止偶发的大 delta 跳变。 */
  maxStep?: number;
}

function lineHeight(node: HTMLElement): number {
  const parsed = Number.parseFloat(getComputedStyle(node).lineHeight);
  return Number.isFinite(parsed) && parsed > 0 ? parsed : 20;
}

function deltaInPixels(event: WheelEvent, node: HTMLElement): number {
  switch (event.deltaMode) {
    case WheelEvent.DOM_DELTA_LINE:
      return event.deltaY * lineHeight(node);
    case WheelEvent.DOM_DELTA_PAGE:
      return event.deltaY * node.clientHeight * 0.9;
    default:
      return event.deltaY;
  }
}

export function smoothWheel(
  node: HTMLElement,
  options: SmoothWheelOptions = {},
) {
  const damping = Math.min(0.6, Math.max(0.08, options.damping ?? 0.22));
  const maxStep = Math.max(1, options.maxStep ?? 240);
  let target = node.scrollTop;
  let applied = node.scrollTop;
  let frame = 0;

  function maxScroll(): number {
    return Math.max(0, node.scrollHeight - node.clientHeight);
  }

  function stop() {
    if (frame !== 0) {
      cancelAnimationFrame(frame);
      frame = 0;
    }
  }

  function tick() {
    const remaining = target - node.scrollTop;
    if (Math.abs(remaining) < SETTLE_PX) {
      node.scrollTop = target;
      frame = 0;
      applied = node.scrollTop;
      return;
    }
    node.scrollTop += remaining * damping;
    applied = node.scrollTop;
    frame = requestAnimationFrame(tick);
  }

  function onScroll() {
    // 动画帧之外的滚动来自滚动条或键盘，需要重新同步目标位置。
    if (Math.abs(node.scrollTop - applied) <= 1) {
      return;
    }
    stop();
    target = node.scrollTop;
    applied = node.scrollTop;
  }

  function onWheel(event: WheelEvent) {
    if (event.defaultPrevented || event.ctrlKey || event.metaKey) {
      return;
    }
    if (Math.abs(event.deltaX) > Math.abs(event.deltaY)) {
      return;
    }
    if (maxScroll() <= 0) {
      return;
    }
    const delta = deltaInPixels(event, node);
    if (Math.abs(delta) < MIN_DELTA) {
      return;
    }

    event.preventDefault();
    const base = frame === 0 ? node.scrollTop : target;
    const step = Math.max(-maxStep, Math.min(maxStep, delta));
    target = Math.min(maxScroll(), Math.max(0, base + step));
    if (frame === 0) {
      frame = requestAnimationFrame(tick);
    }
  }

  node.addEventListener("wheel", onWheel, { passive: false });
  node.addEventListener("scroll", onScroll, { passive: true });

  return {
    destroy() {
      stop();
      node.removeEventListener("wheel", onWheel);
      node.removeEventListener("scroll", onScroll);
    },
  };
}