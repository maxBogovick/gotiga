<script lang="ts">
  import { t } from '$lib/i18n';
  import type { Side } from '$lib/defence/types';
  import { SIDE_KEY } from '$lib/defence/ui/view';

  let { value, label, onpick }: { value: Side; label: string; onpick: (s: Side) => void } = $props();
</script>

<div class="sp" role="radiogroup" aria-label={label}>
  <div class="room">
    {#each ['top', 'left', 'right', 'bottom'] as const as s (s)}
      <button type="button" role="radio" aria-checked={value === s} aria-label={$t(SIDE_KEY[s])} title={$t(SIDE_KEY[s])} class="{s}" class:on={value === s} onclick={() => onpick(s)}></button>
    {/each}
  </div>
  <span class="name">{$t(SIDE_KEY[value])}</span>
</div>

<style>
  .sp {
    display: inline-flex;
    align-items: center;
    gap: 0.5rem;
    height: 2.2rem;
  }
  .room {
    position: relative;
    width: 2.2rem;
    height: 2.2rem;
    border: 1px solid #c9b79e;
    background: #f4ead9;
  }
  button {
    position: absolute;
    border: 0;
    padding: 0;
    background: #dccab1;
    cursor: pointer;
  }
  button:hover {
    background: #c98f6f;
  }
  button.on {
    background: #c65f3c;
  }
  .top,
  .bottom {
    left: 4px;
    right: 4px;
    height: 0.55rem;
  }
  .left,
  .right {
    top: 4px;
    bottom: 4px;
    width: 0.55rem;
  }
  .top {
    top: 0;
  }
  .bottom {
    bottom: 0;
  }
  .left {
    left: 0;
  }
  .right {
    right: 0;
  }
  .name {
    min-width: 3.6rem;
    font-size: 0.9rem;
    color: #34251c;
  }
</style>
