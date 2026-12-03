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
