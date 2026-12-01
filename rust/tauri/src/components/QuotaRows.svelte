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
    gap: 2px;
    margin-top: 8px;
  }

  .quota .row {
    grid-template-columns: 44% 24% 32%;
  }

  .usage .row {
    grid-template-columns: 40% 30% 30%;
  }

  .table + .table {
    margin-top: 8px;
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