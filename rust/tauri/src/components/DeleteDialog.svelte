<script lang="ts">
  import { onMount, tick } from "svelte";
  import { messageOf } from "../lib/errors";
  import type { ProviderView } from "../lib/types";

  interface Props {
    provider: ProviderView;
    onCancel: () => void;
    onConfirm: () => Promise<void>;
  }

  let { provider, onCancel, onConfirm }: Props = $props();
  let busy = $state(false);
  let error = $state<string | null>(null);
  let cancelButton = $state<HTMLButtonElement>();

  onMount(() => {
    void tick().then(() => cancelButton?.focus());
  });

  function handleKeydown(event: KeyboardEvent) {
    if (event.key === "Escape" && !busy) {
      event.preventDefault();
      onCancel();
    }
  }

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

<div class="dialog-backdrop" role="presentation" onkeydown={handleKeydown}>
  <div
    class="dialog dialog-compact"
    role="alertdialog"
    aria-modal="true"
    aria-labelledby="delete-title"
    aria-describedby="delete-description"
  >
    <h2 id="delete-title">删除供应商</h2>
    <p id="delete-description">确定删除“{provider.name}”吗？</p>
    <p class="muted">删除后会立即写入配置文件。</p>
    {#if error}
      <p class="form-error" role="alert">{error}</p>
    {/if}
    <div class="dialog-actions">
      <button class="danger" type="button" onclick={confirm} disabled={busy}>
        {busy ? "删除中…" : "删除"}
      </button>
      <button
        class="neutral"
        type="button"
        bind:this={cancelButton}
        onclick={onCancel}
        disabled={busy}
      >
        取消
      </button>
    </div>
  </div>
</div>