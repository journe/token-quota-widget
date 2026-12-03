export type UsageRange = 1 | 7 | 30;

export const DEFAULT_USAGE_RANGE: UsageRange = 30;

const KEY_PREFIX = "token-quota:deepseek-usage-range:";

function storage(): Storage | null {
  try {
    return typeof window === "undefined" ? null : window.localStorage;
  } catch {
    return null;
  }
}

export function loadUsageRange(providerId: string): UsageRange {
  const value = Number(storage()?.getItem(KEY_PREFIX + providerId));
  return value === 1 || value === 7 || value === 30
    ? value
    : DEFAULT_USAGE_RANGE;
}

export function saveUsageRange(providerId: string, range: UsageRange): void {
  try {
    storage()?.setItem(KEY_PREFIX + providerId, String(range));
  } catch {
    // 浏览器拒绝写入时继续使用内存状态，不阻断看板切换。
  }
}