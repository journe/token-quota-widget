import { tick } from "svelte";

const RESTING_SHADOW = "0 6px 16px rgba(0, 0, 0, 0.28)";

export function createDragGhost(source: HTMLElement): HTMLElement {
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
    height: "auto",
    margin: "0",
    zIndex: "1000",
    pointerEvents: "none",
    transformOrigin: "center top",
    willChange: "transform",
    boxShadow: "0 20px 44px rgba(0, 0, 0, 0.5)",
    transition: "box-shadow 160ms ease",
  });
  return clone;
}

export function translateGhost(
  ghost: HTMLElement,
  x: number,
  y: number,
  scale: number,
) {
  ghost.style.transform = `translate3d(${x}px, ${y}px, 0) scale(${scale})`;
}

export function animateGhost(
  ghost: HTMLElement,
  x: number,
  y: number,
  duration: number,
) {
  ghost.style.transition =
    `transform ${duration}ms cubic-bezier(0.2, 0, 0, 1), ` +
    `box-shadow ${duration}ms ease`;
  ghost.style.transform = `translate3d(${x}px, ${y}px, 0) scale(1)`;
  ghost.style.boxShadow = RESTING_SHADOW;
}

export function removeGhost(ghost: HTMLElement) {
  void tick().then(() => ghost.remove());
}