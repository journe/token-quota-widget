export interface CustomJsonMapping {
  remainingPath: string | null;
  usedPath: string | null;
  totalPath: string | null;
  currencyPath: string | null;
  expiresAtPath: string | null;
}

export type CardStatus = "success" | "loading" | "error";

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

export interface Card {
  providerId: string;
  name: string;
  subtitle: string;
  amount: string;
  updated: string;
  status: CardStatus;
  badge: string;
  remainingPercent: number | null;
  quotaWindowRows: QuotaWindowRow[];
  usageRows: UsageRow[];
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
  mapping: CustomJsonMapping;
}

export interface ProviderDraft {
  id?: string | null;
  name: string;
  type: string;
  baseUrl: string;
  endpoint: string;
  apiKey?: string | null;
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
