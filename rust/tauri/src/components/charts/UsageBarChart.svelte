<script lang="ts">
  import "./UsageBarChart.css";
  import "./UsageBarChart.effects.css";
  import {
    buildParticleMap,
    particleStyle,
    particlesFor,
  } from "./particles";
  import type { UsageBarItem, UsageBarMode } from "./types";

  interface Props {
    items: UsageBarItem[];
    mode?: UsageBarMode;
    height?: number;
    formatValue?: (value: number) => string;
    unit?: string;
    emptyText?: string;
    ariaLabel?: string;
    accentColor?: string;
  }

  let {
    items,
    mode = "timeline",
    height = 128,
    formatValue = (value) => String(Math.round(value)),
    unit = "",
    emptyText = "暂无数据",
    ariaLabel = "用量柱状图",
    accentColor = "var(--m3c-primary, #5cdb95)",
  }: Props = $props();

  let hovered = $state<number | null>(null);

  const singleItem = $derived(items[items.length - 1] ?? null);
  const singleSegments = $derived(
    singleItem ? singleItem.segments.filter((segment) => segment.value > 0) : [],
  );
  const maxTotal = $derived(Math.max(1, ...items.map((item) => item.total)));
  const maxSegment = $derived(
    Math.max(
      1,
      ...items.flatMap((item) => item.segments.map((segment) => segment.value)),
    ),
  );
  const particleMap = $derived(buildParticleMap(items, maxTotal));
  const hoveredItem = $derived(
    hovered === null ? null : (items[hovered] ?? null),
  );
  const hoveredLeft = $derived(
    hovered === null || items.length === 0
      ? 50
      : ((hovered + 0.5) / items.length) * 100,
  );
  const hoveredSide = $derived(hoveredLeft <= 50 ? "right" : "left");
  const tooltipStyle = $derived(
    hoveredSide === "right"
      ? `left: calc(${hoveredLeft}% + 18px)`
      : `left: calc(${hoveredLeft}% - 18px)`,
  );
  const chartStyle = $derived(
    `--ubc-height: ${height}px; --ubc-accent: ${accentColor};`,
  );
  const labelIndices = $derived.by(() => {
    const count = items.length;
    if (count <= 7) {
      return items.map((_, index) => index);
    }
    const indices = new Set<number>();
    for (let step = 0; step < 5; step++) {
      indices.add(Math.round((step * (count - 1)) / 4));
    }
    return [...indices];
  });
  const singleAria = $derived(
    singleItem
      ? [
          singleItem.label,
          ...singleSegments.map(
            (segment) => `${segment.label} ${formatValue(segment.value)}`,
          ),
          singleItem.footer,
        ]
          .filter(Boolean)
          .join("，")
      : emptyText,
  );

  function heightPercent(value: number, max: number): string {
    if (!Number.isFinite(value) || value <= 0) {
      return "0%";
    }
    return `${Math.max(2, (value / max) * 100)}%`;
  }

  function segmentPercent(value: number, total: number): string {
    return total > 0 ? `${(value / total) * 100}%` : "0%";
  }

  function itemGlow(item: UsageBarItem): string {
    let dominant = item.segments[0];
    for (const segment of item.segments) {
      if (segment.value > (dominant?.value ?? 0)) {
        dominant = segment;
      }
    }
    return dominant?.color ?? accentColor;
  }

  function itemAria(item: UsageBarItem): string {
    return [
      item.label,
      ...item.segments.map(
        (segment) => `${segment.label} ${formatValue(segment.value)}`,
      ),
      item.footer,
    ]
      .filter(Boolean)
      .join("，");
  }

  function axisLabel(item: UsageBarItem): string {
    return item.axisLabel ?? item.label;
  }
</script>

<div class="usage-bar-chart" style={chartStyle}>
{#if mode === "single"}
  {#if singleItem && singleSegments.length > 0}
    <div class="single" role="img" aria-label={singleAria}>
      <div class="single-bars">
        {#each singleSegments as segment (segment.key)}
          <div
            class="single-item"
            style={`--ubc-item-glow: ${segment.color}`}
          >
            <div class="single-track">
              <span
                class="single-fill fill"
                style={`height: ${heightPercent(segment.value, maxSegment)}; --segment-color: ${segment.color}`}
                data-segment={segment.key}
              >
                <span class="particles" aria-hidden="true">
                  {#each particlesFor(particleMap, singleItem, segment) as particle}
                    <i class="particle" style={particleStyle(particle)}></i>
                  {/each}
                </span>
              </span>
            </div>
            <span class="single-label">{segment.label}</span>
            <strong class="single-value">
              {formatValue(segment.value)}
            </strong>
          </div>
        {/each}
      </div>
    </div>
  {:else}
    <p class="empty">{emptyText}</p>
  {/if}
{:else if items.length > 0}
  <div class="plot-wrap">
    <div
      class="plot"
      role="group"
      aria-label={ariaLabel}
      onmouseleave={() => (hovered = null)}
    >
      <div class="grid" aria-hidden="true"></div>
      {#each items as item, index (item.key)}
        <div
          class="day"
          class:active={hovered === index}
          role="img"
          aria-label={itemAria(item)}
          style={`--ubc-item-glow: ${itemGlow(item)}`}
          onmouseenter={() => (hovered = index)}
        >
          <div class="track" aria-hidden="true">
            {#if item.total > 0}
              <span
                class="bar"
                style={`height: ${heightPercent(item.total, maxTotal)}`}
              >
                {#each item.segments as segment (segment.key)}
                  {#if segment.value > 0}
                    <span
                      class="seg fill"
                      style={`height: ${segmentPercent(segment.value, item.total)}; --segment-color: ${segment.color}`}
                      data-segment={segment.key}
                    >
                      <span class="particles" aria-hidden="true">
                        {#each particlesFor(particleMap, item, segment) as particle}
                          <i
                            class="particle"
                            style={particleStyle(particle)}
                          ></i>
                        {/each}
                      </span>
                    </span>
                  {/if}
                {/each}
              </span>
            {/if}
          </div>
        </div>
      {/each}
      {#if hoveredItem}
        <div
          class="tooltip"
          class:side-left={hoveredSide === "left"}
          class:side-right={hoveredSide === "right"}
          style={tooltipStyle}
        >
          <span class="tooltip-date">{hoveredItem.label}</span>
          <strong class="tooltip-total">
            {formatValue(hoveredItem.total)}{unit ? ` ${unit}` : ""}
          </strong>
          {#each hoveredItem.segments as segment (segment.key)}
            <span class="tooltip-row">
              <i class="swatch" style={`background: ${segment.color}`}></i>
              {segment.label}
              <b>{formatValue(segment.value)}</b>
            </span>
          {/each}
          {#if hoveredItem.footer}
            <span class="tooltip-cost">{hoveredItem.footer}</span>
          {/if}
        </div>
      {/if}
    </div>
    <div class="axis" aria-hidden="true">
      {#each items as item, index (item.key)}
        {#if labelIndices.includes(index)}
          <span
            class="axis-label"
            class:first={index === 0}
            class:last={index === items.length - 1}
            style={`left: ${((index + 0.5) / items.length) * 100}%`}
          >
            {axisLabel(item)}
          </span>
        {/if}
      {/each}
    </div>
  </div>
{:else}
  <p class="empty">{emptyText}</p>
{/if}
</div>
