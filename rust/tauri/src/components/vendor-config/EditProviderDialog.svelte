<script lang="ts">
  import { onDestroy, onMount, tick, untrack } from "svelte";
  import { Button, Dialog } from "m3-svelte";
  import { messageOf } from "../../lib/errors";
  import { blankMapping, detectTemplate } from "../../lib/templates";
  import type {
    CustomJsonMapping,
    ProviderDraft,
    ProviderView,
    Template,
  } from "../../lib/types";
  import { templateVisual } from "../../lib/vendor-templates";
  import TemplateCard from "./TemplateCard.svelte";
  import TemplateForm from "./TemplateForm.svelte";
  import SmoothHeight from "./SmoothHeight.svelte";

  interface Props {
    provider: ProviderView;
    templates: Template[];
    onCancel: () => void;
    onSave: (draft: ProviderDraft) => Promise<void>;
  }

  let { provider, templates, onCancel, onSave }: Props = $props();

  const initial = untrack(() => ({
    template: detectTemplate(provider, templates),
    name: provider.name,
    baseUrl: provider.baseUrl,
    endpoint: provider.endpoint,
    remainingPath: provider.mapping.remainingPath ?? "",
    mapping: { ...blankMapping(), ...provider.mapping },
  }));
  const currentTemplate = initial.template;
  const visual = currentTemplate ? templateVisual(currentTemplate) : null;
  let open = $state(true);
  const CLOSE_ANIMATION_MS = 180;
  let closing = $state(false);
  let closeTimer: ReturnType<typeof setTimeout> | null = null;
  let name = $state(initial.name);
  let apiKey = $state("");
  let userToken = $state("");
  let baseUrl = $state(initial.baseUrl);
  let endpoint = $state(initial.endpoint);
  let remainingPath = $state(initial.remainingPath);
  let mapping = $state<CustomJsonMapping>(initial.mapping);
  let nameField = $state<HTMLDivElement>();
  let busy = $state(false);
  let attempted = $state(false);
  let error = $state<string | null>(null);

  const isCustom = $derived(currentTemplate?.key === "Custom");
  const isDeepSeek = $derived(currentTemplate?.key === "DeepSeek");
  const hasCredential = $derived(
    provider.hasApiKey ||
      provider.hasUserToken ||
      apiKey.trim() !== "" ||
      (isDeepSeek && userToken.trim() !== ""),
  );
  const canSave = $derived(
    currentTemplate !== null &&
      name.trim() !== "" &&
      hasCredential &&
      baseUrl.trim() !== "" &&
      (!isCustom ||
        (endpoint.trim() !== "" &&
          remainingPath.trim() !== "")),
  );
  const formWarning = $derived(
    isDeepSeek && !hasCredential ? "请填写 API Key 或平台 User Token" : "",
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
    if (!canSave || busy || !currentTemplate) {
      return;
    }
    busy = true;
    error = null;
    const draft: ProviderDraft = {
      id: provider.id,
      name: name.trim(),
      type: provider.type,
      baseUrl: baseUrl.trim(),
      endpoint: isCustom ? endpoint.trim() : provider.endpoint,
      apiKey: apiKey.trim() === "" ? null : apiKey.trim(),
      userToken:
        isDeepSeek && userToken.trim() !== "" ? userToken.trim() : null,
      enabled: provider.enabled,
      mapping: isCustom
        ? { ...mapping, remainingPath: remainingPath.trim() || null }
        : provider.mapping,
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
  headline="修改供应商配置"
  bind:open
  closedby={busy ? "none" : "any"}
  oncancel={handleNativeCancel}
  data-closing={closing}
  onclose={onCancel}
>
  <SmoothHeight>
    <div class="vendor-editor">
      <p class="lead">当前模板已锁定，可修改此供应商的名称、凭据与连接参数。</p>

      {#if currentTemplate && visual}
        <TemplateCard
          template={currentTemplate}
          {visual}
          expanded={true}
          compact={false}
          selected={true}
          badge="已配置"
          tone="configured"
          disabled={busy}
          ontoggle={() => undefined}
          collapsible={false}
        >
          <div class="form-body" bind:this={nameField}>
            <TemplateForm
              template={currentTemplate}
              editing={true}
              showBaseUrl={true}
              {busy}
              hasSavedToken={provider.hasUserToken}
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
        </TemplateCard>
      {:else}
        <p class="form-error">模板尚未加载，请稍后重试。</p>
      {/if}

      {#if attempted && formWarning !== "" && currentTemplate}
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
