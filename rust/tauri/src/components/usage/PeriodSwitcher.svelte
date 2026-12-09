<script lang="ts">
  import type { PeriodRange } from "../usage-range";

  const RANGES: { value: PeriodRange; label: string }[] = [
    { value: 7, label: "7d" },
    { value: 30, label: "30d" },
    { value: "all", label: "全部" },
  ];

  interface Props {
    range: PeriodRange;
    onSelect: (range: PeriodRange) => void;
  }

  let { range, onSelect }: Props = $props();
</script>

<div class="ranges" role="group" aria-label="统计周期">
  {#each RANGES as item (item.value)}
    <button
      type="button"
      class:active={range === item.value}
      aria-pressed={range === item.value}
      onclick={() => onSelect(item.value)}
    >
      {item.label}
    </button>
  {/each}
</div>

<style>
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
</style>