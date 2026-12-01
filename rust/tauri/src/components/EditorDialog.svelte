<script lang="ts">
  import { onDestroy, onMount, tick, untrack } from "svelte";
  import { Button, Chip, Dialog, TextField } from "m3-svelte";
  import DeepSeekTokenField from "./DeepSeekTokenField.svelte";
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

  const initial = untrack(() => ({
    provider,
    template: detectTemplate(provider, templates),
  }));
  const editing = initial.provider !== null;
  let open = $state(true);
  const CLOSE_ANIMATION_MS = 180;
  let closing = $state(false);
  let closeTimer: ReturnType<typeof setTimeout> | null = null;
  let selectedKey = $state(initial.template?.key ?? "");
  let name = $state(initial.provider?.name ?? "");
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
    void tick().then(() => {
      nameField?.querySelector<HTMLInputElement>("input")?.focus();
    });
  });

  onDestroy(() => {
    if (closeTimer) clearTimeout(closeTimer);
  });

  function selectTemplate(template: Template) {
    selectedKey = template.key;
    if (template.key === "Custom") {
      return;
    }
    baseUrl = template.baseUrl;
    endpoint = template.endpoint;
    remainingPath = template.mapping.remainingPath ?? "";
    mapping = { ...blankMapping(), ...template.mapping };
    error = null;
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
      userToken: userToken.trim() === "" ? null : userToken.trim(),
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
  <div class="form">
    <fieldset class="template-fieldset">
      <legend>配置模板</legend>
      {#if templates.length === 0}
        <p class="form-error">模板尚未加载，请稍后重试。</p>
      {:else}
        <div class="chips">
          {#each templates as template (template.key)}
            <Chip
              variant="general"
              selected={template.key === selectedKey}
              onclick={() => selectTemplate(template)}
              disabled={busy}
            >
              {template.label}
            </Chip>
          {/each}
        </div>
      {/if}
    </fieldset>

    <div class="field" bind:this={nameField}>
      <TextField
        label="名称"
        bind:value={name}
        disabled={busy}
        required
        autofocus
        enter={submit}
      />
    </div>

    <div class="field">
      <TextField
        label="API Key"
        type="password"
        bind:value={apiKey}
        disabled={busy}
        enter={submit}
      />
      {#if editing}
        <small>留空表示保持原密钥</small>
      {:else}
        <small>密钥只保存在本机配置文件中</small>
      {/if}
    </div>

    {#if isDeepSeek}
      <DeepSeekTokenField
        bind:value={userToken}
        disabled={busy}
        hasSavedToken={editing && (provider?.hasUserToken ?? false)}
        onEnter={submit}
        onError={(message) => (error = message)}
      />
    {/if}

    {#if isCustom}
      <div class="field">
        <TextField label="Base URL" bind:value={baseUrl} disabled={busy} enter={submit} />
      </div>
      <div class="field">
        <TextField label="接口路径" bind:value={endpoint} disabled={busy} enter={submit} />
      </div>
      <div class="field">
        <TextField
          label="剩余额度字段路径"
          bind:value={remainingPath}
          disabled={busy}
          enter={submit}
        />
        <small>例如 data.balance</small>
      </div>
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
  .form {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .template-fieldset {
    margin: 0;
    padding: 0;
    border: 0;
  }

  legend {
    @apply --m3-label-medium;
    display: block;
    margin-bottom: 6px;
    padding: 0;
    color: var(--m3c-on-surface-variant);
  }

  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .field {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .field :global(.m3-container) {
    width: 100%;
    min-width: 0;
  }

  small {
    @apply --m3-body-small;
    color: var(--m3c-on-surface-variant);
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
</style>
