<script lang="ts">
  import { Card, Icon } from "m3-svelte";
  import iconDrag from "@ktibow/iconset-material-symbols/drag-indicator";
  import type { Card as CardData } from "../../lib/types";
  import ProviderMenu from "../ProviderMenu.svelte";
  import { cardVariants } from "./registry";

  interface Props {
    card: CardData;
    icon: string | null;
    index: number;
    total: number;
    editable: boolean;
    dragging: boolean;
    onEdit: () => void;
    onDelete: () => void;
    onMoveUp: () => void;
    onMoveDown: () => void;
    onDragStart: (event: PointerEvent) => void;
  }

  let {
    card,
    icon,
    index,
    total,
    editable,
    dragging,
    onEdit,
    onDelete,
    onMoveUp,
    onMoveDown,
    onDragStart,
  }: Props = $props();

  const variant = $derived(cardVariants[card.variant] ?? cardVariants.default);
  const Body = $derived(variant.component);
</script>

<div
  class="card-shell status-{card.status}"
  class:dragging
  aria-hidden={dragging}
>
  <Card variant="filled" style={variant.cardStyle}>
    <div class="top">
      <span class="dot" role="img" aria-label={card.badge} title={card.badge}></span>
      {#if icon}
        <span class="provider-icon" aria-hidden="true">
          <img src={icon} alt="" draggable="false" />
        </span>
      {/if}
      <div class="identity">
        <h2>{card.name}</h2>
        <p>{card.subtitle}</p>
      </div>
      {#if variant.tag}
        <span class="source-tag">{variant.tag}</span>
      {/if}
      {#if total > 1}
        <button
          type="button"
          class="grip"
          title="按住并拖动排序"
          aria-label="按住并拖动排序"
          onpointerdown={onDragStart}
        >
          <Icon icon={iconDrag} size={18} />
        </button>
      {/if}
      <ProviderMenu {editable} {index} {total} {onEdit} {onDelete} {onMoveUp} {onMoveDown} />
    </div>

    <Body {card} />
  </Card>
</div>

<style>
  .card-shell {
    border-radius: var(--m3-shape-medium);
  }

  .card-shell.dragging {
    visibility: hidden;
    pointer-events: none;
  }

  .top {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .dot {
    width: 8px;
    height: 8px;
    flex: none;
    border-radius: 50%;
    background: var(--m3c-on-surface-variant);
  }

  .status-success .dot {
    background: var(--m3c-primary);
  }

  .status-loading .dot {
    background: var(--app-status-loading);
  }

  .status-error .dot {
    background: var(--app-status-error);
  }

  .provider-icon {
    display: grid;
    width: 28px;
    height: 28px;
    flex: none;
    place-items: center;
    overflow: hidden;
    padding: 3px;
    border-radius: var(--m3-shape-small);
    background: var(--m3c-surface-container-highest);
  }

  .provider-icon img {
    display: block;
    width: 100%;
    height: 100%;
    border-radius: calc(var(--m3-shape-small) - 2px);
    object-fit: contain;
  }

  .identity {
    min-width: 0;
    flex: 1;
  }

  h2 {
    @apply --m3-title-medium;
    margin: 0;
    overflow: hidden;
    color: var(--m3c-on-surface);
    font-weight: 600;
    line-height: 1.25;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .identity p {
    @apply --m3-body-small;
    margin: 1px 0 0;
    overflow: hidden;
    color: var(--m3c-on-surface-variant);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .source-tag {
    @apply --m3-label-small;
    flex: none;
    padding: 2px 7px;
    border-radius: var(--m3-shape-full);
    background: color-mix(in srgb, var(--m3c-primary) 20%, transparent);
    color: var(--m3c-primary);
    font-weight: 600;
    line-height: 1.4;
  }

  .grip {
    display: grid;
    width: 26px;
    height: 26px;
    flex: none;
    place-items: center;
    padding: 0;
    border: 0;
    border-radius: var(--m3-shape-full);
    background: transparent;
    color: var(--m3c-on-surface-variant);
    cursor: grab;
    touch-action: none;
    user-select: none;
    transition:
      background-color 120ms ease,
      color 120ms ease;
  }

  .grip:hover {
    background: var(--m3c-surface-container-highest);
    color: var(--m3c-on-surface);
  }

  .grip:active {
    cursor: grabbing;
  }

  .grip:focus-visible {
    outline: 2px solid var(--m3c-primary);
    outline-offset: 1px;
  }
</style>