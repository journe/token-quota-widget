<script lang="ts">
  interface Props {
    text: string;
  }

  let { text }: Props = $props();

  let container: HTMLSpanElement | undefined = $state();
  let segment: HTMLSpanElement | undefined = $state();
  let marquee = $state(false);

  $effect(() => {
    const element = container;
    const segmentElement = segment;
    // 读取 text，确保模型名变化后重新判断是否需要跑马灯
    void text;
    if (!element || !segmentElement) {
      return;
    }
    const check = () => {
      marquee = segmentElement.scrollWidth > element.clientWidth;
    };
    check();
    const observer = new ResizeObserver(check);
    observer.observe(element);
    return () => observer.disconnect();
  });
</script>

<span class="marquee" bind:this={container} title={text}>
  <span class="marquee-track" class:animate={marquee}>
    <span class="segment" bind:this={segment}>{text}</span>
    {#if marquee}
      <span class="segment" aria-hidden="true">{text}</span>
    {/if}
  </span>
</span>

<style>
  .marquee {
    display: block;
    min-width: 0;
    flex: 1;
    overflow: hidden;
    white-space: nowrap;
  }

  .marquee-track {
    display: inline-flex;
    gap: 24px;
    white-space: nowrap;
  }

  .marquee-track.animate {
    animation: marquee 8s linear infinite;
  }

  @keyframes marquee {
    from {
      transform: translateX(0);
    }

    to {
      transform: translateX(calc(-50% - 12px));
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .marquee-track.animate {
      animation: none;
    }
  }
</style>
