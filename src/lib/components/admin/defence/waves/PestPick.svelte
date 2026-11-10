<script lang="ts">
  import { t } from '$lib/i18n';
  import type { PestKind } from '$lib/defence/types';
  import { PEST_KEY } from '$lib/defence/ui/view';
  import { COLORS, KINDS } from './model.svelte';

  let { value, label, onpick }: { value: PestKind; label: string; onpick: (k: PestKind) => void } = $props();
</script>

<div class="pp" role="radiogroup" aria-label={label}>
  {#each KINDS as k (k)}
    <button type="button" role="radio" aria-checked={value === k} class:on={value === k} style="--c: {COLORS[k]}" onclick={() => onpick(k)}>
      <i></i>{$t(PEST_KEY[k])}
    </button>
  {/each}
</div>

<style>
  .pp {
    display: flex;
    flex-wrap: wrap;
    gap: 0.3rem;
  }
  button {
    display: inline-flex;
    align-items: center;
    gap: 0.35rem;
    height: 2.2rem;
    padding: 0 0.65rem;
    border: 1px solid #d8c6b1;
    background: #fffaf2;
    font-size: 0.85rem;
    color: #34251c;
    cursor: pointer;
  }
  button:hover {
    border-color: var(--c);
  }
  i {
    width: 0.7rem;
    height: 0.7rem;
    border-radius: 50%;
    background: var(--c);
  }
  button.on {
    background: var(--c);
    border-color: var(--c);
    color: #fff;
  }
  button.on i {
    background: #fff;
  }
</style>
