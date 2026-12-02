<script lang="ts">
  import { TextField } from "m3-svelte";
  import DeepSeekTokenField from "../DeepSeekTokenField.svelte";
  import type { Template } from "../../lib/types";

  interface Props {
    template: Template;
    editing: boolean;
    busy: boolean;
    name: string;
    apiKey: string;
    userToken: string;
    baseUrl: string;
    endpoint: string;
    remainingPath: string;
    hasSavedToken: boolean;
    onEnter: () => void;
    onError: (message: string) => void;
  }

  let {
    template,
    editing,
    busy,
    name = $bindable(),
    apiKey = $bindable(),
    userToken = $bindable(),
    baseUrl = $bindable(),
    endpoint = $bindable(),
    remainingPath = $bindable(),
    hasSavedToken,
    onEnter,
    onError,
  }: Props = $props();

  const isCustom = $derived(template.key === "Custom");
  const isDeepSeek = $derived(template.key === "DeepSeek");
</script>

<div class="fields">
  <div class="field">
    <TextField
      label="供应商名称"
      bind:value={name}
      disabled={busy}
      required
      enter={onEnter}
    />
  </div>

  <div class="field">
    <TextField
      label="API Key"
      type="password"
      bind:value={apiKey}
      disabled={busy}
      enter={onEnter}
    />
    <small>{editing ? "留空表示保持原密钥" : "密钥只保存在本机配置文件中"}</small>
  </div>

  {#if isDeepSeek}
    <DeepSeekTokenField
      bind:value={userToken}
      disabled={busy}
      {hasSavedToken}
      onEnter={onEnter}
      onError={onError}
    />
  {/if}

  {#if isCustom}
    <div class="field">
      <TextField label="Base URL" bind:value={baseUrl} disabled={busy} enter={onEnter} />
      <small>例如 https://api.example.com</small>
    </div>
    <div class="field">
      <TextField label="接口路径" bind:value={endpoint} disabled={busy} enter={onEnter} />
      <small>例如 /v1/balance</small>
    </div>
    <div class="field">
      <TextField
        label="剩余额度字段路径"
        bind:value={remainingPath}
        disabled={busy}
        enter={onEnter}
      />
      <small>例如 data.balance</small>
    </div>
  {:else}
    <div class="endpoint">
      <span>请求地址</span>
      <code>{template.baseUrl}{template.endpoint}</code>
    </div>
  {/if}
</div>

<style>
  .fields {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .field {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }

  .field :global(.m3-container) {
    width: 100%;
    min-width: 0;
  }

  small {
    @apply --m3-body-small;
    color: var(--m3c-on-surface-variant);
  }

  .endpoint {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 8px 10px;
    border-radius: var(--m3-shape-small);
    background: color-mix(in srgb, var(--m3c-surface-container-high) 72%, transparent);
  }

  .endpoint span {
    @apply --m3-label-small;
    color: var(--m3c-on-surface-variant);
  }

  .endpoint code {
    @apply --m3-body-small;
    color: var(--m3c-on-surface);
    font-family: var(--m3-font-mono);
    overflow-wrap: anywhere;
  }
</style>