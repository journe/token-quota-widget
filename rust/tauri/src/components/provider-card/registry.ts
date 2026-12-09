import type { Component } from "svelte";
import type { Card, CardVariant } from "../../lib/types";
import DefaultCardBody from "./bodies/DefaultCardBody.svelte";
import DeepSeekPlatformBody from "./bodies/DeepSeekPlatformBody.svelte";
import CpaUsageBody from "./bodies/CpaUsageBody.svelte";
import OnetokenUsageBody from "./bodies/OnetokenUsageBody.svelte";

export interface CardVariantDefinition {
  component: Component<{ card: Card }>;
  cardStyle?: string;
  tag?: string;
}

const USAGE_CARD_STYLE =
  "border: 1px solid color-mix(in srgb, var(--m3c-primary) 42%, transparent); background: linear-gradient(145deg, color-mix(in srgb, var(--m3c-primary-container) 34%, var(--m3c-surface-container-highest)), var(--m3c-surface-container-highest) 62%);";

export const cardVariants: Record<CardVariant, CardVariantDefinition> = {
  default: {
    component: DefaultCardBody,
  },
  "deepseek-platform": {
    component: DeepSeekPlatformBody,
    tag: "平台",
    cardStyle: USAGE_CARD_STYLE,
  },
  "cpa-usage": {
    component: CpaUsageBody,
    tag: "本机",
    cardStyle: USAGE_CARD_STYLE,
  },
  onetoken: {
    component: OnetokenUsageBody,
    tag: "中转",
    cardStyle: USAGE_CARD_STYLE,
  },
};
