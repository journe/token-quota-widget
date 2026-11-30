<script lang="ts">
  import type { Card } from "../lib/types";
  import QuotaRows from "./QuotaRows.svelte";

  let { card }: { card: Card } = $props();

  const percent = $derived(
    card.remainingPercent === null
      ? null
      : Math.min(1, Math.max(0, card.remainingPercent)),
  );
</script>

<article class="card status-{card.status}">
  <div class="top">
    <span class="dot"></span>
    <div class="identity">
      <h2>{card.name}</h2>
      <p>{card.subtitle}</p>
    </div>
    <span class="badge">{card.badge}</span>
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

<style>
  .card {
    padding: var(--space-card);
    border: 1px solid var(--color-border);
    border-radius: var(--radius-card);
    background: var(--color-card);
  }

  .top {
    display: flex;
    align-items: center;
    gap: 9px;
  }

  .dot {
    width: 8px;
    height: 8px;
    flex: none;
    border-radius: 50%;
    background: var(--color-muted);
  }

  .status-success .dot {
    background: var(--color-green);
  }

  .status-loading .dot {
    background: var(--color-amber);
  }

  .status-error .dot {
    background: var(--color-red);
  }

  .identity {
    min-width: 0;
    flex: 1;
  }

  h2 {
    margin: 0;
    overflow: hidden;
    color: var(--color-text);
    font-size: 16px;
    font-weight: 700;
    line-height: 1.25;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  p {
    margin: 2px 0 0;
    overflow: hidden;
    color: var(--color-muted);
    font-size: 11px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .badge {
    flex: none;
    padding: 3px 8px;
    border-radius: var(--radius-badge);
    background: color-mix(in srgb, var(--color-muted) 14%, transparent);
    color: var(--color-muted);
    font-size: 11px;
    line-height: 1.2;
  }

  .status-success .badge {
    background: color-mix(in srgb, var(--color-green) 14%, transparent);
    color: var(--color-green);
  }

  .status-loading .badge {
    background: color-mix(in srgb, var(--color-amber) 14%, transparent);
    color: var(--color-amber);
  }

  .status-error .badge {
    background: color-mix(in srgb, var(--color-red) 14%, transparent);
    color: var(--color-red);
  }

  .amount {
    margin-top: 10px;
    color: var(--color-text);
    font-size: 26px;
    font-weight: 700;
    line-height: 1.2;
    font-variant-numeric: tabular-nums;
  }

  .amount.error {
    color: var(--color-red);
  }

  .updated {
    margin-top: 2px;
    color: var(--color-muted);
    font-size: 11px;
  }

  .progress {
    height: var(--progress-height);
    margin-top: 10px;
    overflow: hidden;
    border-radius: 2px;
    background: var(--color-track);
  }

  .progress span {
    display: block;
    height: 100%;
    border-radius: 2px;
    background: var(--color-green);
  }

  .status-loading .progress span {
    background: var(--color-amber);
  }

  .status-error .progress span {
    background: var(--color-red);
  }
</style>