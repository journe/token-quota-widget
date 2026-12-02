<script lang="ts">
  import "./UsageBars.css";
  import type { DailyUsage } from "../../lib/types";
  import {
    formatMoney,
    formatTokens,
    longDate,
    moneyPrefix,
    shortDate,
  } from "./format";

  interface Props {
    data: DailyUsage[];
    range: 1 | 7 | 30;
    currency: string | null;
  }

  let { data, range, currency }: Props = $props();

  let hovered = $state<number | null>(null);

  const visible = $derived(data.slice(Math.max(0, data.length - range)));
  const points = $derived(visible.filter((day) => day.total > 0));
  const isSingle = $derived(range === 1);
  const singleDay = $derived(visible[visible.length - 1] ?? null);
  const maxDaily = $derived(Math.max(1, ...points.map((day) => day.total)));
  const maxSingle = $derived(
    Math.max(1, ...visible.flatMap((day) => [day.input, day.output])),
  );
  const prefix = $derived(moneyPrefix(currency));
  const hoveredDay = $derived(
    hovered === null ? null : (points[hovered] ?? null),
  );
  const hoveredLeft = $derived(
    hovered === null || points.length === 0
      ? 50
      : ((hovered + 0.5) / points.length) * 100,
  );
  const labelIndices = $derived.by(() => {
    const count = points.length;
    if (count <= 7) {
      return points.map((_, index) => index);
    }
    const indices = new Set<number>();
    for (let step = 0; step < 5; step++) {
      indices.add(Math.round((step * (count - 1)) / 4));
    }
    return [...indices];
  });

  function heightPercent(value: number, max: number): string {
    if (!Number.isFinite(value) || value <= 0) {
      return "0%";
    }
    return `${Math.max(2, (value / max) * 100)}%`;
  }

  function segmentPercent(value: number, total: number): string {
    return total > 0 ? `${(value / total) * 100}%` : "0%";
  }

  function costText(day: DailyUsage): string {
    return day.cost === null
      ? "消费 --"
      : `消费 ${formatMoney(day.cost, prefix)}`;
  }
</script>

<div class="usage-bars">
{#if isSingle && singleDay && singleDay.total > 0}
  <div class="single">
    <div class="single-bars">
      <div class="single-item">
        <div class="single-track">
          {#if singleDay.input > 0}
            <span
              class="single-fill input"
              style={`height: ${heightPercent(singleDay.input, maxSingle)}`}
            ></span>
          {/if}
        </div>
        <span class="single-label">输入</span>
        <strong class="single-value">{formatTokens(singleDay.input)}</strong>
      </div>
      <div class="single-item">
        <div class="single-track">
          {#if singleDay.output > 0}
            <span
              class="single-fill output"
              style={`height: ${heightPercent(singleDay.output, maxSingle)}`}
            ></span>
          {/if}
        </div>
        <span class="single-label">输出</span>
        <strong class="single-value">{formatTokens(singleDay.output)}</strong>
      </div>
    </div>
    <span class="single-date">{longDate(singleDay.date)}</span>
  </div>
{:else if points.length > 0}
  <div class="plot-wrap">
    <div
      class="plot"
      role="group"
      aria-label={`最近 ${points.length} 个有数据日的 Token 用量柱状图`}
      onmouseleave={() => (hovered = null)}
    >
      <div class="grid" aria-hidden="true"></div>
      {#each points as day, index (day.date)}
        <div
          class="day"
          class:active={hovered === index}
          role="img"
          aria-label={`${longDate(day.date)}，输入 ${formatTokens(day.input)}，输出 ${formatTokens(day.output)}，${costText(day)}`}
          onmouseenter={() => (hovered = index)}
        >
          <div class="track" aria-hidden="true">
            {#if day.total > 0}
              <span
                class="bar"
                style={`height: ${heightPercent(day.total, maxDaily)}`}
              >
                <span
                  class="seg output"
                  style={`height: ${segmentPercent(day.output, day.total)}`}
                ></span>
                <span
                  class="seg input"
                  style={`height: ${segmentPercent(day.input, day.total)}`}
                ></span>
              </span>
            {/if}
          </div>
        </div>
      {/each}
      {#if hoveredDay}
        <div
          class="tooltip"
          style={`left: clamp(58px, ${hoveredLeft}%, calc(100% - 58px))`}
        >
          <span class="tooltip-date">{longDate(hoveredDay.date)}</span>
          <strong class="tooltip-total">
            {formatTokens(hoveredDay.total)} tokens
          </strong>
          <span class="tooltip-row">
            <i class="swatch input"></i>输入
            <b>{formatTokens(hoveredDay.input)}</b>
          </span>
          <span class="tooltip-row">
            <i class="swatch output"></i>输出
            <b>{formatTokens(hoveredDay.output)}</b>
          </span>
          <span class="tooltip-cost">{costText(hoveredDay)}</span>
        </div>
      {/if}
    </div>
    <div class="axis" aria-hidden="true">
      {#each points as day, index (day.date)}
        {#if labelIndices.includes(index)}
          <span
            class="axis-label"
            class:first={index === 0}
            class:last={index === points.length - 1}
            style={`left: ${((index + 0.5) / points.length) * 100}%`}
          >
            {shortDate(day.date)}
          </span>
        {/if}
      {/each}
    </div>
  </div>
{:else}
  <p class="empty">暂无 Token 用量数据</p>
{/if}
</div>
