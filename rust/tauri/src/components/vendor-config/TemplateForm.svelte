<script lang="ts">
  import { TextField } from "m3-svelte";
  import DeepSeekTokenField from "../DeepSeekTokenField.svelte";
  import type { Template } from "../../lib/types";

  interface Props {
    template: Template;
    editing: boolean;
    showBaseUrl?: boolean;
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
    showBaseUrl = false,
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

  {#if showBaseUrl && !isCustom}
    <div class="field">
      <TextField label="Base URL" bind:value={baseUrl} disabled={busy} enter={onEnter} />
      <small>可修改此供应商的请求根地址</small>
    </div>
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

</style>
