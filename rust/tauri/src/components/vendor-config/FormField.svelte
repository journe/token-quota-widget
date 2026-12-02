<script lang="ts">
  import { TextField } from "m3-svelte";
  import iconVisibility from "@ktibow/iconset-material-symbols/visibility-rounded";
  import iconVisibilityOff from "@ktibow/iconset-material-symbols/visibility-off-rounded";

  interface Props {
    label: string;
    value: string;
    type?: string;
    disabled?: boolean;
    required?: boolean;
    invalid?: boolean;
    helper?: string;
    errorText?: string;
    revealErrors?: boolean;
    revealable?: boolean;
    enter?: () => void;
  }

  let {
    label,
    value = $bindable(),
    type = "text",
    disabled = false,
    required = false,
    invalid = false,
    helper = "",
    errorText = "",
    revealErrors = false,
    revealable = false,
    enter,
  }: Props = $props();

  const id = $props.id();
  const messageId = `${id}-supporting`;
  let touched = $state(false);
  let revealed = $state(false);

  const showError = $derived(invalid && (touched || revealErrors));
  const labelText = $derived(required ? `${label} *` : label);
  const inputType = $derived(revealable && revealed ? "text" : type);
  const message = $derived(showError ? errorText : helper);
  const trailing = $derived(
    revealable
      ? {
          icon: revealed ? iconVisibilityOff : iconVisibility,
          "aria-label": revealed ? "隐藏密码" : "显示密码",
          title: revealed ? "隐藏密码" : "显示密码",
          onclick: () => (revealed = !revealed),
        }
      : undefined,
  );
</script>

<div class="field">
  <TextField
    label={labelText}
    type={inputType}
    bind:value
    {disabled}
    {required}
    error={showError}
    enter={enter}
    {trailing}
    aria-invalid={showError ? "true" : undefined}
    aria-describedby={message ? messageId : undefined}
    onblur={() => (touched = true)}
  />
  {#if message}
    <p
      id={messageId}
      class="supporting"
      class:error={showError}
      aria-live={showError ? "polite" : undefined}
    >
      {message}
    </p>
  {/if}
</div>

<style>
  .field {
    --m3-field-filled-shape: var(--m3-shape-medium);
    display: flex;
    flex-direction: column;
    width: 100%;
    min-width: 0;
  }

  .field :global(.m3-container) {
    width: 100%;
    min-width: 0;
  }

  .field :global(.m3-container > input),
  .field :global(.m3-container > .layer) {
    border-radius: var(--m3-field-filled-shape);
  }

  .field :global(.m3-container > .layer) {
    overflow: hidden;
  }

  .supporting {
    @apply --m3-body-small;
    margin: 4px 0 0;
    color: var(--m3c-on-surface-variant);
    line-height: 1.35;
  }

  .supporting.error {
    color: var(--m3c-error);
  }
</style>
