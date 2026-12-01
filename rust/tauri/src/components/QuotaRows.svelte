<script lang="ts">
  import GlassMeter from "./glass-meter/GlassMeter.svelte";
  import type { QuotaWindowRow, UsageRow } from "../lib/types";

  let {
    quotaWindowRows,
    usageRows,
    totalLabel = "累计",
  }: {
    quotaWindowRows: QuotaWindowRow[];
    usageRows: UsageRow[];
    totalLabel?: string;
  } = $props();

  function usedPercent(text: string): number | null {
    const match = text.match(/-?\d+(?:\.\d+)?/);
    return match ? Number(match[0]) : null;
  }

  function remainingPercent(text: string): number | null {
    const used = usedPercent(text);
    if (used === null) {
      return null;
    }
    return Math.min(100, Math.max(0, 100 - used));
  }

  function remainingText(text: string): string {
    const remaining = remainingPercent(text);
    if (remaining === null) {
      return "-";
    }
    return `${trimNumber(remaining)}%`;
  }

  function trimNumber(value: number): string {
    if (Number.isInteger(value)) {
      return String(value);
    }
    return value.toFixed(2).replace(/0+$/, "").replace(/\.$/, "");
  }
</script>

{#if quotaWindowRows.length > 0}
  <div class="quota-meters">
    {#each quotaWindowRows as row (row.label)}
      {@const remaining = remainingPercent(row.used)}
      <div class="quota-meter">
        <div class="quota-head">
          <span class="quota-label">{row.label}</span>
          <span class="quota-reset">{row.resetsAt} 重置</span>
          <strong class="quota-value">剩余 {remainingText(row.used)}</strong>
        </div>
        <GlassMeter
          percent={remaining}
          label={`${row.label}剩余额度`}
          height={22}
          radius={8}
          color="var(--m3c-primary)"
        />
      </div>
    {/each}
  </div>
{/if}

{#if usageRows.length > 0}
  <div class="table usage">
    <div class="row head">
      <span>指标</span>
      <span>今日</span>
      <span>{totalLabel}</span>
    </div>
    {#each usageRows as row}
      <div class="row">
        <span>{row.label}</span>
        <span>{row.today}</span>
        <span>{row.total}</span>
      </div>
    {/each}
  </div>
{/if}

<style>
  .quota-meters {
    display: flex;
    flex-direction: column;
    gap: 10px;
    margin-top: 10px;
  }

  .quota-meter {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .quota-head {
    display: grid;
    grid-template-columns: auto 1fr auto;
    align-items: baseline;
    gap: 8px;
  }

  .quota-label {
    @apply --m3-label-small;
    color: var(--m3c-on-surface);
    font-weight: 600;
  }

  .quota-reset {
    @apply --m3-label-small;
    overflow: hidden;
    color: var(--m3c-on-surface-variant);
    text-align: right;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .quota-value {
    @apply --m3-label-medium;
    color: var(--m3c-on-surface);
    font-variant-numeric: tabular-nums;
    font-weight: 700;
    white-space: nowrap;
  }

  .table {
    display: flex;
    flex-direction: column;
    gap: 2px;
    margin-top: 8px;
  }

  .usage .row {
    grid-template-columns: 40% 30% 30%;
  }

  .quota-meters + .usage {
    padding-top: 8px;
    border-top: 1px solid var(--m3c-outline-variant);
  }

  .row {
    @apply --m3-label-small;
    display: grid;
    color: var(--m3c-on-surface);
    font-variant-numeric: tabular-nums;
    line-height: 1.4;
  }

  .row span:nth-child(2),
  .row span:nth-child(3) {
    text-align: right;
  }

  .head {
    color: var(--m3c-on-surface-variant);
  }
</style>
