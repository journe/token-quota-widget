<script lang="ts">
  import type { UnlistenFn } from "@tauri-apps/api/event";
  import { onDestroy, onMount } from "svelte";
  import { Button } from "m3-svelte";
  import { api } from "../lib/api";
  import { messageOf } from "../lib/errors";
  import { events } from "../lib/events";
  import FormField from "./vendor-config/FormField.svelte";

  interface Props {
    value: string;
    disabled: boolean;
    hasSavedToken: boolean;
    revealErrors?: boolean;
    onEnter: () => void;
    onError: (message: string) => void;
  }

  let {
    value = $bindable(),
    disabled,
    hasSavedToken,
    revealErrors = false,
    onEnter,
    onError,
  }: Props = $props();

  let loginState = $state<"idle" | "waiting" | "received">("idle");
  let unlisteners: UnlistenFn[] = [];
  let disposed = false;

  function track(listener: Promise<UnlistenFn>) {
    void listener
      .then((unlisten) => {
        if (disposed) {
          void unlisten();
          return;
        }
        unlisteners.push(unlisten);
      })
      .catch(() => undefined);
  }

  onMount(() => {
    track(
      events.onDeepSeekPlatformToken((token) => {
        const cleaned = token.trim();
        if (cleaned === "") return;
        value = cleaned;
        loginState = "received";
      }),
    );
    track(
      events.onDeepSeekPlatformLoginClosed(() => {
        if (loginState === "waiting") {
          loginState = "idle";
        }
      }),
    );
  });

  onDestroy(() => {
    disposed = true;
    for (const unlisten of unlisteners) {
      void unlisten();
    }
    unlisteners = [];
    void api.closeDeepSeekLogin().catch(() => undefined);
  });

  async function startLogin() {
    if (disabled || loginState === "waiting") {
      return;
    }
    loginState = "waiting";
    try {
      await api.openDeepSeekLogin();
    } catch (cause) {
      loginState = "idle";
      onError(messageOf(cause));
    }
  }
</script>

<div class="token-field">
  <FormField
    label="平台 User Token（选填）"
    type="password"
    bind:value
    {disabled}
    {revealErrors}
    revealable
    enter={onEnter}
  />
  <div class="login-action">
    <Button
      variant="tonal"
      size="s"
      onclick={startLogin}
      disabled={disabled || loginState === "waiting"}
    >
      {loginState === "waiting" ? "等待登录…" : "登录并自动获取令牌"}
    </Button>
  </div>
  {#if loginState === "waiting"}
    <small>已打开内置登录窗口，登录成功后会自动填入令牌。</small>
  {:else if loginState === "received"}
    <small class="success">已获取平台令牌，请点击“保存”。</small>
  {:else if hasSavedToken}
    <small>已保存平台令牌；留空保持原值，填写后替换。</small>
  {:else}
    <small>与 API Key 至少填写一项；填写后优先展示平台 Token 用量与消费，仅保存于本机配置文件。</small>
  {/if}
</div>

<style>
  .token-field {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .login-action {
    display: flex;
    margin-top: 2px;
  }

  .login-action :global(.m3-container) {
    position: relative;
  }

  .login-action :global(.m3-container)::after {
    content: "";
    position: absolute;
    inset: -4px;
    border-radius: inherit;
  }

  small {
    @apply --m3-body-small;
    color: var(--m3c-on-surface-variant);
  }

  .success {
    color: var(--m3c-primary);
  }
</style>