export function formatTokens(value: number): string {
  if (!Number.isFinite(value) || value <= 0) {
    return "0";
  }
  if (value >= 1_000_000_000) {
    return `${compact(value / 1_000_000_000)}B`;
  }
  if (value >= 1_000_000) {
    return `${compact(value / 1_000_000)}M`;
  }
  if (value >= 1_000) {
    return `${compact(value / 1_000)}K`;
  }
  return String(Math.round(value));
}

function compact(value: number): string {
  const rounded = value >= 10 ? value.toFixed(0) : value.toFixed(1);
  return rounded.replace(/\.0$/, "");
}