<script lang="ts">
  import { onMount } from "svelte";
  import { createViewState } from "./lib/view.svelte";

  const state = createViewState();

  onMount(() => {
    void state.start();
    return () => {
      void state.dispose();
    };
  });
</script>

<main>
  <h1>Token 额度面板</h1>
  {#if state.loading}
    <p>正在读取配置…</p>
  {:else if state.error}
    <p>加载失败：{state.error}</p>
  {:else if state.view}
    <p>卡片数量：{state.view.cards.length}</p>
    <p>状态：{state.view.refreshing ? "刷新中…" : state.view.lastUpdated}</p>
    <p>配置路径：{state.view.configPath}</p>
    {#if state.view.configError}
      <p>配置错误：{state.view.configError}</p>
    {/if}
  {/if}
</main>

<style>
  :global(body) {
    margin: 0;
    background: #0f1318;
    color: #eef2f6;
    font-family: system-ui, "Microsoft YaHei", "PingFang SC", sans-serif;
  }

  main {
    padding: 24px;
  }

  h1 {
    margin: 0 0 8px;
    font-size: 23px;
  }

  p {
    margin: 6px 0;
    color: #919dab;
  }
</style>