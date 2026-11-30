import type { CustomJsonMapping, ProviderView, Template } from "./types";

export function blankMapping(): CustomJsonMapping {
  return {
    remainingPath: null,
    usedPath: null,
    totalPath: null,
    currencyPath: null,
    expiresAtPath: null,
  };
}

export function detectTemplate(
  provider: ProviderView | null,
  templates: Template[],
): Template | null {
  if (!provider) {
    return templates.find((template) => template.key === "Custom") ?? templates[0] ?? null;
  }
  const preset = templates.find(
    (template) => template.key !== "Custom" && matchesPreset(provider, template),
  );
  return preset ?? templates.find((template) => template.key === "Custom") ?? templates[0] ?? null;
}

function matchesPreset(provider: ProviderView, template: Template): boolean {
  if (provider.type !== template.type || provider.baseUrl !== template.baseUrl) {
    return false;
  }
  if (template.key !== "DeepSeek") {
    return true;
  }
  return (
    provider.endpoint === template.endpoint &&
    provider.mapping.remainingPath === template.mapping.remainingPath
  );
}