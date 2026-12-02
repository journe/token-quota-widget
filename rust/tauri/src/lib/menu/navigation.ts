import type { Action } from "svelte/action";

export interface MenuNavigationOptions {
  onClose: () => void;
  getTrigger: () => HTMLElement | null;
}

export const menuNavigation: Action<HTMLElement, MenuNavigationOptions> = (
  node,
  initial,
) => {
  let options = initial;

  function enabledItems(): HTMLButtonElement[] {
    return Array.from(
      node.querySelectorAll<HTMLButtonElement>("button:not(:disabled)"),
    );
  }

  function decorate() {
    node
      .querySelector<HTMLElement>(".m3-container")
      ?.setAttribute("role", "none");
    node.querySelectorAll<HTMLButtonElement>("button").forEach((item) => {
      item.setAttribute("role", "menuitem");
      item.tabIndex = -1;
      item.querySelector("svg")?.setAttribute("aria-hidden", "true");
    });
  }

  function focusAt(index: number) {
    const items = enabledItems();
    if (items.length === 0) {
      return;
    }
    const next = ((index % items.length) + items.length) % items.length;
    items[next]?.focus();
  }

  function closeAndRestore() {
    options.onClose();
    options.getTrigger()?.focus();
  }

  function onKeydown(event: KeyboardEvent) {
    if (event.key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      closeAndRestore();
      return;
    }

    if (!node.contains(document.activeElement)) {
      return;
    }

    const items = enabledItems();
    if (items.length === 0) {
      return;
    }
    const current = items.indexOf(document.activeElement as HTMLButtonElement);

    switch (event.key) {
      case "ArrowDown":
        event.preventDefault();
        focusAt(current < 0 ? 0 : current + 1);
        break;
      case "ArrowUp":
        event.preventDefault();
        focusAt(current < 0 ? items.length - 1 : current - 1);
        break;
      case "Home":
        event.preventDefault();
        focusAt(0);
        break;
      case "End":
        event.preventDefault();
        focusAt(items.length - 1);
        break;
      case "Tab":
        options.onClose();
        break;
      default:
        break;
    }
  }

  decorate();
  window.addEventListener("keydown", onKeydown);
  const frame = requestAnimationFrame(() => focusAt(0));

  return {
    update(next: MenuNavigationOptions) {
      options = next;
      decorate();
    },
    destroy() {
      cancelAnimationFrame(frame);
      window.removeEventListener("keydown", onKeydown);
    },
  };
};
