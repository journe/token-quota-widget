<script lang="ts">
  import type { DailyUsage } from "../../lib/types";
  import { untrack } from "svelte";
  import { UsageBarChart } from "../charts";
  import type { UsageBarItem, UsageBarMode } from "../charts";
  import {
    formatMoney,
    formatTokens,
    longDate,
    moneyPrefix,
    shortDate,
  } from "./format";
  import {
    loadUsageRange,
    saveUsageRange,
    type UsageRange,
  } from "./usage-range";

  type Range = UsageRange;

  const RANGES: { value: Range; label: string }[] = [
    { value: 1, label: "1d" },
    { value: 7, label: "7d" },
    { value: 30, label: "30d" },
  ];
  const INPUT_COLOR = "var(--deepseek-chart-input)";
  const OUTPUT_COLOR = "var(--deepseek-chart-output)";

  interface Props {
    data: DailyUsage[];
    currency: string | null;
    amount: string;
    providerId: string;
  }

  let { data, currency, amount, providerId }: Props = $props();

  let range = $state<Range>(untrack(() => loadUsageRange(providerId)));

  const visible = $derived(data.slice(Math.max(0, data.length - range)));
  const totals = $derived(
    visible.reduce(
      (acc, day) => ({
        input: acc.input + day.input,
        output: acc.output + day.output,
        total: acc.total + day.total,
        cost: acc.cost + (day.cost ?? 0),
      }),
      { input: 0, output: 0, total: 0, cost: 0 },
    ),
  );
  const hasCost = $derived(visible.some((day) => day.cost !== null));
  const prefix = $derived(moneyPrefix(currency));
  const rangeLabel = $derived(range === 1 ? "今日" : `近 ${range} 天`);
  const amountText = $derived(balanceLabel(amount, prefix));
  const moneyText = $derived(
    hasCost ? `消费 ${formatMoney(totals.cost, prefix)}` : "消费 --",
  );
  const moneyLine = $derived(
    amountText ? `${amountText} · ${moneyText}` : moneyText,
  );
  const chartMode: UsageBarMode = $derived(range === 1 ? "single" : "timeline");
  const chartItems = $derived.by(() => {
    if (range === 1) {
      const day = visible[visible.length - 1];
      return day && day.total > 0 ? [toChartItem(day)] : [];
    }
    return visible.filter((day) => day.total > 0).map(toChartItem);
  });
  const chartAriaLabel = $derived(
    `最近 ${chartItems.length} 个有数据日的 Token 用量柱状图`,
  );

  function selectRange(next: Range) {
    range = next;
    saveUsageRange(providerId, next);
  }

  function balanceLabel(value: string, symbol: string): string {
    const text = value.trim();
    if (!text || text === "暂无额度数据") {
      return text;
    }
    if ((symbol && text.startsWith(symbol)) || /^[¥$€]/.test(text)) {
      return `余额 ${text}`;
    }
    return text;
  }

  function toChartItem(day: DailyUsage): UsageBarItem {
    return {
      key: day.date,
      label: longDate(day.date),
      axisLabel: shortDate(day.date),
      total: day.total,
      segments: [
        {
          key: "input",
          label: "输入",
          value: day.input,
          color: INPUT_COLOR,
        },
        {
          key: "output",
          label: "输出",
          value: day.output,
          color: OUTPUT_COLOR,
        },
      ],
      footer:
        day.cost === null
          ? "消费 --"
          : `消费 ${formatMoney(day.cost, prefix)}`,
    };
  }
</script>

<section class="usage-chart" aria-label="DeepSeek Token 用量">
  <header class="head">
    <div class="headline">
      <span class="eyebrow">Tokens · {rangeLabel}</span>
      <strong class="total">{formatTokens(totals.total)}</strong>
    </div>
    <div class="ranges" role="group" aria-label="统计周期">
      {#each RANGES as item (item.value)}
        <button
          type="button"
          class:active={range === item.value}
          aria-pressed={range === item.value}
          onclick={() => selectRange(item.value)}
        >
          {item.label}
        </button>
      {/each}
    </div>
  </header>

  <div class="meta">
    <span class="cost">{moneyLine}</span>
    <span class="legend">
      <span><i class="swatch input"></i>输入 {formatTokens(totals.input)}</span>
      <span><i class="swatch output"></i>输出 {formatTokens(totals.output)}</span>
    </span>
  </div>

  <UsageBarChart
    items={chartItems}
    mode={chartMode}
    formatValue={formatTokens}
    unit="tokens"
    ariaLabel={chartAriaLabel}
    emptyText="暂无 Token 用量数据"
    accentColor="var(--deepseek-chart-output)"
  />
</section>

<style>
  .usage-chart {
    --deepseek-chart-input: #4d6bfe;
    --deepseek-chart-output: var(--m3c-primary, #5cdb95);
    margin-top: 10px;
    padding-top: 10px;
    border-top: 1px solid var(--m3c-outline-variant);
  }

  .head {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: 8px;
  }

  .headline {
    min-width: 0;
  }

  .eyebrow {
    @apply --m3-label-small;
    color: var(--m3c-on-surface-variant);
  }

  .total {
    display: block;
    margin-top: 2px;
    color: var(--m3c-on-surface);
    font-size: 28px;
    font-variant-numeric: tabular-nums;
    font-weight: 650;
    letter-spacing: -0.5px;
    line-height: 1.1;
  }

  .ranges {
    display: flex;
    flex: none;
    gap: 2px;
    padding: 2px;
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--m3-shape-full);
    background: var(--m3c-surface-container-high);
  }

  .ranges button {
    min-width: 30px;
    height: 24px;
    padding: 0 7px;
    border: 0;
    border-radius: var(--m3-shape-full);
    background: transparent;
    color: var(--m3c-on-surface-variant);
    cursor: pointer;
    font-family: inherit;
    font-size: 10px;
    font-weight: 600;
    line-height: 1;
    transition:
      background-color 140ms ease,
      color 140ms ease;
  }

  .ranges button:hover {
    background: var(--m3c-surface-container-highest);
    color: var(--m3c-on-surface);
  }

  .ranges button.active {
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
  }

  .ranges button:focus-visible {
    outline: 2px solid var(--m3c-primary);
    outline-offset: 1px;
  }

  .meta {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 6px 10px;
    margin: 6px 0 8px;
  }

  .cost {
    @apply --m3-label-small;
    color: var(--m3c-on-surface);
    font-variant-numeric: tabular-nums;
    font-weight: 600;
  }

  .legend {
    @apply --m3-label-small;
    display: flex;
    gap: 8px;
    color: var(--m3c-on-surface-variant);
    font-variant-numeric: tabular-nums;
  }

  .legend span {
    display: inline-flex;
    align-items: center;
    gap: 3px;
    white-space: nowrap;
  }

  .swatch {
    display: inline-block;
    width: 7px;
    height: 7px;
    border-radius: 2px;
  }

  .swatch.input {
    background: var(--deepseek-chart-input);
  }

  .swatch.output {
    background: var(--deepseek-chart-output);
  }
</style>
