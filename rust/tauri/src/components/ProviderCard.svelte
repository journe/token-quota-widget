<script lang="ts">
  import { Button, Card, Icon, LinearProgress, Menu, MenuItem } from "m3-svelte";
  import iconDelete from "@ktibow/iconset-material-symbols/delete-rounded";
  import iconDown from "@ktibow/iconset-material-symbols/arrow-downward-rounded";
  import iconDrag from "@ktibow/iconset-material-symbols/drag-indicator";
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
    onEdit: () => void;
    onDelete: () => void;
    onMoveUp: () => void;
    onMoveDown: () => void;
    onDragStart: (event: PointerEvent) => void;
  }

  let {
    card,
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

  let menuOpen = $state(false);
  let menuWrap = $state<HTMLDivElement>();

  const percent = $derived(
    card.remainingPercent === null
      ? null
      : Math.min(1, Math.max(0, card.remainingPercent)),
  );
  const platformCardStyle = $derived(
    card.variant === "deepseek-platform"
      ? "border: 1px solid color-mix(in srgb, var(--m3c-primary) 42%, transparent); background: linear-gradient(145deg, color-mix(in srgb, var(--m3c-primary-container) 34%, var(--m3c-surface-container-highest)), var(--m3c-surface-container-highest) 62%);"
      : undefined,
  );

  const quotaWindows = $derived(
    card.quotaWindowRows.filter(
      (row) => !row.label.toLowerCase().includes("mcp"),
    ),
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
  class:dragging
  aria-hidden={dragging}
>
  <Card variant="filled" style={platformCardStyle}>
    <div class="top">
      <span class="dot"></span>
      <div class="identity">
        <h2>{card.name}</h2>
        <p>{card.subtitle}</p>
      </div>
      {#if card.variant === "deepseek-platform"}
        <span class="source-tag">平台</span>
      {/if}
      <span class="badge">{card.badge}</span>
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

    {#if quotaWindows.length === 0}
      <div class="amount" class:error={card.status === "error"}>{card.amount}</div>
    {/if}
    <div class="updated" class:standalone={quotaWindows.length > 0}>{card.updated}</div>
    {#if card.warning}
      <p class="warning" role="status">{card.warning}</p>
    {/if}

    {#if percent !== null && quotaWindows.length === 0}
      <div class="progress">
        <LinearProgress percent={percent * 100} height={4} title="剩余额度" />
      </div>
    {/if}

    {#if quotaWindows.length > 0 || card.usageRows.length > 0}
      <QuotaRows
        quotaWindowRows={quotaWindows}
        usageRows={card.usageRows}
        totalLabel={card.usageTotalLabel}
      />
    {/if}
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

  .updated.standalone {
    margin-top: 8px;
  }
  .warning {
    @apply --m3-body-small;
    margin: 6px 0 0;
    color: var(--app-status-loading);
    line-height: 1.35;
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
