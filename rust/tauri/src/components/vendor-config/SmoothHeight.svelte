<script lang="ts">
  import type { Snippet } from "svelte";

  interface Props {
    children: Snippet;
    duration?: number;
  }

  let { children, duration = 160 }: Props = $props();

  let viewport = $state<HTMLDivElement>();
  let content = $state<HTMLDivElement>();

  $effect(() => {
    const view = viewport;
    const inner = content;
    if (!view || !inner) return;

    let disposed = false;
    let animation: Animation | null = null;
    let generation = 0;
    let previousHeight = inner.getBoundingClientRect().height;
    view.style.height = `${previousHeight}px`;

    const observer = new ResizeObserver(() => {
      if (disposed) return;

      const nextHeight = inner.getBoundingClientRect().height;
      if (Math.abs(nextHeight - previousHeight) < 0.5) return;

      const currentHeight = view.getBoundingClientRect().height;
      animation?.cancel();
      previousHeight = nextHeight;
      const currentGeneration = ++generation;

      if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) {
        view.style.height = `${nextHeight}px`;
        view.style.overflow = "";
        return;
      }

      view.style.overflow = "hidden";
      animation = view.animate(
        [
          { height: `${currentHeight}px` },
          { height: `${nextHeight}px` },
        ],
        {
          duration,
          easing: "cubic-bezier(0.2, 0, 0, 1)",
        },
      );
      void animation.finished
        .catch(() => undefined)
        .finally(() => {
          if (disposed || currentGeneration !== generation) return;
          view.style.height = `${nextHeight}px`;
          view.style.overflow = "";
          animation = null;
        });
    });

    observer.observe(inner);

    return () => {
      disposed = true;
      generation += 1;
      observer.disconnect();
      animation?.cancel();
      view.style.height = "";
      view.style.overflow = "";
    };
  });
</script>

<div class="viewport" bind:this={viewport}>
  <div class="content" bind:this={content}>
    {@render children()}
  </div>
</div>

<style>
  .viewport,
  .content {
    width: 100%;
    min-width: 0;
  }
</style>