export type UsageRange = 1 | 7 | 30;
export type PeriodRange = 7 | 30 | "all";
export type CpaRange = PeriodRange;
export type OneTokenRange = PeriodRange;

const TIME_KEY_PREFIX = "token-quota:deepseek-usage-range:";
const CPA_KEY_PREFIX = "token-quota:cpa-usage-range:";
const ONETOKEN_KEY_PREFIX = "token-quota:onetoken-usage-range:";
const DEFAULT_USAGE_RANGE: UsageRange = 30;
const DEFAULT_CPA_RANGE: CpaRange = "all";
const DEFAULT_ONETOKEN_RANGE: OneTokenRange = 30;

function storage(): Storage | null {
  try {
    return typeof window === "undefined" ? null : window.localStorage;
  } catch {
    return null;
  }
}

function read(key: string): string | null {
  try {
    return storage()?.getItem(key) ?? null;
  } catch {
    return null;
  }
}

function write(key: string, value: string): void {
  try {
    storage()?.setItem(key, value);
  } catch {
    // 浏览器拒绝写入时继续使用内存状态，不阻断看板切换。
  }
}

export function loadUsageRange(providerId: string): UsageRange {
  const value = Number(read(TIME_KEY_PREFIX + providerId));
  return value === 1 || value === 7 || value === 30
    ? value
    : DEFAULT_USAGE_RANGE;
}

export function saveUsageRange(providerId: string, range: UsageRange): void {
  write(TIME_KEY_PREFIX + providerId, String(range));
}

export function loadCpaRange(providerId: string): CpaRange {
  const raw = read(CPA_KEY_PREFIX + providerId);
  if (raw === "all") {
    return "all";
  }
  const value = Number(raw);
  return value === 7 || value === 30 ? value : DEFAULT_CPA_RANGE;
}

export function saveCpaRange(providerId: string, range: CpaRange): void {
  write(CPA_KEY_PREFIX + providerId, String(range));
}

export function loadOneTokenRange(providerId: string): OneTokenRange {
  const raw = read(ONETOKEN_KEY_PREFIX + providerId);
  if (raw === "all") {
    return "all";
  }
  const value = Number(raw);
  return value === 7 || value === 30 ? value : DEFAULT_ONETOKEN_RANGE;
}

export function saveOneTokenRange(
  providerId: string,
  range: OneTokenRange,
): void {
  write(ONETOKEN_KEY_PREFIX + providerId, String(range));
}
