<script lang="ts">
  /** Работы, которые читатель защитил в «Обороне работы». Данные сервер хранит
   *  по первой победе на работе (`defence_wins`), «Тяжёлый» — отдельной отметкой. */
  import { onMount } from 'svelte';
  import { t, brandName } from '$lib/i18n';
  import { interact } from '$lib/analytics';
  import AppImage from '$lib/components/AppImage.svelte';
  import { api } from '$lib/api';
  import { authStore } from '$lib/stores/auth.svelte';
  import { userDesk } from '$lib/stores/user-desk.svelte';
  import { loadDefenceWorks, defenceHref, type DefenceWorks } from '$lib/world';
  import { PEST_KEY, weaponKey } from '$lib/defence/ui/view';
  import type { PestKind } from '$lib/defence/engine';
  import type { FigurineListItem } from '$lib/types/api';

  let found = $state<DefenceWorks | null>(null);
  // Стол профиля знает только работы из дел и отложенного, а защищённые работы
  // в них не входят: названия и фото читаются здесь же, одним запросом.
  let figs = $state(new Map<string, FigurineListItem>());

  onMount(() => {
    api
      .getAllFigurines()
      .then((all) => (figs = new Map(all.map((f) => [f.id, f]))))
      .catch(() => {});
    loadDefenceWorks(authStore.token)
      .then((w) => (found = w))
      .catch(() => {});
  });

  let won = $derived((found?.works ?? []).filter((w) => w.won || w.wonHard || w.bestEndless || w.bestStars || w.bestHardStars || w.bestHardWaves));
</script>

<svelte:head>
  <title>{$t('profileDefendedTitle')} — {$brandName}</title>
</svelte:head>

<h2 class="head">{$t('profileDefendedTitle')}</h2>

{#if found && found.bestiary.length}
  <p class="meta bestiary">
    {$t('profileDefendedPests')}:
    {found.bestiary.map(([k, n]) => `${PEST_KEY[k as PestKind] ? $t(PEST_KEY[k as PestKind]) : k} ${n}`).join(' · ')}
  </p>
{/if}

{#if found && found.weaponStats.length}
  {@const fav = found.weaponStats[0]}
  <p class="meta bestiary">
    {$t('profileDefendedWeapons')}:
    {$t('profileDefendedFavourite').replace('{name}', $t(weaponKey(fav.kind)))}
    ·
    {found.weaponStats
      .map((w) => $t('profileDefendedWeaponLine').replace('{name}', $t(weaponKey(w.kind))).replace('{k}', String(w.kills)).replace('{d}', String(w.bestDamage)))
      .join(' · ')}
  </p>
{/if}

{#if found && won.length === 0}
  <p class="pf-empty">{$t('profileDefendedEmpty')}</p>
  <a class="pf-link" href="/battles/defence" onclick={() => interact('world_link', 'profile_to_defence')}
    >{$t('profileDefendedGo')} →</a
  >
{:else if won.length > 0}
  <ul class="grid">
    {#each won as w (w.figurineId)}
      {@const item = figs.get(w.figurineId) ?? userDesk.figurineById.get(w.figurineId)}
      <li class="cell">
        <a
          class="thumb"
          href="/figurines/{item?.slug ?? w.figurineId}"
          aria-label={item?.name ?? w.figurineId}
          onclick={() => interact('world_link', 'defended_to_work')}
        >
          {#if item?.faceImageUrl}
            <AppImage src={item.faceImageUrl} thumbUrl={item.thumbUrl} alt={item.name} class="thumb-img" loading="lazy" />
          {:else}
            <span class="thumb-ph" aria-hidden="true">✦</span>
          {/if}
        </a>
        <div class="copy">
          <a class="name" href="/figurines/{item?.slug ?? w.figurineId}" onclick={() => interact('world_link', 'defended_to_work')}
            >{item?.name ?? w.figurineId}</a
          >
          <p class="meta">{w.wonHard ? $t('worldDefenceWonHard') : w.won ? $t('worldDefenceWon') : ''}</p>
          {#if w.bestStars}<p class="meta">{$t('profileDefendedStars').replace('{n}', String(w.bestStars))}</p>{/if}
          {#if w.bestHardWaves}<p class="meta">{$t('profileDefendedHardWaves').replace('{n}', String(w.bestHardWaves))}</p>{/if}
          {#if w.bestHardStars}<p class="meta">{$t('profileDefendedHardStars').replace('{n}', String(w.bestHardStars))}</p>{/if}
          {#if w.bestEndless}<p class="meta">{$t('profileDefendedEndless').replace('{n}', String(w.bestEndless))}</p>{/if}
          <p class="meta">
            <a class="again" href={defenceHref(w.figurineId)} onclick={() => interact('world_link', 'profile_to_defence')}
              >{$t('worldDefenceGo')} →</a
            >
          </p>
        </div>
      </li>
    {/each}
  </ul>
{/if}

<style>
  .head {
    margin: 0 0 1rem;
    font-family: var(--font-serif);
    font-size: 1.15rem;
    font-weight: 400;
    color: var(--color-ink-primary);
  }
  .grid {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(210px, 1fr));
    gap: 1rem;
  }
  .cell {
    display: flex;
    flex-direction: column;
    background: var(--color-canvas-raised);
    border: 1px solid var(--color-border-subtle);
  }
  .thumb {
    display: flex;
    align-items: center;
    justify-content: center;
    aspect-ratio: 4 / 5;
    overflow: hidden;
    background: var(--color-canvas-sunken);
  }
  .thumb :global(.thumb-img) { width: 100%; height: 100%; object-fit: cover; }
  .thumb-ph { color: var(--color-ink-tertiary); font-size: 1.2rem; }
  .copy { padding: 0.6rem 0.7rem 0.75rem; }
  .name {
    font-family: var(--font-serif);
    font-size: 1rem;
    line-height: 1.25;
    color: var(--color-ink-primary);
    text-decoration: none;
    overflow-wrap: anywhere;
  }
  .name:hover { color: var(--color-ember-deep); }
  .meta {
    margin: 0.25rem 0 0;
    font-family: var(--font-body);
    font-size: 0.75rem;
    color: var(--color-ink-tertiary);
  }
  .again { color: var(--color-ember-deep); text-decoration: none; }
  .again:hover { text-decoration: underline; }
.bestiary { margin: 0 0 1rem; }
</style>
