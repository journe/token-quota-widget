import type { UnlistenFn } from "@tauri-apps/api/event";
import { api } from "./api";
import { events } from "./events";
import type { AppView } from "./types";

function messageOf(cause: unknown): string {
  if (cause instanceof Error) {
    return cause.message;
  }
  return typeof cause === "string" ? cause : JSON.stringify(cause);
}

export function createViewState() {
  let view = $state<AppView | null>(null);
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
    await load();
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
    start,
    dispose,
  };
}