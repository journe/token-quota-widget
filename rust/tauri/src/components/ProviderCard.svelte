<script lang="ts">
  import type { Card } from "../lib/types";
  import QuotaRows from "./QuotaRows.svelte";

  interface Props {
    card: Card;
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

<article
  class="card provider-card status-{card.status}"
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
  <div class="top">
    <span class="dot"></span>
    <div class="identity">
      <h2>{card.name}</h2>
      <p>{card.subtitle}</p>
    </div>
    <span class="badge">{card.badge}</span>
    {#if total > 1}
      <span class="grip" title="拖动排序" aria-hidden="true">⠿</span>
    {/if}
    <div class="menu-wrap" bind:this={menuWrap}>
      <button
        class="menu-button"
        type="button"
        aria-label="供应商操作"
        aria-haspopup="menu"
        aria-expanded={menuOpen}
        onclick={() => (menuOpen = !menuOpen)}
      >
        ⋯
      </button>
      {#if menuOpen}
        <div class="menu" role="menu">
          {#if editable}
            <button type="button" role="menuitem" onclick={() => choose(onEdit)}>编辑</button>
          {/if}
          <button
            type="button"
            role="menuitem"
            disabled={index === 0}
            onclick={() => choose(onMoveUp)}
          >
            上移
          </button>
          <button
            type="button"
            role="menuitem"
            disabled={index === total - 1}
            onclick={() => choose(onMoveDown)}
          >
            下移
          </button>
          <button class="danger" type="button" role="menuitem" onclick={() => choose(onDelete)}>
            删除
          </button>
        </div>
      {/if}
    </div>
  </div>

  <div class="amount" class:error={card.status === "error"}>{card.amount}</div>
  <div class="updated">{card.updated}</div>

  {#if percent !== null}
    <div class="progress">
      <span style="width: {percent * 100}%"></span>
    </div>
  {/if}

  {#if card.quotaWindowRows.length > 0 || card.usageRows.length > 0}
    <QuotaRows quotaWindowRows={card.quotaWindowRows} usageRows={card.usageRows} />
  {/if}
</article>
