<script lang="ts">
  import { onMount, tick, untrack } from "svelte";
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
  let selectedKey = $state(initial.template?.key ?? "");
  let name = $state(initial.provider?.name ?? "");
  let apiKey = $state("");
  let baseUrl = $state(initial.provider?.baseUrl ?? "");
  let endpoint = $state(initial.provider?.endpoint ?? "");
  let remainingPath = $state(initial.provider?.mapping.remainingPath ?? "");
  let mapping = $state<CustomJsonMapping>({
    ...blankMapping(),
    ...(initial.provider?.mapping ?? {}),
  });
  let busy = $state(false);
  let error = $state<string | null>(null);
  let dialogElement = $state<HTMLDivElement>();
  let nameInput = $state<HTMLInputElement>();

  const selected = $derived(
    templates.find((template) => template.key === selectedKey) ?? null,
  );
  const isCustom = $derived(selected?.key === "Custom");
  const canSave = $derived(
    selected !== null &&
      name.trim() !== "" &&
      (editing || apiKey.trim() !== "") &&
      (!isCustom ||
        (baseUrl.trim() !== "" &&
          endpoint.trim() !== "" &&
          remainingPath.trim() !== "")),
  );

  onMount(() => {
    void tick().then(() => nameInput?.focus());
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

  function focusableElements(): HTMLElement[] {
    if (!dialogElement) {
      return [];
    }
    const selector =
      'button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [href], [tabindex]:not([tabindex="-1"])';
    return Array.from(
      dialogElement.querySelectorAll<HTMLElement>(selector),
    ).filter((element) => element.offsetParent !== null);
  }

  function handleKeydown(event: KeyboardEvent) {
    if (event.key === "Escape") {
      event.preventDefault();
      if (!busy) {
        onCancel();
      }
      return;
    }
    if (event.key !== "Tab") {
      return;
    }
    const elements = focusableElements();
    if (elements.length === 0) {
      return;
    }
    const first = elements[0];
    const last = elements[elements.length - 1];
    if (event.shiftKey && document.activeElement === first) {
      event.preventDefault();
      last.focus();
    } else if (!event.shiftKey && document.activeElement === last) {
      event.preventDefault();
      first.focus();
    }
  }

  async function submit(event: SubmitEvent) {
    event.preventDefault();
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
      enabled: provider?.enabled ?? true,
      mapping: isCustom
        ? { ...mapping, remainingPath: remainingPath.trim() || null }
        : selected.mapping,
    };
    try {
      await onSave(draft);
    } catch (cause) {
      error = messageOf(cause);
    } finally {
      busy = false;
    }
  }
</script>

<div
  class="dialog-backdrop"
  role="presentation"
  bind:this={dialogElement}
  onkeydown={handleKeydown}
>
  <div class="dialog" role="dialog" aria-modal="true" aria-labelledby="editor-title">
    <form onsubmit={submit}>
      <h2 id="editor-title">{editing ? "修改供应商配置" : "添加供应商配置"}</h2>

      <fieldset class="template-fieldset">
        <legend>配置模板</legend>
        {#if templates.length === 0}
          <p class="form-error">模板尚未加载，请稍后重试。</p>
        {:else}
          <div class="chips">
            {#each templates as template (template.key)}
              <button
                type="button"
                class="chip"
                class:active={template.key === selectedKey}
                onclick={() => selectTemplate(template)}
                disabled={busy}
              >
                {template.label}
              </button>
            {/each}
          </div>
        {/if}
      </fieldset>

      <label class="field">
        <span>名称</span>
        <input bind:this={nameInput} bind:value={name} aria-label="名称" disabled={busy} />
      </label>

      <label class="field">
        <span>API Key</span>
        <input
          type="password"
          bind:value={apiKey}
          aria-label="API Key"
          placeholder={editing ? "留空表示保持原密钥" : "必填"}
          disabled={busy}
        />
        {#if editing}
          <small>留空表示保持原密钥</small>
        {/if}
      </label>

      {#if isCustom}
        <label class="field">
          <span>Base URL</span>
          <input bind:value={baseUrl} aria-label="Base URL" disabled={busy} />
        </label>
        <label class="field">
          <span>接口路径</span>
          <input bind:value={endpoint} aria-label="接口路径" disabled={busy} />
        </label>
        <label class="field">
          <span>剩余额度字段路径</span>
          <input
            bind:value={remainingPath}
            aria-label="剩余额度字段路径"
            placeholder="例如 data.balance"
            disabled={busy}
          />
        </label>
      {/if}

      {#if !canSave && templates.length > 0}
        <p class="form-warning">请填写全部必填字段</p>
      {/if}
      {#if error}
        <p class="form-error" role="alert">{error}</p>
      {/if}

      <div class="dialog-actions">
        <button class="primary" type="submit" disabled={!canSave || busy}>
          {busy ? "保存中…" : "保存"}
        </button>
        <button class="neutral" type="button" onclick={onCancel} disabled={busy}>
          取消
        </button>
      </div>
    </form>
  </div>
</div>