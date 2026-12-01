import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { AppView } from "./types";

export const events = {
  onRefreshStarted: (handler: () => void): Promise<UnlistenFn> =>
    listen("quota://refresh-started", () => handler()),
  onRefreshed: (handler: (view: AppView) => void): Promise<UnlistenFn> =>
    listen<AppView>("quota://refreshed", (event) => handler(event.payload)),
  onConfigChanged: (handler: (view: AppView) => void): Promise<UnlistenFn> =>
    listen<AppView>("quota://config-changed", (event) => handler(event.payload)),
  onNotice: (handler: (message: string) => void): Promise<UnlistenFn> =>
    listen<string>("quota://notice", (event) => handler(event.payload)),
  onDeepSeekPlatformToken: (handler: (token: string) => void): Promise<UnlistenFn> =>
    listen<string>("deepseek://platform-token", (event) => handler(event.payload)),
  onDeepSeekPlatformLoginClosed: (handler: () => void): Promise<UnlistenFn> =>
    listen("deepseek://platform-login-closed", () => handler()),
  onOpenSettings: (handler: () => void): Promise<UnlistenFn> =>
    listen("app://open-settings", () => handler()),
};
