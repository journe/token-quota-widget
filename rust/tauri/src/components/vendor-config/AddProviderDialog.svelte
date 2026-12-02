<script lang="ts">
  import { onDestroy, tick } from "svelte";
  import { Button, Dialog } from "m3-svelte";
  import { messageOf } from "../../lib/errors";
  import { blankMapping, detectTemplate } from "../../lib/templates";
  import type {
    CustomJsonMapping,
    ProviderDraft,
    ProviderView,
    Template,
  } from "../../lib/types";
  import TemplateForm from "./TemplateForm.svelte";
  import TemplatePicker from "./TemplatePicker.svelte";
  import SmoothHeight from "./SmoothHeight.svelte";

  interface Props {
    providers: ProviderView[];
    templates: Template[];
    onCancel: () => void;
    onSave: (draft: ProviderDraft) => Promise<void>;
  }

  let { providers, templates, onCancel, onSave }: Props = $props();

  let open = $state(true);
  const CLOSE_ANIMATION_MS = 180;
  let closing = $state(false);
  let closeTimer: ReturnType<typeof setTimeout> | null = null;
  let selectedKey = $state("");
  let expandedKey = $state("");
  let name = $state("");
  let apiKey = $state("");
  let userToken = $state("");
  let baseUrl = $state("");
  let endpoint = $state("");
  let remainingPath = $state("");
  let mapping = $state<CustomJsonMapping>(blankMapping());
  let nameField = $state<HTMLDivElement>();
  let busy = $state(false);
  let attempted = $state(false);
  let error = $state<string | null>(null);

  const providerCounts = $derived.by(() => {
    const counts: Record<string, number> = {};
    for (const item of providers) {
      const key = detectTemplate(item, templates)?.key;
      if (key) {
        counts[key] = (counts[key] ?? 0) + 1;
      }
    }
    return counts;
  });

  const selected = $derived(
    templates.find((template) => template.key === selectedKey) ?? null,
  );
  const isCustom = $derived(selected?.key === "Custom");
  const isDeepSeek = $derived(selected?.key === "DeepSeek");
  const hasCredential = $derived(
    apiKey.trim() !== "" || (isDeepSeek && userToken.trim() !== ""),
  );
  const canSave = $derived(
    selected !== null &&
      name.trim() !== "" &&
      hasCredential &&
      (!isCustom ||
        (baseUrl.trim() !== "" &&
          endpoint.trim() !== "" &&
          remainingPath.trim() !== "")),
  );

  const formWarning = $derived(
    selected === null
      ? "请选择一张模板卡片"
      : isDeepSeek && !hasCredential
        ? "请填写 API Key 或平台 User Token"
        : "",
  );

  onDestroy(() => {
    if (closeTimer) clearTimeout(closeTimer);
  });

  function focusName() {
    nameField?.querySelector<HTMLInputElement>("input")?.focus();
  }

  function selectTemplate(template: Template) {
    const previousKey = selectedKey;
    selectedKey = template.key;
    expandedKey = template.key;
    error = null;

    if (template.key === "Custom") {
      if (previousKey !== "Custom") {
        baseUrl = "";
        endpoint = "";
        remainingPath = "";
        mapping = blankMapping();
      }
    } else {
      baseUrl = template.baseUrl;
      endpoint = template.endpoint;
      remainingPath = template.mapping.remainingPath ?? "";
      mapping = { ...blankMapping(), ...template.mapping };
    }

    if (name.trim() === "" && template.key !== "Custom") {
      name = template.label;
    }
    void tick().then(focusName);
  }

  function toggleTemplate(template: Template) {
    if (expandedKey === template.key) {
      expandedKey = "";
      return;
    }
    selectTemplate(template);
  }

  function requestClose(force = false) {
    if (closing || (busy && !force)) {
      return;
    }
    closing = true;
    closeTimer = setTimeout(() => {
      open = false;
      closeTimer = null;
    }, CLOSE_ANIMATION_MS);
  }

  function handleNativeCancel(event: Event) {
    event.preventDefault();
    requestClose();
  }

  async function submit() {
    attempted = true;
    if (!canSave || busy || !selected) {
      return;
    }
    busy = true;
    error = null;
    const draft: ProviderDraft = {
      id: null,
      name: name.trim(),
      type: selected.type,
      baseUrl: isCustom ? baseUrl.trim() : selected.baseUrl,
      endpoint: isCustom ? endpoint.trim() : selected.endpoint,
      apiKey: apiKey.trim() === "" ? null : apiKey.trim(),
      userToken:
        isDeepSeek && userToken.trim() !== "" ? userToken.trim() : null,
      enabled: true,
      mapping: isCustom
        ? { ...mapping, remainingPath: remainingPath.trim() || null }
        : selected.mapping,
    };
    try {
      await onSave(draft);
      requestClose(true);
    } catch (cause) {
      error = messageOf(cause);
    } finally {
      busy = false;
    }
  }
