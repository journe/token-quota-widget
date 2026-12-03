<script lang="ts">
  import type { UnlistenFn } from "@tauri-apps/api/event";
  import { onMount } from "svelte";
  import { flip } from "svelte/animate";
  import AddProviderDialog from "./components/vendor-config/AddProviderDialog.svelte";
  import DeleteDialog from "./components/DeleteDialog.svelte";
  import EditProviderDialog from "./components/vendor-config/EditProviderDialog.svelte";
  import EmptyState from "./components/EmptyState.svelte";
  import Header from "./components/Header.svelte";
  import ProviderCard from "./components/provider-card/ProviderCard.svelte";
  import SettingsDialog from "./components/SettingsDialog.svelte";
  import { createCardDrag, DRAG_FLIP_MS } from "./lib/card-drag/controller.svelte";
  import { events } from "./lib/events";
  import { smoothWheel } from "./lib/smooth-wheel";
  import { detectTemplate } from "./lib/templates";
  import { templateVisual } from "./lib/vendor-templates";
  import { createViewState } from "./lib/view.svelte";
  import type { ProviderDraft, ProviderView } from "./lib/types";

  const app = createViewState();
  const drag = createCardDrag((from, to) => app.reorderProvider(from, to));
  let adding = $state(false);
  let editing = $state<ProviderView | null>(null);
  let deleting = $state<ProviderView | null>(null);
  let listEl = $state<HTMLDivElement>();
  let settingsOpen = $state(false);
  let settingsUnlisten: UnlistenFn | null = null;
  let disposed = false;

  const cards = $derived.by(() => {
    const all = app.view?.cards ?? [];
    const preview = drag.previewIds;
    if (!drag.draggingId || preview.length === 0) {
      return all;
    }
    const byId = new Map(all.map((card) => [card.providerId, card]));
    const ordered = preview.flatMap((id) => {
      const card = byId.get(id);
      return card ? [card] : [];
    });
    const known = new Set(preview);
    return [
      ...ordered,
      ...all.filter((card) => !known.has(card.providerId)),
    ];
  });

  function shortPath(path: string): string {
    return path.length <= 46 ? path : `…${path.slice(-42)}`;
  }

  function providerById(id: string): ProviderView | null {
    return app.view?.providers.find((provider) => provider.id === id) ?? null;
  }

  function iconFor(provider: ProviderView | null): string | null {
    if (!provider) {
      return null;
    }
    const template = detectTemplate(provider, app.templates);
    return template ? templateVisual(template).image : null;
  }

  function openAdd() {
    editing = null;
    adding = true;
  }

  function openEdit(provider: ProviderView) {
    adding = false;
    editing = provider;
  }

  async function saveAdded(draft: ProviderDraft) {
    await app.addProvider(draft);
  }

  async function saveEdited(draft: ProviderDraft) {
    await app.updateProvider(draft);
  }

  async function confirmDelete() {
    if (!deleting) {
      return;
    }
    await app.deleteProvider(deleting.id);
    deleting = null;
  }

  function move(index: number, offset: number, total: number) {
    const target = index + offset;
    if (target < 0 || target >= total) {
      return;
    }
    void app.reorderProvider(index, target);
  }

  async function saveSettings(minutes: number) {
    await app.setRefreshInterval(minutes);
    settingsOpen = false;
  }

  onMount(() => {
    void app.start();
    void events
      .onOpenSettings(() => {
        settingsOpen = true;
      })
      .then((unlisten) => {
        if (disposed) {
          void unlisten();
          return;
        }
        settingsUnlisten = unlisten;
      })
      .catch(() => undefined);

    return () => {
      disposed = true;
      void settingsUnlisten?.();
      settingsUnlisten = null;
      drag.dispose();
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

  <main class="content" use:smoothWheel>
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
        <div class="card-list" role="list" bind:this={listEl}>
          {#each cards as card, index (card.providerId)}
            {@const provider = providerById(card.providerId)}
            {@const icon = iconFor(provider)}
            <div
              class="card-slot"
              class:placeholder={drag.draggingId === card.providerId}
              data-provider-id={card.providerId}
              role="listitem"
              animate:flip={{ duration: DRAG_FLIP_MS }}
            >
              <ProviderCard
                {card}
                {icon}
                {index}
                total={cards.length}
                editable={provider !== null}
                dragging={drag.draggingId === card.providerId}
                onEdit={() => {
                  if (provider) openEdit(provider);
                }}
                onDelete={() => {
                  if (provider) deleting = provider;
                }}
                onMoveUp={() => move(index, -1, cards.length)}
                onMoveDown={() => move(index, 1, cards.length)}
                onDragStart={(event) => {
                  if (listEl) drag.begin(event, card.providerId, listEl);
                }}
              />
            </div>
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

{#if adding}
  <AddProviderDialog
    providers={app.view?.providers ?? []}
    templates={app.templates}
    onCancel={() => (adding = false)}
    onSave={saveAdded}
  />
{/if}

{#if editing}
  <EditProviderDialog
    provider={editing}
    templates={app.templates}
    onCancel={() => (editing = null)}
    onSave={saveEdited}
  />
{/if}

{#if deleting}
  <DeleteDialog
    provider={deleting}
    onCancel={() => (deleting = null)}
    onConfirm={confirmDelete}
  />
{/if}

{#if settingsOpen}
  <SettingsDialog
    interval={app.view?.refreshIntervalMinutes ?? 5}
    configPath={app.view?.configPath ?? ""}
    onCancel={() => (settingsOpen = false)}
    onSave={saveSettings}
    onOpenFolder={app.openConfigFolder}
  />
{/if}

<style>
  .card-slot {
    border-radius: var(--m3-shape-medium);
    transition:
      background-color 160ms ease,
      box-shadow 160ms ease;
  }

  .card-slot.placeholder {
    background: color-mix(in srgb, var(--m3c-primary) 7%, transparent);
    box-shadow: inset 0 0 0 1px
      color-mix(in srgb, var(--m3c-primary) 22%, transparent);
  }
</style>
