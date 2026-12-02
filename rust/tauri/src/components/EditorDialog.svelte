<script lang="ts">
  import { onDestroy, onMount, tick, untrack } from "svelte";
  import { Button, Dialog } from "m3-svelte";
  import TemplateForm from "./vendor-config/TemplateForm.svelte";
  import TemplatePicker from "./vendor-config/TemplatePicker.svelte";
  import { messageOf } from "../lib/errors";
  import { blankMapping, detectTemplate } from "../lib/templates";
  import type {
    CustomJsonMapping,
    ProviderDraft,
    ProviderView,
    Template,
  } from "../lib/types";

  interface Props {
    provider: ProviderView | null;
    templates: Template[];
    onCancel: () => void;
    onSave: (draft: ProviderDraft) => Promise<void>;
  }

  let { provider, templates, onCancel, onSave }: Props = $props();

  const initial = untrack(() => {
    const detected = detectTemplate(provider, templates);
    const selected = provider
      ? detected
      : templates.find((template) => template.key === "DeepSeek") ?? detected;
    return { provider, detected, selected };
  });
  const editing = initial.provider !== null;
  let open = $state(true);
  const CLOSE_ANIMATION_MS = 180;
  let closing = $state(false);
  let closeTimer: ReturnType<typeof setTimeout> | null = null;
  let selectedKey = $state(initial.selected?.key ?? "");
  let expandedKey = $state(initial.selected?.key ?? "");
  let name = $state(initial.provider?.name ?? initial.selected?.label ?? "");
  let apiKey = $state("");
  let userToken = $state("");
  let baseUrl = $state(initial.provider?.baseUrl ?? "");
  let endpoint = $state(initial.provider?.endpoint ?? "");
  let remainingPath = $state(initial.provider?.mapping.remainingPath ?? "");
  let mapping = $state<CustomJsonMapping>({
    ...blankMapping(),
    ...(initial.provider?.mapping ?? {}),
  });
  let nameField = $state<HTMLDivElement>();
  let busy = $state(false);
  let error = $state<string | null>(null);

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
      (editing || hasCredential) &&
      (!isCustom ||
        (baseUrl.trim() !== "" &&
          endpoint.trim() !== "" &&
          remainingPath.trim() !== "")),
  );
  const formWarning = $derived(
    isDeepSeek && name.trim() !== "" && !hasCredential
      ? "请填写 API Key 或平台 User Token"
      : "请填写全部必填字段",
  );

  onMount(() => {
    void tick().then(focusName);
  });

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
    if (!canSave || busy || !selected) {
      return;
    }
    busy = true;
    error = null;
    const draft: ProviderDraft = {
      id: provider?.id ?? null,
      name: name.trim(),
      type: selected.type,
      baseUrl: isCustom ? baseUrl.trim() : selected.baseUrl,
      endpoint: isCustom ? endpoint.trim() : selected.endpoint,
      apiKey: apiKey.trim() === "" ? null : apiKey.trim(),
      userToken:
        isDeepSeek && userToken.trim() !== "" ? userToken.trim() : null,
      enabled: provider?.enabled ?? true,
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
  headline={editing ? "修改供应商配置" : "添加供应商配置"}
  bind:open
  closedby={busy ? "none" : "any"}
  oncancel={handleNativeCancel}
  data-closing={closing}
  onclose={onCancel}
>
  <div class="vendor-editor">
    <p class="lead">选择一张模板卡片，展开后填写连接信息。</p>

    {#if templates.length === 0}
      <p class="form-error">模板尚未加载，请稍后重试。</p>
    {:else}
      <TemplatePicker
        {templates}
        {selectedKey}
        {expandedKey}
        configuredKey={initial.detected?.key ?? ""}
        adding={!editing}
        disabled={busy}
        ontoggle={toggleTemplate}
      >
        {#snippet form(template)}
          <div class="form-body" bind:this={nameField}>
            <TemplateForm
              {template}
              {editing}
              busy={busy}
              hasSavedToken={editing && (provider?.hasUserToken ?? false)}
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

    {#if !canSave && templates.length > 0}
      <p class="form-warning">{formWarning}</p>
    {/if}
    {#if error}
      <p class="form-error" role="alert">{error}</p>
    {/if}
  </div>

  {#snippet buttons()}
    <Button variant="text" onclick={() => requestClose()} disabled={busy}>取消</Button>
    <Button variant="filled" onclick={submit} disabled={!canSave || busy}>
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

  :global(dialog:has(.vendor-editor) .content)::-webkit-scrollbar-thumb {
    border-radius: var(--m3-shape-full);
    background: var(--m3c-outline-variant);
  }
</style>
