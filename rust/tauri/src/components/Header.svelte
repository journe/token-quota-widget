<script module lang="ts">
  import { MorphIcon } from "morphicons/svelte";
  import iconLoading from "@ktibow/iconset-material-symbols/progress-activity";
  import iconRefresh from "@ktibow/iconset-material-symbols/refresh-rounded";
  import { toMorphIcon } from "../lib/icons/morph";

  const refreshIcon = toMorphIcon(iconRefresh);
  const loadingIcon = toMorphIcon(iconLoading);
</script>

<script lang="ts">
  import { Button, Icon } from "m3-svelte";
  import iconAdd from "@ktibow/iconset-material-symbols/add-rounded";
  import iconFolder from "@ktibow/iconset-material-symbols/folder-open-rounded";

  interface Props {
    lastUpdated: string;
    refreshing: boolean;
    usingDemoData: boolean;
    onRefresh: () => void;
    onOpenFolder: () => void;
    onAdd: () => void;
  }

  let {
    lastUpdated,
    refreshing,
    usingDemoData,
    onRefresh,
    onOpenFolder,
    onAdd,
  }: Props = $props();
</script>

<header class="header">
  <div class="titles">
    <h1>Token 额度面板</h1>
    <p>{lastUpdated}</p>
    {#if usingDemoData}
      <span class="demo">演示数据 · 用于比较体积和视觉密度</span>
    {/if}
  </div>
  <div class="actions">
    <Button
      variant="tonal"
      size="s"
      square
      iconType="full"
      onclick={onRefresh}
      disabled={refreshing}
      title="刷新额度"
      aria-label="刷新额度"
    >
      <MorphIcon
        icon={refreshing ? loadingIcon : refreshIcon}
        size={20}
        reducedMotion="user"
        class={refreshing ? "spin" : undefined}
      />
    </Button>
    <Button
      variant="text"
      size="s"
      square
      iconType="full"
      onclick={onOpenFolder}
      title="打开配置目录"
      aria-label="打开配置目录"
    >
      <Icon icon={iconFolder} size={20} />
    </Button>
    <Button
      variant="filled"
      size="s"
      square
      iconType="full"
      onclick={onAdd}
      title="添加供应商"
      aria-label="添加供应商"
    >
      <Icon icon={iconAdd} size={20} />
    </Button>
  </div>
</header>

<style>
  .header {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 10px;
  }

  .titles {
    min-width: 0;
    flex: 1;
  }

  h1 {
    @apply --m3-title-large;
    margin: 0;
    overflow: hidden;
    color: var(--m3c-on-surface);
    font-weight: 600;
    line-height: 1.2;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  p {
    @apply --m3-body-small;
    margin: 2px 0 0;
    color: var(--m3c-on-surface-variant);
  }

  .demo {
    @apply --m3-label-small;
    display: inline-block;
    margin-top: 2px;
    color: var(--app-status-loading);
  }

  .actions {
    display: flex;
    align-items: center;
    gap: 4px;
    flex: none;
  }

  .actions :global(svg.spin) {
    animation: spin 800ms linear infinite;
    transform-origin: center;
  }

  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .actions :global(svg.spin) {
      animation: none;
    }
  }
</style>
