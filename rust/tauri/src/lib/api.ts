import { invoke } from "@tauri-apps/api/core";
import type {
  AppInfo,
  AppView,
  DailyUsage,
  ProviderDraft,
  RefreshStarted,
  Template,
} from "./types";

export const api = {
  getAppView: () => invoke<AppView>("get_app_view"),
  refreshNow: () => invoke<RefreshStarted>("refresh_now"),
  loadArchiveUsage: (providerId: string) =>
    invoke<DailyUsage[]>("load_archive_usage", { providerId }),
  addProvider: (draft: ProviderDraft) =>
    invoke<AppView>("add_provider", { draft }),
  updateProvider: (draft: ProviderDraft) =>
    invoke<AppView>("update_provider", { draft }),
  deleteProvider: (id: string) => invoke<AppView>("delete_provider", { id }),
  reorderProvider: (from: number, to: number) =>
    invoke<AppView>("reorder_provider", { from, to }),
  setRefreshInterval: (minutes: number) =>
    invoke<AppView>("set_refresh_interval", { minutes }),
  openConfigFolder: () => invoke<void>("open_config_folder"),
  openDeepSeekLogin: () => invoke<void>("open_deepseek_login"),
  closeDeepSeekLogin: () => invoke<void>("close_deepseek_login"),
  getProviderTemplates: () => invoke<Template[]>("get_provider_templates"),
  getAppInfo: () => invoke<AppInfo>("get_app_info"),
};
