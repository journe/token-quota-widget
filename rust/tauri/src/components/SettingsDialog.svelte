<script lang="ts">
  import { untrack } from "svelte";
  import { Button, Dialog, TextField } from "m3-svelte";
  import { messageOf } from "../lib/errors";

  interface Props {
    interval: number;
    configPath: string;
    onCancel: () => void;
    onSave: (minutes: number) => Promise<void>;
    onOpenFolder: () => void;
  }

  let { interval, configPath, onCancel, onSave, onOpenFolder }: Props =
    $props();
  let open = $state(true);
  let value = $state(untrack(() => String(interval)));
  let busy = $state(false);
  let error = $state<string | null>(null);

  const minutes = $derived(Number(value));
  const valid = $derived(
    Number.isInteger(minutes) && minutes >= 1 && minutes <= 60,
  );

  async function submit() {
    if (busy) {
      return;
    }
    if (!valid) {
      error = "自动刷新间隔需为 1–60 之间的整数";
      return;
    }
    busy = true;
    error = null;
    try {
      await onSave(minutes);
    } catch (cause) {
      error = messageOf(cause);
    } finally {
      busy = false;
    }
  }
</script>

<Dialog
  headline="设置"
  bind:open
  closedby={busy ? "none" : "any"}
  onclose={onCancel}
>
  <div class="form">
    <TextField
      label="自动刷新间隔（分钟）"
      type="number"
      min="1"
      max="60"
      step="1"
      bind:value
      disabled={busy}
      error={!valid && value.trim() !== ""}
      enter={submit}
    />
    <p class="hint">允许 1–60 分钟，保存后立即生效。</p>

    <div class="config">
      <span class="label">配置文件</span>
      <code title={configPath}>{configPath}</code>
      <Button variant="text" size="s" onclick={onOpenFolder} disabled={busy}>
        打开配置目录
      </Button>
    </div>

    {#if error}
      <p class="error" role="alert">{error}</p>
    {/if}
  </div>

  {#snippet buttons()}
    <Button variant="text" onclick={onCancel} disabled={busy}>取消</Button>
    <Button variant="filled" onclick={submit} disabled={busy || !valid}>
      {busy ? "保存中…" : "保存"}
    </Button>
  {/snippet}
</Dialog>

<style>
  .form {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .form :global(.m3-container) {
    width: 100%;
  }

  .hint,
  .error {
    @apply --m3-body-small;
    margin: 0;
  }

  .hint {
    color: var(--m3c-on-surface-variant);
  }

  .error {
    color: var(--m3c-error);
  }

  .config {
    display: grid;
    gap: 4px;
    margin-top: 6px;
    padding-top: 10px;
    border-top: 1px solid var(--m3c-outline-variant);
  }

  .label {
    @apply --m3-label-small;
    color: var(--m3c-on-surface-variant);
  }

  code {
    @apply --m3-label-small;
    overflow: hidden;
    color: var(--m3c-on-surface);
    font-family: var(--m3-font-mono);
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
