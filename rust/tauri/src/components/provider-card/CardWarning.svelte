<script lang="ts">
  let { warning }: { warning: string | null } = $props();
</script>

{#if warning}
  <p class="warning" role="status">{warning}</p>
{/if}

<style>
  .warning {
    @apply --m3-body-small;
    margin: 6px 0 0;
    color: var(--app-status-loading);
    line-height: 1.35;
  }
</style>