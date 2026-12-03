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
  <CardWarning warning={card.warning} />
  <DeepSeekUsageChart
    data={card.dailyUsage}
    currency={card.currency}
    amount={card.amount}
    providerId={card.providerId}
  />
{:else}
  <DefaultCardBody {card} />
{/if}
