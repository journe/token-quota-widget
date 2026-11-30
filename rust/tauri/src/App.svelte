<script lang="ts">
  import { onMount } from "svelte";
  import DeleteDialog from "./components/DeleteDialog.svelte";
  import EditorDialog from "./components/EditorDialog.svelte";
  import EmptyState from "./components/EmptyState.svelte";
  import Header from "./components/Header.svelte";
  import ProviderCard from "./components/ProviderCard.svelte";
  import { createViewState } from "./lib/view.svelte";
  import type { ProviderDraft, ProviderView } from "./lib/types";
  import "./styles/tokens.css";
  import "./styles/app.css";
  import "./styles/dialog.css";
  import "./styles/provider-card.css";

  const app = createViewState();
  let editor = $state<{ provider: ProviderView | null } | null>(null);
  let deleting = $state<ProviderView | null>(null);
  let dragIndex = $state<number | null>(null);
  let dragOverIndex = $state<number | null>(null);

  function shortPath(path: string): string {
    return path.length <= 46 ? path : `…${path.slice(-42)}`;
  }

  function providerById(id: string): ProviderView | null {
    return app.view?.providers.find((provider) => provider.id === id) ?? null;
  }

  function openAdd() {
    editor = { provider: null };
  }

  function openEdit(provider: ProviderView) {
    editor = { provider };
  }

  async function saveEditor(draft: ProviderDraft) {
    if (editor?.provider) {
      await app.updateProvider(draft);
    } else {
      await app.addProvider(draft);
    }
    editor = null;
  }

  async function confirmDelete() {
    if (!deleting) {
      return;
    }
    await app.deleteProvider(deleting.id);
    deleting = null;
  }

  function handleDragStart(index: number, event: DragEvent) {
    dragIndex = index;
    dragOverIndex = null;
    if (event.dataTransfer) {
      event.dataTransfer.effectAllowed = "move";
      event.dataTransfer.setData("text/plain", String(index));
    }
  }

  function handleDragOver(index: number, event: DragEvent) {
    event.preventDefault();
    if (event.dataTransfer) {
      event.dataTransfer.dropEffect = "move";
    }
    if (dragIndex !== null && dragIndex !== index) {
      dragOverIndex = index;
    }
  }

  function handleDrop(index: number) {
    const from = dragIndex;
    dragIndex = null;
    dragOverIndex = null;
    if (from === null || from === index) {
      return;
    }
    void app.reorderProvider(from, index);
  }

  function handleDragEnd() {
    dragIndex = null;
    dragOverIndex = null;
  }

  function move(index: number, offset: number, total: number) {
    const target = index + offset;
    if (target < 0 || target >= total) {
      return;
    }
    void app.reorderProvider(index, target);
  }

  onMount(() => {
    void app.start();
    return () => {
      void app.dispose();
    };
  });
</script>

<div class="shell">
  <Header
    lastUpdated={app.view?.lastUpdated ?? "正在加载…"}
    refreshing={app.view?.refreshing ?? app.loading}
    usingDemoData={app.view?.usingDemoData ?? false}
    onRefresh={app.refresh}
    onOpenFolder={app.openConfigFolder}
    onAdd={openAdd}
  />

  <main class="content">
    {#if app.loading}
      <p class="loading">正在读取配置…</p>
    {:else if app.error}
      <EmptyState
        configError={app.error}
        configPath={app.view?.configPath ?? ""}
      />
    {:else if app.view}
      {#if app.view.notice}
        <p class="notice">{app.view.notice}</p>
      {/if}
      {#if app.view.cards.length === 0}
        <EmptyState
          configError={app.view.configError}
          configPath={app.view.configPath}
        />
      {:else}
        {#if app.view.configError}
          <p class="notice">{app.view.configError}</p>
        {/if}
        <div class="card-list">
          {#each app.view.cards as card, index (card.providerId)}
            {@const provider = providerById(card.providerId)}
            <ProviderCard
              {card}
              {index}
              total={app.view.cards.length}
              editable={provider !== null}
              dragging={dragIndex === index}
              dragOver={dragOverIndex === index}
              onEdit={() => {
                if (provider) openEdit(provider);
              }}
              onDelete={() => {
                if (provider) deleting = provider;
              }}
              onMoveUp={() => move(index, -1, app.view?.cards.length ?? 0)}
              onMoveDown={() => move(index, 1, app.view?.cards.length ?? 0)}
              onDragStart={handleDragStart}
              onDragOver={handleDragOver}
              onDrop={handleDrop}
              onDragEnd={handleDragEnd}
            />
          {/each}
        </div>
      {/if}
    {/if}
  </main>

  <footer class="footer">
    <span>Rust 0.5 · Tauri</span>
    <span>{shortPath(app.view?.configPath ?? "")}</span>
  </footer>
</div>

{#if editor}
  <EditorDialog
    provider={editor.provider}
    templates={app.templates}
    onCancel={() => (editor = null)}
    onSave={saveEditor}
  />
{/if}

{#if deleting}
  <DeleteDialog
    provider={deleting}
    onCancel={() => (deleting = null)}
    onConfirm={confirmDelete}
  />
{/if}
