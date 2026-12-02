<script lang="ts">
  import { untrack } from "svelte";

  interface Props {
    percent: number | null;
    label?: string;
    width?: number | string;
    height?: number;
    radius?: number;
    color?: string;
    trackColor?: string;
    particleCount?: number;
    animated?: boolean;
    transitionMs?: number;
  }

  let {
    percent,
    label = "进度",
    width = "100%",
    height = 22,
    radius = 8,
    color = "var(--m3c-primary, #5cc98a)",
    trackColor = "#1a1c21",
    particleCount = 90,
    animated = true,
    transitionMs = 500,
  }: Props = $props();

  const safeHeight = $derived(Math.max(2, finite(height, 22)));
  const safeRadius = $derived(Math.max(0, finite(radius, 8)));
  const value = $derived(
    percent === null || !Number.isFinite(percent)
      ? 0
      : Math.min(100, Math.max(0, percent)),
  );
  const outerRadius = $derived(
    Math.min(safeRadius, safeHeight / 2),
  );
  const innerRadius = $derived(
    Math.max(0, Math.min(safeRadius - 1, (safeHeight - 2) / 2)),
  );
  const cssWidth = $derived(
    typeof width === "number"
      ? `${Math.max(0, finite(width, 0))}px`
      : width,
  );
  const transition = $derived(Math.max(0, finite(transitionMs, 500)));
  let full = $state(untrack(() => value >= 100));

  $effect(() => {
    if (value < 100) {
      full = false;
      return;
    }
    if (full) {
      return;
    }
    const timer = setTimeout(() => {
      full = true;
    }, animated ? transition : 0);
    return () => clearTimeout(timer);
  });

  const particles = $derived(
    createParticles(
      Math.max(0, Math.round(finite(particleCount, 0))),
      safeHeight,
    ),
  );

  function finite(value: number, fallback: number) {
    return Number.isFinite(value) ? value : fallback;
  }

  function createParticles(count: number, height: number) {
    let seed = 0x2f6e2b1;
    const random = () => {
      seed = (seed + 0x6d2b79f5) | 0;
      let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
      t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
      return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
    };
    const rows = Math.max(1, Math.min(6, Math.round(height / 8)));
    const columns = Math.max(1, Math.ceil(count / rows));
    const dot = Math.max(0.8, Math.min(1.8, height / 16));
    return Array.from({ length: count }, (_, index) => {
      const column = index % columns;
      const row = Math.floor(index / columns);
      return {
        x: ((column + random() * 0.8 + 0.1) / columns) * 100,
        y: ((row + random() * 0.8 + 0.1) / rows) * 100,
        size: dot * (0.7 + random() * 0.7),
        delay: -random() * 3.2,
        duration: 1.7 + random() * 2.4,
        peak: 0.35 + random() * 0.65,
      };
    });
  }
</script>

<div
  class="meter"
  class:no-motion={!animated}
  class:full={full}
  style={`--meter-width: ${cssWidth}; --meter-height: ${safeHeight}px; --meter-radius: ${outerRadius}px; --meter-inner-radius: ${innerRadius}px; --meter-color: ${color}; --meter-track: ${trackColor}; --meter-fill: ${value}%; --meter-transition: ${transition}ms`}
  role="progressbar"
  aria-label={label}
  aria-valuemin={0}
  aria-valuemax={100}
  aria-valuenow={percent === null ? undefined : value}
