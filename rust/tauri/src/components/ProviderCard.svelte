<script lang="ts">
  import { Button, Card, Icon, LinearProgress, Menu, MenuItem } from "m3-svelte";
  import iconDelete from "@ktibow/iconset-material-symbols/delete-rounded";
  import iconDown from "@ktibow/iconset-material-symbols/arrow-downward-rounded";
  import iconDrag from "@ktibow/iconset-material-symbols/drag-handle-rounded";
  import iconEdit from "@ktibow/iconset-material-symbols/edit-rounded";
  import iconMore from "@ktibow/iconset-material-symbols/more-vert";
  import iconUp from "@ktibow/iconset-material-symbols/arrow-upward-rounded";
  import type { Card as CardData } from "../lib/types";
  import QuotaRows from "./QuotaRows.svelte";

  interface Props {
    card: CardData;
    index: number;
    total: number;
    editable: boolean;
    dragging: boolean;
    dragOver: boolean;
    onEdit: () => void;
    onDelete: () => void;
    onMoveUp: () => void;
    onMoveDown: () => void;
    onDragStart: (index: number, event: DragEvent) => void;
    onDragOver: (index: number, event: DragEvent) => void;
    onDrop: (index: number) => void;
    onDragEnd: () => void;
  }

  let {
    card,
    index,
    total,
    editable,
    dragging,
    dragOver,
    onEdit,
    onDelete,
    onMoveUp,
    onMoveDown,
    onDragStart,
    onDragOver,
    onDrop,
    onDragEnd,
  }: Props = $props();

  let menuOpen = $state(false);
  let menuWrap = $state<HTMLDivElement>();

  const percent = $derived(
    card.remainingPercent === null
      ? null
      : Math.min(1, Math.max(0, card.remainingPercent)),
  );

  function handleWindowClick(event: MouseEvent) {
    if (menuOpen && menuWrap && !menuWrap.contains(event.target as Node)) {
      menuOpen = false;
    }
  }

  function choose(action: () => void) {
    menuOpen = false;
    action();
  }
</script>

<svelte:window onclick={handleWindowClick} />

<div
  class="card-shell status-{card.status}"
  role="listitem"
  class:dragging
  class:dragOver
  draggable="true"
  ondragstart={(event) => onDragStart(index, event)}
  ondragover={(event) => onDragOver(index, event)}
  ondrop={(event) => {
    event.preventDefault();
    onDrop(index);
  }}
  ondragend={onDragEnd}
>
  <Card variant="filled">
    <div class="top">
      <span class="dot"></span>
      <div class="identity">
        <h2>{card.name}</h2>
        <p>{card.subtitle}</p>
      </div>
      <span class="badge">{card.badge}</span>
      {#if total > 1}
        <span class="grip" title="拖动排序" aria-hidden="true">
          <Icon icon={iconDrag} size={16} />
        </span>
      {/if}
      <div class="menu-wrap" bind:this={menuWrap}>
        <Button
          variant="text"
          size="xs"
          square
          iconType="full"
          onclick={() => (menuOpen = !menuOpen)}
          aria-label="供应商操作"
          aria-haspopup="menu"
          aria-expanded={menuOpen}
          title="供应商操作"
        >
          <Icon icon={iconMore} size={18} />
        </Button>
        {#if menuOpen}
          <div class="menu" role="menu">
            <Menu>
              {#if editable}
                <MenuItem icon={iconEdit} onclick={() => choose(onEdit)}>编辑</MenuItem>
              {/if}
              <MenuItem
                icon={iconUp}
                disabled={index === 0}
                onclick={() => choose(onMoveUp)}
              >
                上移
              </MenuItem>
              <MenuItem
                icon={iconDown}
                disabled={index === total - 1}
                onclick={() => choose(onMoveDown)}
              >
                下移
              </MenuItem>
              <MenuItem icon={iconDelete} onclick={() => choose(onDelete)}>删除</MenuItem>
            </Menu>
          </div>
        {/if}
      </div>
    </div>

    <div class="amount" class:error={card.status === "error"}>{card.amount}</div>
    <div class="updated">{card.updated}</div>

    {#if percent !== null}
      <div class="progress">
        <LinearProgress percent={percent * 100} height={4} title="剩余额度" />
      </div>
    {/if}

    {#if card.quotaWindowRows.length > 0 || card.usageRows.length > 0}
      <QuotaRows quotaWindowRows={card.quotaWindowRows} usageRows={card.usageRows} />
    {/if}
  </Card>
</div>

<style>
  .card-shell {
    border-radius: var(--m3-shape-medium);
    transition:
      opacity var(--m3-easing-fast),
      box-shadow var(--m3-easing-fast);
  }

  .card-shell.dragging {
    opacity: 0.55;
  }

  .card-shell.dragOver {
    box-shadow: 0 0 0 2px var(--m3c-primary);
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

  .badge {
    @apply --m3-label-small;
    flex: none;
    padding: 2px 8px;
    border-radius: var(--m3-shape-full);
    background: var(--m3c-surface-container-high);
    color: var(--m3c-on-surface-variant);
    line-height: 1.4;
  }

  .status-success .badge {
    background: var(--m3c-primary-container);
    color: var(--m3c-on-primary-container);
  }

  .status-loading .badge {
    background: color-mix(in srgb, var(--app-status-loading) 16%, transparent);
    color: var(--app-status-loading);
  }

  .status-error .badge {
    background: var(--m3c-error-container);
    color: var(--m3c-on-error-container);
  }

  .grip {
    display: flex;
    flex: none;
    align-items: center;
    color: var(--m3c-on-surface-variant);
    cursor: grab;
    user-select: none;
  }

  .menu-wrap {
    position: relative;
    flex: none;
  }

  .menu {
    position: absolute;
    top: calc(100% + 2px);
    right: 0;
    z-index: 30;
  }

  .amount {
    @apply --m3-headline-medium;
    margin-top: 6px;
    color: var(--m3c-on-surface);
    font-variant-numeric: tabular-nums;
    font-weight: 600;
    line-height: 1.15;
  }

  .amount.error {
    color: var(--m3c-error);
  }

  .updated {
    @apply --m3-label-small;
    margin-top: 2px;
    color: var(--m3c-on-surface-variant);
  }

  .progress {
    margin-top: 8px;
  }

  .status-loading .progress {
    --m3c-primary: var(--app-status-loading);
  }

  .status-error .progress {
    --m3c-primary: var(--app-status-error);
  }
</style>
