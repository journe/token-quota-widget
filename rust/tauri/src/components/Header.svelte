<script lang="ts">
  interface Props {
    lastUpdated: string;
    refreshing: boolean;
    usingDemoData: boolean;
    onRefresh: () => void;
    onOpenFolder: () => void;
    onAdd: () => void;
  }

  let {
    lastUpdated,
    refreshing,
    usingDemoData,
    onRefresh,
    onOpenFolder,
    onAdd,
  }: Props = $props();
</script>

<header class="header">
  <div class="titles">
    <h1>Token 额度面板</h1>
    <p>{lastUpdated}</p>
    {#if usingDemoData}
      <span class="demo">演示数据 · 用于比较体积和视觉密度</span>
    {/if}
  </div>
  <div class="actions">
    <button class="refresh" type="button" onclick={onRefresh} disabled={refreshing}>
      {refreshing ? "刷新中…" : "刷新"}
    </button>
    <button class="ghost" type="button" onclick={onOpenFolder}>目录</button>
    <button class="ghost" type="button" onclick={onAdd}>添加</button>
  </div>
</header>

<style>
  .header {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 12px;
  }

  .titles {
    min-width: 0;
  }

  h1 {
    margin: 0;
    color: var(--color-text);
    font-size: 23px;
    font-weight: 700;
    line-height: 1.2;
  }

  p {
    margin: 4px 0 0;
    color: var(--color-muted);
    font-size: 12px;
  }

  .demo {
    display: inline-block;
    margin-top: 4px;
    color: var(--color-amber);
    font-size: 11px;
  }

  .actions {
    display: flex;
    align-items: center;
    gap: 6px;
    flex: none;
  }

  button {
    height: 32px;
    border-radius: 10px;
    border: 1px solid transparent;
    font-size: 13px;
    cursor: pointer;
  }

  .refresh {
    min-width: 64px;
    padding: 0 12px;
    border-color: var(--color-border);
    background: var(--color-surface);
    color: var(--color-text);
  }

  .refresh:disabled {
    cursor: default;
    opacity: 0.65;
  }

  .ghost {
    min-width: 48px;
    padding: 0 8px;
    background: transparent;
    color: var(--color-muted);
  }

  .ghost:hover,
  .refresh:not(:disabled):hover {
    background: var(--color-card);
  }
</style>