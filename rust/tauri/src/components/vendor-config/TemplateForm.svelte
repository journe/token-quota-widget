<script lang="ts">
  import DeepSeekTokenField from "../DeepSeekTokenField.svelte";
  import type { Template } from "../../lib/types";
  import FormField from "./FormField.svelte";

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
    revealErrors?: boolean;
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
    revealErrors = false,
    onEnter,
    onError,
  }: Props = $props();

  const isCustom = $derived(template.key === "Custom");
  const isDeepSeek = $derived(template.key === "DeepSeek");
  const nameInvalid = $derived(name.trim() === "");
  const apiKeyInvalid = $derived(!editing && !isDeepSeek && apiKey.trim() === "");
  const baseUrlVisible = $derived(isCustom || showBaseUrl);
  const baseUrlInvalid = $derived(baseUrlVisible && baseUrl.trim() === "");
  const endpointInvalid = $derived(isCustom && endpoint.trim() === "");
  const remainingPathInvalid = $derived(
    isCustom && remainingPath.trim() === "",
  );
</script>

<div class="fields">
  <FormField
    label="供应商名称"
    bind:value={name}
    disabled={busy}
    required
    invalid={nameInvalid}
    errorText="请填写供应商名称"
    {revealErrors}
    enter={onEnter}
  />

  <FormField
    label="API Key"
    type="password"
    bind:value={apiKey}
    disabled={busy}
    required={!editing && !isDeepSeek}
    invalid={apiKeyInvalid}
    errorText="请填写 API Key"
    helper={editing ? "留空表示保持原密钥" : "密钥只保存在本机配置文件中"}
    {revealErrors}
    revealable
    enter={onEnter}
  />

  {#if isDeepSeek}
    <DeepSeekTokenField
      bind:value={userToken}
      disabled={busy}
      {hasSavedToken}
      {revealErrors}
      onEnter={onEnter}
      onError={onError}
    />
  {/if}

  {#if baseUrlVisible}
    <FormField
      label="Base URL"
      bind:value={baseUrl}
      disabled={busy}
      required
      invalid={baseUrlInvalid}
      errorText="请填写 Base URL"
      helper={isCustom ? "例如 https://api.example.com" : "可修改此供应商的请求根地址"}
      {revealErrors}
      enter={onEnter}
    />
  {/if}

  {#if isCustom}
    <FormField
      label="接口路径"
      bind:value={endpoint}
      disabled={busy}
      required
      invalid={endpointInvalid}
      errorText="请填写接口路径"
      helper="例如 /v1/balance"
      {revealErrors}
      enter={onEnter}
    />
    <FormField
      label="剩余额度字段路径"
      bind:value={remainingPath}
      disabled={busy}
      required
      invalid={remainingPathInvalid}
      errorText="请填写剩余额度字段路径"
      helper="例如 data.balance"
      {revealErrors}
      enter={onEnter}
    />
  {/if}
</div>

<style>
  .fields {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
</style>