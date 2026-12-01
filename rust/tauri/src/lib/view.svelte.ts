import type { UnlistenFn } from "@tauri-apps/api/event";
import { api } from "./api";
import { messageOf } from "./errors";
import { events } from "./events";
import type { AppView, ProviderDraft, Template } from "./types";

export function createViewState() {
  let view = $state<AppView | null>(null);
  let templates = $state<Template[]>([]);
  let loading = $state(true);
  let error = $state<string | null>(null);
  let unlisteners: UnlistenFn[] = [];

  async function load() {
    loading = true;
    error = null;
    try {
      view = await api.getAppView();
    } catch (cause) {
      error = messageOf(cause);
    } finally {
      loading = false;
    }
  }

  function apply(next: AppView) {
    view = next;
    error = null;
  }

  async function refresh() {
    try {
      await api.refreshNow();
    } catch (cause) {
      if (view) {
        view = { ...view, notice: messageOf(cause) };
      }
    }
  }

  async function openConfigFolder() {
    try {
      await api.openConfigFolder();
    } catch (cause) {
      if (view) {
        view = { ...view, notice: messageOf(cause) };
      }
    }
  }

  async function addProvider(draft: ProviderDraft) {
    apply(await api.addProvider(draft));
  }

  async function updateProvider(draft: ProviderDraft) {
    apply(await api.updateProvider(draft));
  }

  async function deleteProvider(id: string) {
    apply(await api.deleteProvider(id));
  }

  async function reorderProvider(from: number, to: number) {
    try {
      apply(await api.reorderProvider(from, to));
    } catch (cause) {
      const message = messageOf(cause);
      await load();
      if (view) {
        view = { ...view, notice: message };
      } else {
        error = message;
      }
    }
  }

  async function setRefreshInterval(minutes: number) {
    apply(await api.setRefreshInterval(minutes));
  }

  async function start() {
    if (unlisteners.length > 0) {
      return;
    }
    unlisteners = await Promise.all([
      events.onRefreshStarted(() => {
        if (view) {
          view = { ...view, refreshing: true };
        }
      }),
      events.onRefreshed((next) => apply(next)),
      events.onConfigChanged((next) => apply(next)),
      events.onNotice((message) => {
        if (view) {
          view = { ...view, notice: message };
        }
      }),
    ]);
    try {
      const [next, loadedTemplates] = await Promise.all([
        api.getAppView(),
        api.getProviderTemplates(),
      ]);
      view = next;
      templates = loadedTemplates;
    } catch (cause) {
      error = messageOf(cause);
    } finally {
      loading = false;
    }
    void refresh();
  }

  async function dispose() {
    const pending = unlisteners;
    unlisteners = [];
    await Promise.all(pending.map((unlisten) => unlisten()));
  }

  return {
    get view() {
      return view;
    },
    get templates() {
      return templates;
    },
    get loading() {
      return loading;
    },
    get error() {
      return error;
    },
    load,
    apply,
    refresh,
    openConfigFolder,
    addProvider,
    updateProvider,
    deleteProvider,
    reorderProvider,
    setRefreshInterval,
    start,
    dispose,
  };
}
