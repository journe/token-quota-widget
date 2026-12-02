import { svgToIcon } from "morphicons/adapters";
import type { IconInput } from "morphicons/svelte";

interface IconifyData {
  width?: number;
  height?: number;
  body: string;
}

export function toMorphIcon(icon: IconifyData): IconInput {
  const width = icon.width ?? 24;
  const height = icon.height ?? 24;
  const viewBox = `0 0 ${width} ${height}`;
  return svgToIcon(
    `<svg xmlns="http://www.w3.org/2000/svg" viewBox="${viewBox}">${icon.body}</svg>`,
  );
}