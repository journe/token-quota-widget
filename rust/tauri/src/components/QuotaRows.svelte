<script lang="ts">
  import type { QuotaWindowRow, UsageRow } from "../lib/types";

  let {
    quotaWindowRows,
    usageRows,
  }: {
    quotaWindowRows: QuotaWindowRow[];
    usageRows: UsageRow[];
  } = $props();
</script>

{#if quotaWindowRows.length > 0}
  <div class="table quota">
    <div class="row head">
      <span>额度周期</span>
      <span>已用</span>
      <span>重置时间</span>
    </div>
    {#each quotaWindowRows as row}
      <div class="row">
        <span>{row.label}</span>
        <span>{row.used}</span>
        <span>{row.resetsAt}</span>
      </div>
    {/each}
  </div>
{/if}

{#if usageRows.length > 0}
  <div class="table usage">
    <div class="row head">
      <span>指标</span>
      <span>今日</span>
      <span>累计</span>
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
  .table {
    display: flex;
    flex-direction: column;
    gap: 5px;
    margin-top: 10px;
  }

  .quota .row {
    grid-template-columns: 44% 24% 32%;
  }

  .usage .row {
    grid-template-columns: 40% 30% 30%;
  }

  .row {
    display: grid;
    color: var(--color-text);
    font-size: 11px;
    line-height: 15px;
    font-variant-numeric: tabular-nums;
  }

  .row span:nth-child(2),
  .row span:nth-child(3) {
    text-align: right;
  }

  .head {
    color: var(--color-muted);
  }
</style>