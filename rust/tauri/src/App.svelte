<script lang="ts">
  import { onMount } from "svelte";
  import EmptyState from "./components/EmptyState.svelte";
  import Header from "./components/Header.svelte";
  import ProviderCard from "./components/ProviderCard.svelte";
  import { createViewState } from "./lib/view.svelte";
  import "./styles/tokens.css";
  import "./styles/app.css";

  const state = createViewState();

  function shortPath(path: string): string {
    return path.length <= 46 ? path : `…${path.slice(-42)}`;
  }

  onMount(() => {
    void state.start();
    return () => {
      void state.dispose();
    };
  });
</script>

<div class="shell">
  <Header
    lastUpdated={state.view?.lastUpdated ?? "正在加载…"}
    refreshing={state.view?.refreshing ?? state.loading}
    usingDemoData={state.view?.usingDemoData ?? false}
    onRefresh={state.refresh}
    onOpenFolder={state.openConfigFolder}
    onAdd={() => {}}
  />

  <main class="content">
    {#if state.loading}
      <p class="loading">正在读取配置…</p>
    {:else if state.error}
      <EmptyState
        configError={state.error}
        configPath={state.view?.configPath ?? ""}
      />
    {:else if state.view}
      {#if state.view.notice}
        <p class="notice">{state.view.notice}</p>
      {/if}
      {#if state.view.cards.length === 0}
        <EmptyState
          configError={state.view.configError}
          configPath={state.view.configPath}
        />
      {:else}
        {#if state.view.configError}
          <p class="notice">{state.view.configError}</p>
        {/if}
        <div class="card-list">
          {#each state.view.cards as card (card.providerId)}
            <ProviderCard {card} />
          {/each}
        </div>
      {/if}
    {/if}
  </main>

  <footer class="footer">
    <span>Rust 0.5 · Tauri</span>
    <span>{shortPath(state.view?.configPath ?? "")}</span>
  </footer>
</div>