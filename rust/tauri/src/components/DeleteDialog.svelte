<script lang="ts">
  import { Button, Dialog } from "m3-svelte";
  import { messageOf } from "../lib/errors";
  import type { ProviderView } from "../lib/types";

  interface Props {
    provider: ProviderView;
    onCancel: () => void;
    onConfirm: () => Promise<void>;
  }

  let { provider, onCancel, onConfirm }: Props = $props();
  let open = $state(true);
  let busy = $state(false);
  let error = $state<string | null>(null);

  async function confirm() {
    if (busy) {
      return;
    }
    busy = true;
    error = null;
    try {
      await onConfirm();
    } catch (cause) {
      error = messageOf(cause);
    } finally {
      busy = false;
    }
  }
</script>

<Dialog
  headline="删除供应商"
  bind:open
  closedby={busy ? "none" : "any"}
  onclose={onCancel}
>
  <p class="confirm-text">确定删除“{provider.name}”吗？</p>
  <p class="muted">删除后会立即写入配置文件。</p>
  {#if error}
    <p class="form-error" role="alert">{error}</p>
  {/if}

  {#snippet buttons()}
    <Button variant="text" onclick={onCancel} disabled={busy}>取消</Button>
    <Button
      variant="text"
      onclick={confirm}
      disabled={busy}
      style="color: var(--m3c-error)"
    >
      {busy ? "删除中…" : "删除"}
    </Button>
  {/snippet}
</Dialog>

<style>
  .confirm-text {
    @apply --m3-body-medium;
    margin: 0;
    color: var(--m3c-on-surface);
  }

  .muted {
    @apply --m3-body-small;
    margin: 4px 0 0;
    color: var(--m3c-on-surface-variant);
  }

  .form-error {
    @apply --m3-body-small;
    margin: 8px 0 0;
    color: var(--m3c-error);
  }
</style>