</script>

<Dialog
  headline="添加供应商配置"
  bind:open
  closedby={busy ? "none" : "any"}
  oncancel={handleNativeCancel}
  data-closing={closing}
  onclose={onCancel}
>
  <SmoothHeight>
    <div class="vendor-editor">
      <p class="lead">选择一张模板卡片，展开后填写连接信息。</p>

      {#if templates.length === 0}
        <p class="form-error">模板尚未加载，请稍后重试。</p>
      {:else}
        <TemplatePicker
          {templates}
          {selectedKey}
          {expandedKey}
          configuredKey=""
          {providerCounts}
          adding={true}
          disabled={busy}
          ontoggle={toggleTemplate}
        >
          {#snippet form(template)}
            <div class="form-body" bind:this={nameField}>
              <TemplateForm
                {template}
                editing={false}
                {busy}
                hasSavedToken={false}
                revealErrors={attempted}
                bind:name
                bind:apiKey
                bind:userToken
                bind:baseUrl
                bind:endpoint
                bind:remainingPath
                onEnter={submit}
                onError={(message) => (error = message)}
              />
            </div>
          {/snippet}
        </TemplatePicker>
      {/if}

      {#if attempted && formWarning !== "" && templates.length > 0}
        <p class="form-warning">{formWarning}</p>
      {/if}
      {#if error}
        <p class="form-error" role="alert">{error}</p>
      {/if}
    </div>
  </SmoothHeight>

  {#snippet buttons()}
    <Button variant="text" onclick={() => requestClose()} disabled={busy}>取消</Button>
    <Button variant="filled" onclick={submit} disabled={busy}>
      {busy ? "保存中…" : "保存"}
    </Button>
  {/snippet}
</Dialog>

<style>
  .vendor-editor {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .lead {
    @apply --m3-body-small;
    margin: 0;
    color: var(--m3c-on-surface-variant);
  }

  .form-body {
    padding-top: 2px;
  }

  .form-warning,
  .form-error {
    @apply --m3-body-small;
    margin: 0;
  }

  .form-warning {
    color: var(--app-status-loading);
  }

  .form-error {
    color: var(--m3c-error);
  }

  :global(dialog:has(.vendor-editor)) {
    width: min(29.25rem, calc(100vw - 2rem));
    max-width: min(29.25rem, calc(100vw - 2rem));
    max-height: calc(100vh - 2rem);
  }

  :global(dialog:has(.vendor-editor) .content) {
    min-height: 0;
    overflow-y: auto;
    padding-right: 2px;
  }

  :global(dialog:has(.vendor-editor) .content)::-webkit-scrollbar {
    width: 6px;
  }

  :global(dialog:has(.vendor-editor) .buttons .m3-container) {
    position: relative;
  }

  :global(dialog:has(.vendor-editor) .buttons .m3-container)::after {
    content: "";
    position: absolute;
    inset: -4px;
    border-radius: inherit;
  }

  :global(dialog:has(.vendor-editor) .content)::-webkit-scrollbar-thumb {
    border-radius: var(--m3-shape-full);
    background: var(--m3c-outline-variant);
  }
</style>
