import type { UsageBarItem, UsageBarSegment } from "./types";

export interface Particle {
  x: number;
  y: number;
  size: number;
  delay: number;
  duration: number;
  peak: number;
}

export function buildParticleMap(
  items: UsageBarItem[],
  maxTotal: number,
): Map<string, Particle[]> {
  const map = new Map<string, Particle[]>();
  for (const item of items) {
    if (item.total <= 0) {
      continue;
    }
    const barCount = Math.max(
      3,
      Math.min(14, Math.round((item.total / Math.max(1, maxTotal)) * 14)),
    );
    for (const segment of item.segments) {
      if (segment.value <= 0) {
        continue;
      }
      const ratio = segment.value / item.total;
      const count = Math.max(1, Math.round(barCount * ratio));
      const key = particleKey(item, segment);
      map.set(key, createParticles(key, count));
    }
  }
  return map;
}

export function particlesFor(
  map: Map<string, Particle[]>,
  item: UsageBarItem,
  segment: UsageBarSegment,
): Particle[] {
  return map.get(particleKey(item, segment)) ?? [];
}

export function particleKey(
  item: UsageBarItem,
  segment: UsageBarSegment,
): string {
  return `${item.key}:${segment.key}`;
}

export function particleStyle(particle: Particle): string {
  return `--x: ${particle.x}%; --y: ${particle.y}%; --size: ${particle.size}px; --delay: ${particle.delay}s; --duration: ${particle.duration}s; --peak: ${particle.peak}`;
}

function createParticles(seedText: string, count: number): Particle[] {
  let seed = seedFrom(seedText) || 1;
  const random = () => {
    seed = (seed + 0x6d2b79f5) | 0;
    let value = Math.imul(seed ^ (seed >>> 15), 1 | seed);
    value = (value + Math.imul(value ^ (value >>> 7), 61 | value)) ^ value;
    return ((value ^ (value >>> 14)) >>> 0) / 4294967296;
  };
  return Array.from({ length: count }, () => ({
    x: 10 + random() * 80,
    y: 6 + random() * 88,
    size: 0.7 + random() * 1.1,
    delay: -random() * 4,
    duration: 1.8 + random() * 2.6,
    peak: 0.25 + random() * 0.55,
  }));
}

function seedFrom(text: string): number {
  let seed = 0x811c9dc5;
  for (let index = 0; index < text.length; index += 1) {
    seed ^= text.charCodeAt(index);
    seed = Math.imul(seed, 0x01000193);
  }
  return seed >>> 0;
}