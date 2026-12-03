export interface UsageBarSegment {
  key: string;
  label: string;
  value: number;
  color: string;
}

export interface UsageBarItem {
  key: string;
  label: string;
  axisLabel?: string;
  total: number;
  segments: UsageBarSegment[];
  footer?: string | null;
}

export type UsageBarMode = "timeline" | "single";
