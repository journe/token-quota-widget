<script lang="ts">
  import { LinearProgress } from "m3-svelte";
  import type { Card } from "../../../lib/types";
  import QuotaRows from "../../QuotaRows.svelte";
  import CardWarning from "../CardWarning.svelte";

  interface Props {
    card: Card;
  }

  let { card }: Props = $props();

  const percent = $derived(
    card.remainingPercent === null
      ? null
      : Math.min(1, Math.max(0, card.remainingPercent)),
  );

  const quotaWindows = $derived(
    card.quotaWindowRows.filter(
      (row) => !row.label.toLowerCase().includes("mcp"),
    ),
  );
</script>

{#if quotaWindows.length === 0}
  <div class="amount" class:error={card.status === "error"}>{card.amount}</div>
{/if}
<div class="updated" class:standalone={quotaWindows.length > 0}>
  {card.updated}
</div>
<CardWarning warning={card.warning} />

{#if percent !== null && quotaWindows.length === 0}
  <div
    class="progress"
    class:loading={card.status === "loading"}
    class:error={card.status === "error"}
  >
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

<style>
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

  .progress {
    margin-top: 8px;
  }

  .progress.loading {
    --m3c-primary: var(--app-status-loading);
  }

  .progress.error {
    --m3c-primary: var(--app-status-error);
  }
</style>