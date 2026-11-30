<script lang="ts">
  let {
    configError,
    configPath,
  }: { configError: string | null; configPath: string } = $props();
</script>

<section class="empty">
  <h2>{configError ? "配置读取失败" : "还没有供应商配置"}</h2>
  {#if configError}
    <p class="error">{configError}</p>
  {/if}
  <p>点击“添加”创建 config.json。</p>
  {#if configPath}
    <div class="path">
      <span>配置文件路径</span>
      <code title={configPath}>{configPath}</code>
    </div>
  {/if}
</section>

<style>
  .empty {
    padding: 18px;
    border-radius: 14px;
    background: var(--color-surface);
  }

  h2 {
    margin: 0;
    color: var(--color-text);
    font-size: 16px;
    font-weight: 700;
  }

  p {
    margin: 6px 0 0;
    color: var(--color-muted);
    font-size: 12px;
    line-height: 1.5;
  }

  .error {
    color: var(--color-red);
  }

  .path {
    margin-top: 6px;
  }

  .path span {
    display: block;
    color: var(--color-muted);
    font-size: 11px;
  }

  code {
    display: block;
    margin-top: 3px;
    overflow: hidden;
    color: var(--color-text);
    font-family: inherit;
    font-size: 11px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>