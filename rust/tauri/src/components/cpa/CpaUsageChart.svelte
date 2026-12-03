<script lang="ts">
  import type { CpaUsagePoint, CpaUsageRange } from "../../lib/types";
  import { untrack } from "svelte";
  import { formatTokens, UsageBarChart } from "../charts";
  import type { UsageBarItem } from "../charts";
  import {
    loadCpaRange,
    saveCpaRange,
    type CpaRange,
  } from "../usage-range";
  import CpaLegendInfo from "./CpaLegendInfo.svelte";
  import CpaPeriodSwitcher from "./CpaPeriodSwitcher.svelte";

  const MODEL_COLORS = [
    "#8b7cf6",
    "#5cdb95",
    "#4d6bfe",
    "#e6a23c",
    "#f06292",
    "#4dd0e1",
    "#ffd54f",
    "#ef5350",
    "#a1887f",
    "#90a4ae",
    "#ba68c8",
    "#aed581",
  ];
  const EMPTY_RANGE: CpaUsageRange = {
    key: "all",
    label: "全部",
    input: 0,
    output: 0,
    total: 0,
    requests: 0,
    channels: [],
    points: [],
  };

  interface Props {
    ranges: CpaUsageRange[];
    providerId: string;
  }

  let { ranges, providerId }: Props = $props();

  let range = $state<CpaRange>(untrack(() => loadCpaRange(providerId)));

  const rangeKey = $derived(range === "all" ? "all" : `${range}d`);
  const active = $derived(
    ranges.find((item) => item.key === rangeKey) ?? EMPTY_RANGE,
  );
  const rangeLabel = $derived(range === "all" ? "全部" : `近 ${range} 天`);
  const modelTotals = $derived.by(() => {
    const totals = new Map<string, number>();
    for (const point of active.points) {
      for (const model of point.models) {
        totals.set(model.model, (totals.get(model.model) ?? 0) + model.total);
      }
    }
    return [...totals.entries()].sort((left, right) => right[1] - left[1]);
  });
  const modelColors = $derived(
    new Map(
      modelTotals.map(([model], index) => [
        model,
        MODEL_COLORS[index % MODEL_COLORS.length],
      ]),
    ),
  );
  const legendModels = $derived(
    modelTotals.map(([model]) => ({ model, color: modelColor(model) })),
  );
  const chartItems = $derived(active.points.map(toChartItem));
  const chartAriaLabel = $derived(
    `最近 ${active.points.length} 个时段的模型 Token 用量柱状图`,
  );

  function selectRange(next: CpaRange) {
    range = next;
    saveCpaRange(providerId, next);
  }

  function modelLabel(model: string): string {
    return model || "未知模型";
  }

  function modelColor(model: string): string {
    return modelColors.get(model) ?? MODEL_COLORS[0];
  }

  function toChartItem(point: CpaUsagePoint): UsageBarItem {
    return {
      key: point.tooltip,
      label: point.tooltip,
      axisLabel: point.label,
      total: point.total,
      segments: point.models.map((model) => ({
        key: model.model,
        label: modelLabel(model.model),
        value: model.total,
        color: modelColor(model.model),
      })),
      footer: `输入 ${formatTokens(point.input)} · 输出 ${formatTokens(point.output)}`,
    };
  }
</script>

<section class="usage-chart" aria-label="CPA Token 用量">
  <header class="head">
    <div class="headline">
      <span class="eyebrow">Tokens · {rangeLabel}</span>
      <strong class="total">{formatTokens(active.total)}</strong>
    </div>
    <div class="actions">
      <CpaLegendInfo models={legendModels} />
      <CpaPeriodSwitcher range={range} onSelect={selectRange} />
    </div>
  </header>

  <div class="meta">
    <span>输入 {formatTokens(active.input)}</span>
    <span>输出 {formatTokens(active.output)}</span>
    <span class="count">{modelTotals.length} 个模型</span>
  </div>

  <UsageBarChart
    items={chartItems}
    mode="timeline"
    height={160}
    formatValue={formatTokens}
    unit="tokens"
    ariaLabel={chartAriaLabel}
    emptyText="暂无模型用量数据"
    accentColor="var(--cpa-chart-accent)"
  />
</section>

<style>
  .usage-chart {
    --cpa-chart-accent: #8b7cf6;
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

  .actions {
    display: flex;
    flex: none;
    align-items: center;
    gap: 6px;
  }

  .headline {
    display: flex;
    min-width: 0;
    flex-direction: column;
    gap: 2px;
  }

  .eyebrow,
  .count,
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
    line-height: 1.1;
  }


  .meta {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 12px;
    margin: 6px 0 8px;
    font-variant-numeric: tabular-nums;
  }

  .meta span {
    display: inline-flex;
    align-items: center;
    white-space: nowrap;
  }

  .count {
    margin-left: auto;
  }
</style>
