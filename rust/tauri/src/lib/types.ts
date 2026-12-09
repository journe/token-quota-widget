export interface CustomJsonMapping {
  remainingPath: string | null;
  usedPath: string | null;
  totalPath: string | null;
  currencyPath: string | null;
  expiresAtPath: string | null;
}

export type CardStatus = "success" | "loading" | "error";
export type CardVariant =
  | "default"
  | "deepseek-platform"
  | "cpa-usage"
  | "onetoken";

export interface QuotaWindowRow {
  label: string;
  used: string;
  resetsAt: string;
}

export interface UsageRow {
  label: string;
  today: string;
  total: string;
}

export interface DailyUsage {
  date: string;
  input: number;
  output: number;
  total: number;
  cost: number | null;
}

export interface UsageChannel {
  name: string;
  input: number;
  output: number;
  total: number;
}

export interface CpaModelUsage {
  model: string;
  input: number;
  output: number;
  total: number;
}

export interface CpaUsagePoint {
  label: string;
  tooltip: string;
  input: number;
  output: number;
  total: number;
  models: CpaModelUsage[];
}

export interface CpaUsageRange {
  key: string;
  label: string;
  input: number;
  output: number;
  total: number;
  requests: number;
  channels: UsageChannel[];
  points: CpaUsagePoint[];
}

export interface Card {
  providerId: string;
  name: string;
  subtitle: string;
  amount: string;
  currency: string | null;
  updated: string;
  status: CardStatus;
  warning: string | null;
  badge: string;
  remainingPercent: number | null;
  variant: CardVariant;
  usageTotalLabel: string;
  quotaWindowRows: QuotaWindowRow[];
  usageRows: UsageRow[];
  dailyUsage: DailyUsage[];
  channels: UsageChannel[];
  cpaUsageRanges: CpaUsageRange[];
}

export interface AppView {
  cards: Card[];
  providers: ProviderView[];
  refreshing: boolean;
  lastUpdated: string;
  usingDemoData: boolean;
  configPath: string;
  configError: string | null;
  notice: string | null;
  refreshIntervalMinutes: number;
}

export interface ProviderView {
  id: string;
  name: string;
  type: string;
  baseUrl: string;
  endpoint: string;
  enabled: boolean;
  hasApiKey: boolean;
  hasUserToken: boolean;
  mapping: CustomJsonMapping;
}

export interface ProviderDraft {
  id?: string | null;
  name: string;
  type: string;
  baseUrl: string;
  endpoint: string;
  apiKey?: string | null;
  userToken?: string | null;
  enabled?: boolean | null;
  mapping: CustomJsonMapping;
}

export interface Template {
  key: string;
  label: string;
  type: string;
  baseUrl: string;
  endpoint: string;
  mapping: CustomJsonMapping;
}

export interface AppInfo {
  version: string;
  configPath: string;
}

export interface RefreshStarted {
  started: boolean;
}
