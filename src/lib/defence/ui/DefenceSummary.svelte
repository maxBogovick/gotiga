<script lang="ts">
  /** Итог партии на экране конца: что сделала каждая карта, кого побили и откуда
   *  пришёл урон. Числа считает движок на сервере из событий (`stats.rs`);
   *  здесь только показ. Старая партия без итога ничего не показывает. */
  import { t, lang, type TranslationKey } from '$lib/i18n';
  import type { BattleCard } from '$lib/types/api';
  import type { Action, DefenceState } from '$lib/defence/engine';
  import { ACTION_KEY, PEST_KEY, cardTitle } from './view';

  let { game, squadCards }: { game: DefenceState; squadCards: BattleCard[] } = $props();

  /** Порядок способностей в итоге — как в движке (`Action::index`). */
  const ACTIONS: Action[] = ['shot', 'area', 'throw', 'shield', 'heal', 'slow', 'dash'];

  const st = $derived(game.stats);
  const fxKey = (n: string) => `defenceFx${n[0].toUpperCase()}${n.slice(1)}` as TranslationKey;

  /** Способность, которой карта пользовалась чаще всего. */
  function favourite(used: number[] | undefined): Action | null {
    if (!used) return null;
    const max = Math.max(...used);
    return max > 0 ? ACTIONS[used.indexOf(max)] : null;
  }

  /** Взятый финал карты версии 2 — название, пока финалов нет — пусто. */
  function finishes(slot: number): string[] {
    const f = game.squad[slot];
    const fin = f?.card.finishes;
    if (!f || !fin) return [];
    return [0, 1, 2]
      .map((b) => {
        const pick = f.finish?.[b] ?? 0;
        const up = pick ? fin[b][pick - 1] : null;
        return up && up.kind === 'fx' ? $t(fxKey(up.slot)) : null;
      })
      .filter((x): x is string => !!x);
  }

  const killedTotal = $derived((st?.killed ?? []).reduce((n, [, c]) => n + c, 0));
</script>

{#if st && st.blows.length}
  <section class="sum" aria-labelledby="sum-title">
    <h3 id="sum-title" class="cap">{$t('defenceSummaryHeading')}</h3>
    <ul class="cards">
      {#each game.squad as f, i (i)}
        {@const fav = favourite(st.used[i])}
        {@const fin = finishes(i)}
        <li>
          <strong>{cardTitle(squadCards[i], $lang)}</strong>
          <span>{$t('defenceSummaryDamage')}: {st.blows[i] + st.abilities[i]} ({$t('defenceSummaryBlows')} {st.blows[i]}, {$t('defenceSummaryAbilities')} {st.abilities[i]})</span>
          <span>{$t('defenceSummaryKills')}: {st.kills[i]} · {$t('defenceSummaryTaken')}: {st.taken[i]}</span>
          <span>{$t('defenceSummarySteps')}: {f.taken[0] + f.taken[1] + f.taken[2]}{#if fin.length}{' · '}{fin.join(', ')}{/if}</span>
          {#if fav}<span>{$t('defenceSummaryFavourite').replace('{action}', $t(ACTION_KEY[fav]))}</span>{/if}
        </li>
      {/each}
    </ul>
    <p class="line">
      {$t('defenceSummaryKilled')}: {killedTotal}{#if st.killed.length}{' — '}{st.killed.map(([k, c]) => `${$t(PEST_KEY[k])} ${c}`).join(', ')}{/if}
    </p>
    <p class="line">
      {$t('defenceSummaryWorkLost')}: {st.workLost} · {$t('defenceSummaryHealed')}: {st.healed}{#if st.land}{' · '}{$t('defenceSummaryLand')}: {st.land}{/if}{#if st.reflections}{' · '}{$t('defenceSummaryReflections')}: {st.reflections}{/if}
    </p>
  </section>
{/if}

<style>
  .sum {
    margin: 0.8rem 0 0.4rem;
    text-align: left;
  }
  .cap {
    margin: 0 0 0.4rem;
    font-size: 0.75rem;
    letter-spacing: 0.1em;
    text-transform: uppercase;
    color: #8a6a55;
  }
  .cards {
    list-style: none;
    margin: 0 0 0.5rem;
    padding: 0;
    display: grid;
    gap: 0.5rem;
  }
  .cards li {
    display: grid;
    gap: 0.1rem;
    padding: 0.5rem 0.7rem;
    border: 1px solid #d8c6b1;
    border-radius: 0.5rem;
    background: rgba(255, 252, 246, 0.75);
    font-size: 0.85rem;
    color: #34251c;
  }
  .cards strong {
    font-family: 'Cormorant Garamond', Georgia, serif;
    font-size: 1.05rem;
    font-weight: 500;
  }
  .line {
    margin: 0.2rem 0;
    font-size: 0.85rem;
    color: #5b4636;
  }
</style>
