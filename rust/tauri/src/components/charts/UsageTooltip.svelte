<script lang="ts">
  import MarqueeText from "./MarqueeText.svelte";
  import type { UsageBarItem } from "./types";

  const MAX_MODELS = 5;

  interface Props {
    item: UsageBarItem;
    side: "left" | "right";
    left: number;
    unit: string;
    formatValue: (value: number) => string;
  }

  let { item, side, left, unit, formatValue }: Props = $props();

  const segments = $derived(
    [...item.segments]
      .filter((segment) => segment.value > 0)
      .sort((left, right) => right.value - left.value),
  );
  const visibleSegments = $derived(segments.slice(0, MAX_MODELS));
  const hiddenCount = $derived(segments.length - visibleSegments.length);
  const style = $derived(
    side === "right"
      ? `left: calc(${left}% + 18px)`
      : `left: calc(${left}% - 18px)`,
  );
</script>

<div
  class="tooltip"
  class:side-left={side === "left"}
  class:side-right={side === "right"}
  style={style}
>
  <span class="tooltip-date">{item.label}</span>
  <strong class="tooltip-total">
    {formatValue(item.total)}{unit ? ` ${unit}` : ""}
  </strong>
  {#each visibleSegments as segment (segment.key)}
    <span class="tooltip-row">
      <i class="swatch" style={`background: ${segment.color}`}></i>
      <MarqueeText text={segment.label} />
      <b>{formatValue(segment.value)}</b>
    </span>
  {/each}
  {#if hiddenCount > 0}
    <span class="tooltip-more">还有 {hiddenCount} 个模型未显示</span>
  {/if}
  {#if item.footer}
    <span class="tooltip-cost">{item.footer}</span>
  {/if}
</div>

<style>
  .tooltip {
    position: absolute;
    z-index: 3;
    top: 2px;
    display: flex;
    width: 160px;
    max-width: calc(100vw - 32px);
    box-sizing: border-box;
    flex-direction: column;
    gap: 3px;
    padding: 7px 9px;
    border: 1px solid var(--ubc-outline);
    border-radius: 8px;
    background: var(--ubc-tooltip-bg);
    box-shadow: 0 8px 24px rgb(0 0 0 / 45%);
    color: var(--ubc-text);
    overflow: hidden;
    pointer-events: none;
  }

  .tooltip.side-right {
    transform: none;
  }

  .tooltip.side-left {
    transform: translateX(-100%);
  }

  .tooltip-date,
  .tooltip-cost,
  .tooltip-more,
  .tooltip-row {
    font-size: var(--ubc-font-small);
    font-weight: 500;
    letter-spacing: 0.04em;
    line-height: 16px;
  }

  .tooltip-date,
  .tooltip-cost,
  .tooltip-more {
    color: var(--ubc-muted);
  }

  .tooltip-date,
  .tooltip-cost {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .tooltip-total {
    font-size: var(--ubc-font-large);
    font-weight: 500;
    font-variant-numeric: tabular-nums;
    letter-spacing: 0.01em;
    line-height: 20px;
    white-space: nowrap;
  }

  .tooltip-row {
    display: flex;
    min-width: 0;
    align-items: center;
    gap: 4px;
    color: var(--ubc-muted);
  }

  .tooltip-row b {
    flex: none;
    margin-left: auto;
    color: var(--ubc-text);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  .swatch {
    display: inline-block;
    width: 7px;
    height: 7px;
    flex: none;
    border-radius: 2px;
  }
</style>