>
  <div class="track">
    <span class="grain base" aria-hidden="true"></span>
    {#if value > 0}
      <span class="fill" aria-hidden="true"></span>
      <span class="particles" aria-hidden="true">
        {#each particles as particle}
          <span
            class="particle"
            style={`--x: ${particle.x}%; --y: ${particle.y}%; --size: ${particle.size}px; --delay: ${particle.delay}s; --duration: ${particle.duration}s; --peak: ${particle.peak}`}
          ></span>
        {/each}
      </span>
      <span class="edge" aria-hidden="true"></span>
    {/if}
  </div>
</div>

<style>
  .meter {
    width: var(--meter-width);
    --meter-edge: color-mix(in srgb, var(--meter-color) 45%, white 55%);
  }

  .track {
    position: relative;
    width: 100%;
    height: var(--meter-height);
    overflow: hidden;
    border: 1px solid #2e3139;
    border-radius: var(--meter-radius);
    background: linear-gradient(
      180deg,
      var(--meter-track),
      color-mix(in srgb, var(--meter-track) 90%, black)
    );
    box-shadow: inset 0 1px 6px rgb(0 0 0 / 38%);
  }

  .grain {
    position: absolute;
    inset: 0;
    background-image: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='3' height='3'%3E%3Crect x='0.7' y='0.7' width='1.6' height='1.6' rx='0.3' fill='%23969ea8' fill-opacity='0.10'/%3E%3C/svg%3E");
    background-size: 3px 3px;
    pointer-events: none;
  }

  .fill {
    position: absolute;
    inset: 0 auto 0 0;
    width: var(--meter-fill);
    border-radius: var(--meter-inner-radius) 1px 1px var(--meter-inner-radius);
    background: linear-gradient(
      180deg,
      color-mix(in srgb, var(--meter-color) 8%, transparent),
      color-mix(in srgb, var(--meter-color) 32%, transparent)
    );
    box-shadow:
      inset 0 0 0 1px color-mix(in srgb, var(--meter-color) 72%, white 10%),
      inset 0 -6px 10px color-mix(in srgb, var(--meter-color) 10%, transparent);
    transition: width var(--meter-transition)
      cubic-bezier(0.2, 0.8, 0.2, 1);
  }

  .fill::before {
    position: absolute;
    top: 1px;
    right: 2px;
    left: 2px;
    height: 1px;
    background: rgb(255 255 255 / 12%);
    content: "";
  }

  .particles {
    position: absolute;
    inset: 0;
    overflow: hidden;
    clip-path: inset(0 calc(100% - var(--meter-fill)) 0 0 round var(--meter-inner-radius));
    pointer-events: none;
    transition: clip-path var(--meter-transition)
      cubic-bezier(0.2, 0.8, 0.2, 1);
  }

  .particle {
    position: absolute;
    top: var(--y);
    left: var(--x);
    width: var(--size);
    height: var(--size);
    border-radius: 50%;
    background: color-mix(in srgb, var(--meter-color) 48%, white 52%);
    box-shadow:
      0 0 3px color-mix(in srgb, var(--meter-color) 80%, transparent),
      0 0 7px color-mix(in srgb, var(--meter-color) 30%, transparent);
    opacity: 0;
    animation: twinkle var(--duration) ease-in-out infinite;
    animation-delay: var(--delay);
  }

  @keyframes twinkle {
    0%,
    100% {
      opacity: 0.08;
      transform: translateY(0) scale(0.75);
    }
    50% {
      opacity: var(--peak);
      transform: translateY(-1px) scale(1.15);
    }
  }

  .edge {
    position: absolute;
    top: 1px;
    bottom: 1px;
    left: calc(var(--meter-fill) - 1.5px);
    width: 1.6px;
    border-radius: 999px;
    background: var(--meter-edge);
    box-shadow:
      0 0 4px color-mix(in srgb, var(--meter-color) 80%, transparent),
      0 0 10px color-mix(in srgb, var(--meter-color) 38%, transparent);
    transition: left var(--meter-transition)
      cubic-bezier(0.2, 0.8, 0.2, 1);
  }

  .full .fill {
    border-top-right-radius: var(--meter-inner-radius);
    border-bottom-right-radius: var(--meter-inner-radius);
  }

  .full .edge {
    top: 0;
    right: 0;
    bottom: 0;
    left: auto;
    width: calc(var(--meter-inner-radius) + 2px);
    border: 0;
    border-right: 1.6px solid var(--meter-edge);
    border-radius: 0 var(--meter-inner-radius) var(--meter-inner-radius) 0;
    background: transparent;
    box-shadow: none;
    filter:
      drop-shadow(
        0 0 4px color-mix(in srgb, var(--meter-color) 80%, transparent)
      )
      drop-shadow(
        0 0 10px color-mix(in srgb, var(--meter-color) 38%, transparent)
      );
    transition: none;
  }

  .no-motion .fill,
  .no-motion .particles,
  .no-motion .edge {
    transition: none;
  }

  .no-motion .particle {
    opacity: var(--peak);
    animation: none;
  }

</style>
