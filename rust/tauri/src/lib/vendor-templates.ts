import cpaLogo from "../assets/providers/cpa.webp";
import customLogo from "../assets/providers/custom.svg";
import deepSeekLogo from "../assets/providers/deepseek.svg";
import oneTokenLogo from "../assets/providers/onetoken.svg";
import zhipuLogo from "../assets/providers/zhipu.png";
import type { Template } from "./types";

export interface TemplateVisual {
  description: string;
  image: string;
  accent: string;
}

const VISUALS: Record<string, TemplateVisual> = {
  DeepSeek: {
    description: "余额与平台用量",
    image: deepSeekLogo,
    accent: "#c7a6ff",
  },
  OneToken: {
    description: "代理额度查询",
    image: oneTokenLogo,
    accent: "#5ee0e8",
  },
  ZaiCodingPlan: {
    description: "编程套餐限额",
    image: zhipuLogo,
    accent: "#8ab4ff",
  },
  CpaTokenUsage: {
    description: "本机 CPA 统计",
    image: cpaLogo,
    accent: "#ffbe6b",
  },
  Custom: {
    description: "自定义 JSON 接口",
    image: customLogo,
    accent: "#5cdb95",
  },
};

export function templateVisual(template: Template): TemplateVisual {
  return VISUALS[template.key] ?? VISUALS.Custom;
}