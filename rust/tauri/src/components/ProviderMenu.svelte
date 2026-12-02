<script module lang="ts">
  import { MorphIcon } from "morphicons/svelte";
  import iconClose from "@ktibow/iconset-material-symbols/close-rounded";
  import iconMore from "@ktibow/iconset-material-symbols/more-vert";
  import { toMorphIcon } from "../lib/icons/morph";

  const moreIcon = toMorphIcon(iconMore);
  const closeIcon = toMorphIcon(iconClose);
</script>

<script lang="ts">
  import { Button, Menu, MenuItem } from "m3-svelte";
  import iconDelete from "@ktibow/iconset-material-symbols/delete-rounded";
  import iconDown from "@ktibow/iconset-material-symbols/arrow-downward-rounded";
  import iconEdit from "@ktibow/iconset-material-symbols/edit-rounded";
  import iconUp from "@ktibow/iconset-material-symbols/arrow-upward-rounded";
  import { menuNavigation } from "../lib/menu/navigation";

  const MENU_ENTER_MS = 180;
  const MENU_EXIT_MS = 140;

  interface Props {
    editable: boolean;
    index: number;
    total: number;
    onEdit: () => void;
    onDelete: () => void;
    onMoveUp: () => void;
    onMoveDown: () => void;
  }

  let {
    editable,
    index,
    total,
    onEdit,
    onDelete,
    onMoveUp,
    onMoveDown,
  }: Props = $props();

  let menuOpen = $state(false);
  let menuMounted = $state(false);
  let menuClosing = $state(false);
  let menuSession = $state(0);
  let menuWrap = $state<HTMLDivElement>();
  const menuId = $props.id();

  function openMenu() {
    menuMounted = true;
    menuOpen = true;
    menuClosing = false;
    menuSession += 1;
  }

  function closeMenu() {
    if (!menuOpen) {
      return;
    }
    menuOpen = false;
    menuClosing = true;
  }

  function toggleMenu() {
    if (menuOpen) {
      closeMenu();
    } else {
      openMenu();
    }
  }

  function finishClose(event: AnimationEvent) {
    if (event.target !== event.currentTarget || !menuClosing) {
      return;
    }
    menuMounted = false;
    menuClosing = false;
  }

  const menuNav = $derived({
    onClose: closeMenu,
    getTrigger: () => menuWrap?.querySelector("button") ?? null,
  });

  function handleWindowClick(event: MouseEvent) {
    if (menuOpen && menuWrap && !menuWrap.contains(event.target as Node)) {
      closeMenu();
    }
  }

  function choose(action: () => void) {
    closeMenu();
    action();
  }
</script>

<svelte:window onclick={handleWindowClick} />

<div class="menu-wrap" bind:this={menuWrap}>
  <Button
    variant="text"
    size="xs"
    square
    iconType="full"
    onclick={toggleMenu}
    aria-label="供应商操作"
    aria-haspopup="menu"
    aria-expanded={menuOpen}
    aria-controls={menuMounted ? menuId : undefined}
    title="供应商操作"
  >
    <MorphIcon
      icon={menuOpen ? closeIcon : moreIcon}
      size={18}
      reducedMotion="user"
    />
  </Button>
  {#if menuMounted}
    {#key menuSession}
      <div
        class="menu"
        class:closing={menuClosing}
        id={menuId}
        role="menu"
        style={`--menu-enter-ms: ${MENU_ENTER_MS}ms; --menu-exit-ms: ${MENU_EXIT_MS}ms`}
        use:menuNavigation={menuNav}
        onanimationend={finishClose}
      >
        <Menu>
          {#if editable}
            <MenuItem icon={iconEdit} onclick={() => choose(onEdit)}>编辑</MenuItem>
          {/if}
          <MenuItem
            icon={iconUp}
            disabled={index === 0}
            onclick={() => choose(onMoveUp)}
          >
            上移
          </MenuItem>
          <MenuItem
            icon={iconDown}
            disabled={index === total - 1}
            onclick={() => choose(onMoveDown)}
          >
            下移
          </MenuItem>
          <MenuItem icon={iconDelete} onclick={() => choose(onDelete)}>删除</MenuItem>
        </Menu>
      </div>
    {/key}
  {/if}
</div>

<style>
  .menu-wrap {
    position: relative;
    flex: none;
  }

  .menu-wrap :global(button.m3-container.text) {
    color: var(--m3c-on-surface-variant);
  }

  .menu-wrap :global(button.m3-container)::before {
    inset: -8px;
  }

  .menu-wrap :global(button.m3-container[aria-expanded="true"]) {
    border-radius: var(--m3-shape-small);
  }

  .menu-wrap :global(button.m3-container[aria-expanded="true"])::after {
    opacity: 0.1;
  }

  .menu {
    position: absolute;
    top: calc(100% + 2px);
    right: 0;
    z-index: 30;
    --m3-menu-shape: var(--m3-shape-medium);
    transform-origin: top right;
    animation: menu-in var(--menu-enter-ms)
      var(--m3-timing-function-emphasized-decel);
    will-change: opacity, transform;
  }

  .menu.closing {
    pointer-events: none;
    animation: menu-out var(--menu-exit-ms)
      var(--m3-timing-function-emphasized-accel) forwards;
  }

  .menu :global(.m3-container) {
    overflow: hidden;
  }

  @keyframes menu-in {
    from {
      opacity: 0;
      transform: translateY(-4px) scale(0.8);
    }

    to {
      opacity: 1;
      transform: translateY(0) scale(1);
    }
  }

  @keyframes menu-out {
    from {
      opacity: 1;
      transform: translateY(0) scale(1);
    }

    to {
      opacity: 0;
      transform: translateY(4px) scale(0.8);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .menu,
    .menu.closing {
      animation-duration: 1ms;
    }
  }
</style>