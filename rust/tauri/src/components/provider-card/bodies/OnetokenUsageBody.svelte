<script lang="ts">
  import { LinearProgress } from "m3-svelte";
  import { untrack } from "svelte";
  import type { Card, DailyUsage } from "../../../lib/types";
  import { formatTokens, UsageBarChart } from "../../charts";
  import type { UsageBarItem } from "../../charts";
  import PeriodSwitcher from "../../usage/PeriodSwitcher.svelte";
  import {
    formatMoney,
    longDate,
    moneyPrefix,
    shortDate,
  } from "../../deepseek/format";
  import {
    loadOneTokenRange,
    saveOneTokenRange,
    type OneTokenRange,
  } from "../../usage-range";
  import CardWarning from "../CardWarning.svelte";
  import DefaultCardBody from "./DefaultCardBody.svelte";

  const INPUT_COLOR = "var(--onetoken-chart-input)";
  const OUTPUT_COLOR = "var(--onetoken-chart-output)";
  const CACHE_COLOR = "var(--onetoken-chart-cache)";

  interface Props {
    card: Card;
  }

  let { card }: Props = $props();

  let range = $state<OneTokenRange>(
    untrack(() => loadOneTokenRange(card.providerId)),
  );

  const percent = $derived(
    card.remainingPercent === null
      ? null
      : Math.min(1, Math.max(0, card.remainingPercent)),
  );
  const visible = $derived(
    range === "all"
      ? card.dailyUsage
      : card.dailyUsage.slice(Math.max(0, card.dailyUsage.length - range)),
  );
  const totals = $derived.by(() =>
    visible.reduce(
      (acc, day) => ({
        input: acc.input + day.input,
        output: acc.output + day.output,
        cache: acc.cache + Math.max(0, day.total - day.input - day.output),
        total: acc.total + day.total,
      }),
      { input: 0, output: 0, cache: 0, total: 0 },
    ),
  );
  const costRow = $derived(
    card.usageRows.find((row) => row.label === "实际消费"),
  );
  const requestRow = $derived(
    card.usageRows.find((row) => row.label === "请求数"),
  );
  const rangeLabel = $derived(range === "all" ? "全部" : `近 ${range} 天`);
  const chartItems = $derived(
    visible.filter((day) => day.total > 0).map(toChartItem),
  );
  const chartAriaLabel = $derived(
    `最近 ${chartItems.length} 个有数据日的 Token 用量柱状图`,
  );

  function selectRange(next: OneTokenRange) {
    range = next;
    saveOneTokenRange(card.providerId, next);
  }

  function toChartItem(day: DailyUsage): UsageBarItem {
    const cache = Math.max(0, day.total - day.input - day.output);
    const segments = [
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
    ];
    if (cache > 0) {
      segments.push({
        key: "cache",
        label: "缓存",
        value: cache,
        color: CACHE_COLOR,
      });
    }
    return {
      key: day.date,
      label: longDate(day.date),
      axisLabel: shortDate(day.date),
      total: day.total,
      segments,
      footer:
        day.cost === null
          ? "消费 --"
          : `消费 ${formatMoney(day.cost, moneyPrefix(card.currency))}`,
    };
  }
</script>

{#if card.dailyUsage.length === 0 && card.status !== "success"}
  <DefaultCardBody {card} />
{:else}
  <CardWarning warning={card.warning} />
  <section class="usage-chart" aria-label="OneToken 余额与 Token 用量">
    <header class="head">
      <div class="headline">
        <span class="eyebrow">余额</span>
        <strong class="total" class:error={card.status === "error"}>
          {card.amount}
        </strong>
        {#if percent !== null}
          <div
            class="progress"
            class:loading={card.status === "loading"}
            class:error={card.status === "error"}
          >
            <LinearProgress percent={percent * 100} height={4} title="剩余额度" />
          </div>
        {/if}
      </div>
      <div class="actions">
        {#if card.dailyUsage.length > 0}
          <PeriodSwitcher {range} onSelect={selectRange} />
        {/if}
      </div>
    </header>

    <div class="meta">
      {#if costRow}
        <span>今日 {costRow.today}</span>
        <span>{card.usageTotalLabel} {costRow.total}</span>
      {/if}
      {#if requestRow}
        <span title="今日 / 累计请求数">
          请求 {requestRow.today} / {requestRow.total}
        </span>
      {/if}
      {#if card.dailyUsage.length > 0}
        <span class="range-total">
          {rangeLabel} {formatTokens(totals.total)}
        </span>
      {/if}
    </div>

    {#if chartItems.length > 0}
      <div class="legend">
        <span><i class="swatch input"></i>输入 {formatTokens(totals.input)}</span>
        <span><i class="swatch output"></i>输出 {formatTokens(totals.output)}</span>
        <span><i class="swatch cache"></i>缓存 {formatTokens(totals.cache)}</span>
      </div>
    {/if}

    <UsageBarChart
      items={chartItems}
      mode="timeline"
      height={card.dailyUsage.length === 0 ? 96 : 150}
      formatValue={formatTokens}
      unit="tokens"
      ariaLabel={chartAriaLabel}
      emptyText={card.dailyUsage.length === 0 ? "刷新后显示每日用量" : "暂无 Token 用量数据"}
      accentColor="var(--onetoken-chart-cache)"
    />
  </section>
{/if}

<style>
  .usage-chart {
    --onetoken-chart-input: #4d6bfe;
    --onetoken-chart-output: var(--m3c-primary, #5cdb95);
    --onetoken-chart-cache: #8b7cf6;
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
    display: flex;
    min-width: 0;
    flex: 1;
    flex-direction: column;
    gap: 2px;
  }

  .actions {
    display: flex;
    flex: none;
    align-items: center;
  }

  .eyebrow,
  .meta {
    @apply --m3-label-small;
    color: var(--m3c-on-surface-variant);
  }

  .total {
    color: var(--m3c-on-surface);
    font-size: 1.35rem;
    font-variant-numeric: tabular-nums;
    font-weight: 600;
    letter-spacing: -0.01em;
    line-height: 1.15;
    overflow-wrap: anywhere;
  }

  .total.error {
    color: var(--m3c-error);
    font-size: 0.95rem;
    line-height: 1.3;
  }

  .progress {
    margin-top: 4px;
  }

  .progress.loading {
    --m3c-primary: var(--app-status-loading);
  }

  .progress.error {
    --m3c-primary: var(--app-status-error);
  }

  .meta {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 12px;
    margin: 6px 0 8px;
    font-variant-numeric: tabular-nums;
  }

  .meta span {
    display: inline-flex;
    align-items: center;
    white-space: nowrap;
  }

  .range-total {
    margin-left: auto;
    color: var(--m3c-on-surface);
    font-weight: 600;
  }

  .legend {
    @apply --m3-label-small;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 10px;
    margin-bottom: 8px;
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
    background: var(--onetoken-chart-input);
  }

  .swatch.output {
    background: var(--onetoken-chart-output);
  }

  .swatch.cache {
    background: var(--onetoken-chart-cache);
  }
</style>