<script lang="ts">
  /** Шаг «Готово»: слева работа и режим, справа портреты отряда и бонусы состава. */
  import { t, lang } from '$lib/i18n';
  import type { TranslationKey } from '$lib/i18n';
  import { workName } from '$lib/workText';
  import type { BattleCard } from '$lib/types/api';
  import type { DefenceSession } from '$lib/defence/session.svelte';
  import { BONUS_KEY, BONUS_TEXT_KEY, MATERIAL_KEY, cardTitle } from '../view';
  import Stamp from './Stamp.svelte';
  import { bonusesFor } from './squadBonus';

  let { s }: { s: DefenceSession } = $props();

  const squad = $derived<BattleCard[]>(
    s.guest ? s.guestCards : s.picked.map((id) => s.ownCards.find((c) => c.id === id)).filter((c): c is BattleCard => !!c),
  );
  const bonuses = $derived(bonusesFor(squad).filter((b) => b.on));
  const condKey = (c: string) => `defenceCond${c[0].toUpperCase()}${c.slice(1)}` as TranslationKey;
  const c = $derived(s.chosen);
</script>

<div class="pg left">
  <h2>{$t('defenceWizReadyHeading')}</h2>
  <p class="sub">{$t('defenceWizReadyLead')}</p>
  <div class="scene" style:background-image={c?.item.faceImageUrl ? `url(${c.item.faceImageUrl})` : undefined}>
    <Stamp />
    <span class="badges">
      <span>{s.hard ? $t('defenceHard') : $t('defenceModeCalm')}</span>
      {#if s.endless}<span>{$t('defenceEndless')}</span>{/if}
      {#if s.condition}<span>{$t(condKey(s.condition))}</span>{/if}
    </span>
  </div>
  {#if c}<p class="sub"><b>{workName(c.item, $lang)}</b> · {$t(MATERIAL_KEY[c.w.material])}</p>{/if}
</div>

<div class="pg right">
  <h3>{$t('defenceSquadHeading')}</h3>
  <ul class="crew" style:grid-template-columns={`1.35fr${squad.length > 1 ? ` repeat(${squad.length - 1}, 1fr)` : ''}`}>
    {#each squad as m, i (m.id)}
      <li class:hero={i === 0}>
        <span class="portrait" style:background-image={m.artUrl ? `url(${m.artUrl})` : undefined}>
          {#if !m.artUrl}<span class="ini">{cardTitle(m, $lang).slice(0, 1)}</span>{/if}
        </span>
        <span class="role" class:helper={i > 0}>{i === 0 ? $t('defenceHero') : $t('defenceHelper')}</span>
        <b>{cardTitle(m, $lang)}</b>
        <small>{$t('defenceWizTipPower')} {m.power} · {$t('defenceWizTipHealth')} {m.health}</small>
      </li>
    {/each}
  </ul>

  <h3>{$t('defenceBonusHeading')}</h3>
  {#if bonuses.length}
    <ul class="bonuses">
      {#each bonuses as b (b.kind)}<li class="on" title={$t(BONUS_TEXT_KEY[b.kind])}>{$t(BONUS_KEY[b.kind])}</li>{/each}
    </ul>
  {:else}
    <p class="note">{$t('defenceWizBonusNone')}</p>
  {/if}
</div>
