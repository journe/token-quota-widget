<script lang="ts">
  interface Props {
    models: { model: string; color: string }[];
  }

  let { models }: Props = $props();

  let open = $state(false);
  let openUpward = $state(false);
  let container: HTMLDivElement | undefined = $state();
  let button: HTMLButtonElement | undefined = $state();
  let legendEl: HTMLUListElement | undefined = $state();
  let anchor = $state<{
    top: number;
    right: number;
    bottom: number;
  } | null>(null);

  const disabled = $derived(models.length === 0);

  const popoverStyle = $derived.by(() => {
    if (!anchor) {
      return "";
    }
    return openUpward
      ? `bottom: ${window.innerHeight - anchor.top + 9}px; right: ${anchor.right}px;`
      : `top: ${anchor.bottom + 9}px; right: ${anchor.right}px;`;
  });

  $effect(() => {
    if (!open) {
      return;
    }
    const onPointerDown = (event: PointerEvent) => {
      if (!container?.contains(event.target as Node)) {
        open = false;
      }
    };
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        open = false;
      }
    };
    const onScroll = (event: Event) => {
      if (!container?.contains(event.target as Node)) {
        updateAnchor();
      }
    };
    const onResize = () => {
      open = false;
    };
    document.addEventListener("pointerdown", onPointerDown, true);
    document.addEventListener("keydown", onKeyDown);
    window.addEventListener("scroll", onScroll, true);
    window.addEventListener("resize", onResize);
    return () => {
      document.removeEventListener("pointerdown", onPointerDown, true);
      document.removeEventListener("keydown", onKeyDown);
      window.removeEventListener("scroll", onScroll, true);
      window.removeEventListener("resize", onResize);
    };
  });

  function toggle() {
    if (disabled) {
      return;
    }
    if (open) {
      open = false;
      return;
    }
    updateAnchor();
    open = true;
  }

  function updateAnchor() {
    if (!button) {
      return;
    }
    const rect = button.getBoundingClientRect();
    anchor = {
      top: rect.top,
      right: window.innerWidth - rect.right,
      bottom: rect.bottom,
    };
    openUpward = window.innerHeight - rect.bottom < 240 && rect.top > 240;
  }

  function handleWheel(event: WheelEvent) {
    if (legendEl && legendEl.scrollHeight > legendEl.clientHeight) {
      event.stopPropagation();
    }
  }
</script>

<div class="anchor" bind:this={container}>
  <button
    bind:this={button}
    type="button"
    class="info"
    aria-label="查看模型图例"
    aria-expanded={open}
    aria-controls="cpa-model-legend"
    disabled={disabled}
    onclick={toggle}
  >
    <svg viewBox="0 0 16 16" aria-hidden="true">
      <circle
        cx="8"
        cy="8"
        r="6.25"
        fill="none"
        stroke="currentColor"
        stroke-width="1.5"
      ></circle>
      <circle cx="8" cy="4.75" r="0.9" fill="currentColor"></circle>
      <path
        d="M8 7.2v4.2"
        stroke="currentColor"
        stroke-width="1.5"
        stroke-linecap="round"
      ></path>
    </svg>
  </button>

  {#if open}
    <div
      id="cpa-model-legend"
      class="popover"
      class:upward={openUpward}
      role="dialog"
      aria-label="模型图例"
      style={popoverStyle}
    >
      <span class="arrow" aria-hidden="true"></span>
      <strong class="title">模型图例</strong>
      <ul class="legend" bind:this={legendEl} onwheel={handleWheel}>
        {#each models as item (item.model)}
          <li>
            <i class="dot" style={`background: ${item.color}`}></i>
            <span class="legend-label">{item.model || "未知模型"}</span>
          </li>
        {/each}
      </ul>
    </div>
  {/if}
</div>

<style>
  .anchor {
    display: flex;
    flex: none;
  }

  .info {
    display: grid;
    width: 24px;
    height: 24px;
    padding: 0;
    place-items: center;
    border: 1px solid var(--m3c-outline-variant);
    border-radius: 50%;
    background: var(--m3c-surface-container-high);
    color: var(--m3c-on-surface-variant);
    cursor: pointer;
  }

  .info svg {
    width: 14px;
    height: 14px;
  }

  .info:hover:not(:disabled) {
    background: var(--m3c-surface-container-highest);
    color: var(--m3c-on-surface);
  }

  .info:disabled {
    cursor: default;
    opacity: 0.4;
  }

  .info:focus-visible {
    outline: 2px solid var(--m3c-primary);
    outline-offset: 1px;
  }

  .popover {
    position: fixed;
    z-index: 60;
    width: max-content;
    min-width: 190px;
    max-width: min(300px, calc(100vw - 32px));
    max-height: min(260px, calc(100vh - 24px));
    padding: 10px 12px;
    border: 1px solid var(--m3c-outline-variant);
    border-radius: 12px;
    background: var(--m3c-surface-container-highest);
    box-shadow: 0 14px 36px rgb(0 0 0 / 45%);
    color: var(--m3c-on-surface);
    transform-origin: top right;
    animation: popover-in 150ms cubic-bezier(0.2, 0.8, 0.2, 1);
  }

  .popover.upward {
    transform-origin: bottom right;
  }

  .arrow {
    position: absolute;
    top: -5px;
    right: 11px;
    width: 8px;
    height: 8px;
    border-top: 1px solid var(--m3c-outline-variant);
    border-left: 1px solid var(--m3c-outline-variant);
    background: var(--m3c-surface-container-highest);
    transform: rotate(45deg);
  }

  .upward .arrow {
    top: auto;
    bottom: -5px;
    transform: rotate(225deg);
  }

  .title {
    display: block;
    margin-bottom: 8px;
    font-size: 12px;
    font-weight: 600;
  }

  .legend {
    display: flex;
    max-height: 200px;
    flex-direction: column;
    gap: 7px;
    margin: 0;
    padding: 0;
    overflow-y: auto;
    list-style: none;
    overscroll-behavior: contain;
  }

  .legend li {
    display: flex;
    min-width: 0;
    align-items: center;
    gap: 6px;
    font-size: 12px;
  }

  .legend-label {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .dot {
    display: inline-block;
    width: 8px;
    height: 8px;
    flex: none;
    border-radius: 50%;
  }

  @keyframes popover-in {
    from {
      opacity: 0;
      transform: translateY(-4px) scale(0.96);
    }

    to {
      opacity: 1;
      transform: translateY(0) scale(1);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .popover {
      animation: none;
    }
  }
</style>
