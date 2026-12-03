<script lang="ts">
  import type { Card } from "../../../lib/types";
  import CpaUsageChart from "../../cpa/CpaUsageChart.svelte";
  import CardWarning from "../CardWarning.svelte";

  interface Props {
    card: Card;
  }

  let { card }: Props = $props();
</script>

<CardWarning warning={card.warning} />
<CpaUsageChart ranges={card.cpaUsageRanges} providerId={card.providerId} />