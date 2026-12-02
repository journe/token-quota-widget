<script lang="ts">
  import type { Card } from "../../../lib/types";
  import DeepSeekUsageChart from "../../deepseek/DeepSeekUsageChart.svelte";
  import CardWarning from "../CardWarning.svelte";
  import DefaultCardBody from "./DefaultCardBody.svelte";

  interface Props {
    card: Card;
  }

  let { card }: Props = $props();

  const hasDailyUsage = $derived(card.dailyUsage.length > 0);
</script>

{#if hasDailyUsage}
  <div class="updated">{card.updated}</div>
  <CardWarning warning={card.warning} />
  <DeepSeekUsageChart
    data={card.dailyUsage}
    currency={card.currency}
    amount={card.amount}
  />
{:else}
  <DefaultCardBody {card} />
{/if}

<style>
  .updated {
    @apply --m3-label-small;
    margin-top: 8px;
    color: var(--m3c-on-surface-variant);
  }
</style>