<script lang="ts">
  import { Card, Icon } from "m3-svelte";
  import iconError from "@ktibow/iconset-material-symbols/error-rounded";
  import iconKey from "@ktibow/iconset-material-symbols/key-rounded";

  let {
    configError,
    configPath,
  }: { configError: string | null; configPath: string } = $props();
</script>

<div class="empty-card">
  <Card variant="filled">
    <div class="empty">
      <Icon icon={configError ? iconError : iconKey} size={32} />
      <h2>{configError ? "配置读取失败" : "还没有供应商配置"}</h2>
      {#if configError}
        <p class="error">{configError}</p>
      {/if}
      <p>点击右上角“添加”创建 config.json。</p>
      {#if configPath}
        <div class="path">
          <span>配置文件路径</span>
          <code title={configPath}>{configPath}</code>
        </div>
      {/if}
    </div>
  </Card>
</div>

<style>
  .empty {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .empty > :global(svg) {
    color: var(--m3c-primary);
  }

  h2 {
    @apply --m3-title-medium;
    margin: 2px 0 0;
    color: var(--m3c-on-surface);
  }

  p {
    @apply --m3-body-small;
    margin: 0;
    color: var(--m3c-on-surface-variant);
    line-height: 1.5;
  }

  .error {
    color: var(--m3c-error);
  }

  .path {
    margin-top: 4px;
  }

  .path span {
    @apply --m3-label-small;
    display: block;
    color: var(--m3c-on-surface-variant);
  }

  code {
    @apply --m3-label-small;
    display: block;
    margin-top: 2px;
    overflow: hidden;
    color: var(--m3c-on-surface);
    font-family: var(--m3-font-mono);
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>