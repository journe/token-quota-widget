<script lang="ts">
  import type { Snippet } from "svelte";
  import { slide } from "svelte/transition";
  import { Icon } from "m3-svelte";
  import iconExpand from "@ktibow/iconset-material-symbols/expand-more-rounded";
  import type { Template } from "../../lib/types";
  import type { TemplateVisual } from "../../lib/vendor-templates";

  interface Props {
    template: Template;
    visual: TemplateVisual;
    expanded: boolean;
    compact: boolean;
    selected: boolean;
    badge: string;
    tone: "configured" | "recommended" | "available";
    disabled: boolean;
    collapsible?: boolean;
    ontoggle: () => void;
    children: Snippet;
  }

  let {
    template,
    visual,
    expanded,
    compact,
    selected,
    badge,
    tone,
    disabled,
    collapsible = true,
    ontoggle,
    children,
  }: Props = $props();

  const panelId = $derived(`template-panel-${template.key}`);
</script>

{#snippet headContent()}
  <span class="icon-tile" aria-hidden="true">
    <img src={visual.image} alt="" draggable="false" />
  </span>
  {#if !compact}
    <span class="text">
      <strong>{template.label}</strong>
      <small>{visual.description}</small>
      <span class="badge {tone}">{badge}</span>
    </span>
    <span class="chevron" aria-hidden="true">
      <Icon icon={iconExpand} size={20} />
    </span>
  {/if}
{/snippet}

<div
  class="card"
  class:static={!collapsible}
  class:expanded
  class:selected
  class:compact
  style={`--accent: ${visual.accent}`}
>
  {#if collapsible}
    <button
      type="button"
      class="head"
      aria-expanded={expanded}
      aria-controls={expanded ? panelId : undefined}
      aria-label={compact ? `${template.label}，点击展开` : undefined}
      title={compact ? template.label : undefined}
      onclick={ontoggle}
      {disabled}
    >
      {@render headContent()}
    </button>
  {:else}
    <div class="head static">
      {@render headContent()}
    </div>
  {/if}

  {#if expanded}
    <div class="panel" id={panelId} transition:slide={{ duration: 180 }}>
      {@render children()}
    </div>
  {/if}
</div>

<style>
  .card {
    overflow: hidden;
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--m3-shape-large);
    background: var(--m3c-surface-container-low);
    transition:
      border-radius 160ms ease,
      border-color 160ms ease,
      background-color 160ms ease,
      box-shadow 160ms ease;
  }

  .card:hover {
    border-color: color-mix(in srgb, var(--accent) 38%, var(--m3c-outline-variant));
    background: var(--m3c-surface-container);
  }

  .card.selected {
    border-color: color-mix(in srgb, var(--accent) 52%, transparent);
  }

  .card.expanded {
    border-color: color-mix(in srgb, var(--accent) 62%, transparent);
    background: linear-gradient(
      150deg,
      color-mix(in srgb, var(--accent) 13%, var(--m3c-surface-container-high)),
      var(--m3c-surface-container) 58%
    );
    box-shadow: 0 4px 18px color-mix(in srgb, #000 28%, transparent);
  }

  .card.compact {
    border-radius: var(--m3-shape-medium);
  }

  .card.compact .head {
    align-items: center;
    justify-content: center;
    padding: 8px;
  }

  .card.compact .icon-tile {
    width: 38px;
    height: 38px;
  }

  .head {
    display: flex;
    align-items: flex-start;
    gap: 10px;
    width: 100%;
    padding: 12px;
    border: 0;
    border-radius: inherit;
    background: transparent;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }

  .card.static .head {
    cursor: default;
  }

  .card.static .head:hover {
    background: transparent;
  }

  .card.static .chevron {
    display: none;
  }

  .head:hover:not(:disabled) {
    background: color-mix(in srgb, var(--accent) 7%, transparent);
  }

  .head:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: -2px;
  }

  .head:disabled {
    cursor: default;
    opacity: 0.7;
  }

  .icon-tile {
    display: grid;
    width: 36px;
    height: 36px;
    flex: none;
    place-items: center;
    overflow: hidden;
    padding: 2px;
    border-radius: var(--m3-shape-medium);
    background: color-mix(in srgb, var(--accent) 10%, #11171d);
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--accent) 18%, transparent);
  }

  .icon-tile img {
    display: block;
    width: 100%;
    height: 100%;
    border-radius: calc(var(--m3-shape-medium) - 2px);
    object-fit: contain;
  }

  .text {
    display: flex;
    min-width: 0;
    flex: 1;
    flex-direction: column;
    align-items: flex-start;
    gap: 2px;
  }

  strong {
    @apply --m3-label-large;
    overflow: hidden;
    max-width: 100%;
    color: var(--m3c-on-surface);
    font-weight: 600;
    line-height: 1.25;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  small {
    @apply --m3-body-small;
    overflow: hidden;
    max-width: 100%;
    color: var(--m3c-on-surface-variant);
    line-height: 1.3;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .badge {
    @apply --m3-label-small;
    display: inline-flex;
    align-items: center;
    gap: 4px;
    margin-top: 2px;
    padding: 1px 7px;
    border-radius: var(--m3-shape-full);
    line-height: 1.5;
  }

  .badge::before {
    width: 5px;
    height: 5px;
    border-radius: var(--m3-shape-full);
    background: currentColor;
    content: "";
  }

  .badge.configured {
    background: color-mix(in srgb, var(--m3c-primary) 18%, transparent);
    color: var(--m3c-primary);
  }

  .badge.recommended {
    background: color-mix(in srgb, var(--accent) 18%, transparent);
    color: var(--accent);
  }

  .badge.available {
    background: var(--m3c-surface-container-high);
    color: var(--m3c-on-surface-variant);
  }

  .chevron {
    margin-top: 8px;
    flex: none;
    color: var(--m3c-on-surface-variant);
    transition: transform 200ms var(--m3-timing-function-emphasized-decel);
  }

  .card.expanded .chevron {
    transform: rotate(180deg);
    color: var(--accent);
  }

  .panel {
    padding: 12px;
    border-top: 1px solid color-mix(in srgb, var(--accent) 26%, transparent);
    background: color-mix(in srgb, var(--m3c-surface-container-lowest) 46%, transparent);
  }
</style>
