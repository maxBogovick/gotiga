<script lang="ts">
  // Уменьшенная схема волны для карточки шаблона: четыре дорожки, группы цветными полосами.
  import type { Group } from '$lib/defence/types';
  import { COLORS, GAP, SIDES, STEPS } from './model.svelte';

  let { groups }: { groups: Group[] } = $props();
  const end = $derived(Math.max(10 * STEPS, ...groups.map((x) => x.at + Math.max(0, x.count - 1) * GAP)) + 2 * STEPS);
</script>

<svg viewBox="0 0 100 25" preserveAspectRatio="none" aria-hidden="true">
  {#each SIDES as _, i (i)}<rect x="0" y={i * 6.25 + 0.4} width="100" height="5.4" fill="#f1e6d6" />{/each}
  {#each groups as x, i (i)}
    <rect
      x={(x.at / end) * 100}
      y={SIDES.indexOf(x.side) * 6.25 + 0.9}
      width={Math.max(2, ((Math.max(0, x.count - 1) * GAP) / end) * 100)}
      height="4.4"
      rx="0.8"
      fill={COLORS[x.kind]}
      opacity={x.speed === 100 ? 1 : 0.75}
    />
  {/each}
</svg>

<style>
  svg {
    display: block;
    width: 100%;
    height: 3.2rem;
  }
</style>
