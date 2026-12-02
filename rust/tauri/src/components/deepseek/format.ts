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

export function moneyPrefix(currency: string | null): string {
  switch (currency?.toUpperCase()) {
    case "CNY":
    case "RMB":
      return "¥";
    case "USD":
      return "$";
    case "EUR":
      return "€";
    default:
      return currency ? `${currency} ` : "";
  }
}

export function formatMoney(value: number, prefix: string): string {
  const decimals = value > 0 && value < 0.01 ? 4 : 2;
  return `${prefix}${value.toFixed(decimals)}`;
}

export function shortDate(date: string): string {
  const [, month, day] = date.split("-");
  return `${Number(month)}/${Number(day)}`;
}

export function longDate(date: string): string {
  const [, month, day] = date.split("-");
  return `${Number(month)}月${Number(day)}日`;
}

function compact(value: number): string {
  const rounded = value >= 10 ? value.toFixed(0) : value.toFixed(1);
  return rounded.replace(/\.0$/, "");
}