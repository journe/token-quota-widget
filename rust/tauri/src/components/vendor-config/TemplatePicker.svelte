<script lang="ts">
  import type { Snippet } from "svelte";
  import { tick } from "svelte";
  import { flip } from "svelte/animate";
  import type { Template } from "../../lib/types";
  import { templateVisual } from "../../lib/vendor-templates";
  import TemplateCard from "./TemplateCard.svelte";

  interface Props {
    templates: Template[];
    selectedKey: string;
    expandedKey: string;
    configuredKey: string;
    providerCounts: Record<string, number>;
    adding: boolean;
    disabled: boolean;
    ontoggle: (template: Template) => void;
    form: Snippet<[Template]>;
  }

  let {
    templates,
    selectedKey,
    expandedKey,
    configuredKey,
    providerCounts,
    adding,
    disabled,
    ontoggle,
    form,
  }: Props = $props();

  const hasExistingProviders = $derived(
    Object.values(providerCounts).some((count) => count > 0),
  );

  function badgeFor(template: Template): {
    text: string;
    tone: "configured" | "recommended" | "available";
  } {
    if (!adding && template.key === configuredKey) {
      return { text: "已配置", tone: "configured" };
    }

    const count = providerCounts[template.key] ?? 0;
    if (count > 0) {
      return {
        text: count === 1 ? "已有 1 个" : `已有 ${count} 个`,
        tone: "configured",
      };
    }

    if (adding && template.key === "DeepSeek" && !hasExistingProviders) {
      return { text: "推荐", tone: "recommended" };
    }

    return { text: "未配置", tone: "available" };
  }

  const orderedTemplates = $derived.by(() => {
    if (!expandedKey) {
      return templates;
    }
    const expanded = templates.find((template) => template.key === expandedKey);
    if (!expanded) {
      return templates;
    }
    return [expanded, ...templates.filter((template) => template.key !== expandedKey)];
  });

  let gridEl = $state<HTMLDivElement>();

  $effect(() => {
    const key = expandedKey;
    if (!key) {
      return;
    }
    void tick().then(() => {
      gridEl
        ?.querySelector<HTMLElement>(`[data-key="${key}"]`)
        ?.scrollIntoView({ block: "nearest", behavior: "smooth" });
    });
  });

  const compactColumns = $derived(Math.min(4, Math.max(1, templates.length - 1)));
</script>

<div
  class="grid"
  class:has-expanded={expandedKey !== ""}
  style={`--compact-columns: ${compactColumns}`}
  role="list"
  bind:this={gridEl}
>
  {#each orderedTemplates as template (template.key)}
    {@const visual = templateVisual(template)}
    {@const badge = badgeFor(template)}
    <div
      class="slot"
      class:expanded={template.key === expandedKey}
      data-key={template.key}
      role="listitem"
      animate:flip={{ duration: 220 }}
    >
      <TemplateCard
        {template}
        {visual}
        expanded={template.key === expandedKey}
        compact={expandedKey !== "" && template.key !== expandedKey}
        selected={template.key === selectedKey}
        badge={badge.text}
        tone={badge.tone}
        {disabled}
        ontoggle={() => ontoggle(template)}
      >
        {@render form(template)}
      </TemplateCard>
    </div>
  {/each}
</div>

<style>
  .grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 8px;
  }

  .slot {
    min-width: 0;
  }

  .grid.has-expanded {
    grid-template-columns: repeat(var(--compact-columns), minmax(0, 1fr));
  }

  .slot.expanded {
    grid-column: 1 / -1;
  }

  @media (max-width: 379px) {
    .grid {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
