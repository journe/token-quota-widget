<script lang="ts">
  import type { Snippet } from "svelte";
  import type { Template } from "../../lib/types";
  import { templateVisual } from "../../lib/vendor-templates";
  import TemplateCard from "./TemplateCard.svelte";

  interface Props {
    templates: Template[];
    selectedKey: string;
    expandedKey: string;
    configuredKey: string;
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
    adding,
    disabled,
    ontoggle,
    form,
  }: Props = $props();

  function badgeFor(template: Template): {
    text: string;
    tone: "configured" | "recommended" | "available";
  } {
    if (adding && template.key === "DeepSeek") {
      return { text: "推荐", tone: "recommended" };
    }
    if (!adding && template.key === configuredKey) {
      return { text: "已配置", tone: "configured" };
    }
    return { text: "未配置", tone: "available" };
  }
</script>

<div class="grid" role="list">
  {#each templates as template (template.key)}
    {@const visual = templateVisual(template)}
    {@const badge = badgeFor(template)}
    <div
      class="slot"
      class:expanded={template.key === expandedKey}
      role="listitem"
    >
      <TemplateCard
        {template}
        {visual}
        expanded={template.key === expandedKey}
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

  .slot.expanded {
    grid-column: 1 / -1;
  }

  @media (max-width: 379px) {
    .grid {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>