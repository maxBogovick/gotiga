<script lang="ts">
  /** Шаг «Отряд»: слева слоты героя и помощников, справа сетка значков своих карт.
   *  Нажимаете слот, затем карту: карта встаёт в этот слот и заменяет стоявшую; карта из другого
   *  слота меняется с ним местами. Наведение на значок открывает окно карты (`CardTip`). */
  import { t, lang } from '$lib/i18n';
  import { sfx } from '$lib/sfx';
  import type { BattleCard } from '$lib/types/api';
  import type { DefenceSession } from '$lib/defence/session.svelte';
  import { BONUS_KEY, BONUS_TEXT_KEY, cardTitle } from '../view';
  import CardTip from './CardTip.svelte';
  import { bonusesFor, isRanged } from './squadBonus';

  let { s, loginHref }: { s: DefenceSession; loginHref: string } = $props();

  const SIZE_KEY = ['defenceWizSize1', 'defenceWizSize2', 'defenceWizSize3'] as const;

  /** Карты в слотах по порядку: у гостя готовый отряд, у игрока выбранные. */
  const squad = $derived<BattleCard[]>(
    s.guest ? s.guestCards : s.picked.map((id) => s.ownCards.find((c) => c.id === id)).filter((c): c is BattleCard => !!c),
  );
  const bonuses = $derived(bonusesFor(squad));
  const pool = $derived(s.guest ? s.guestCards : s.ownCards);

  /** Выбранный слот: в него встанет следующая нажатая карта. */
  let slot = $state(0);
  const active = $derived(Math.min(slot, s.squadSize - 1));

  let tip = $state<{ card: BattleCard; rect: DOMRect } | null>(null);
  const open = (card: BattleCard, el: Element) => (tip = { card, rect: el.getBoundingClientRect() });
  const shut = () => (tip = null);

  function pickSlot(i: number) {
    if (s.guest) return;
    sfx.pick();
    slot = i;
  }
  function place(id: string) {
    if (s.guest) return;
    sfx.pick();
    s.placeAt(active, id);
    // Дальше первое пустое место; если отряд полон, слот остаётся тем же.
    if (s.picked.length < s.squadSize) slot = s.picked.length;
  }
  function size(n: number) {
    sfx.pick();
    s.setSquadSize(n);
    slot = Math.min(slot, n - 1);
  }
</script>

{#snippet icon(c: BattleCard, at: number)}
  <button
    type="button"
    class="ico"
    class:on={at >= 0}
    style:background-image={c.artUrl ? `url(${c.artUrl})` : undefined}
    aria-label={cardTitle(c, $lang)}
    aria-pressed={at >= 0}
    onclick={() => place(c.id)}
    onpointerenter={(e) => e.pointerType !== 'touch' && open(c, e.currentTarget)}
    onpointerleave={(e) => e.pointerType !== 'touch' && shut()}
    onpointerdown={(e) => e.pointerType === 'touch' && open(c, e.currentTarget)}
    onfocus={(e) => open(c, e.currentTarget)}
    onblur={shut}
  >
    {#if !c.artUrl}<span class="ini">{cardTitle(c, $lang).slice(0, 1)}</span>{/if}
    {#if at >= 0}<span class="n">{at === 0 ? '★' : at + 1}</span>{/if}
    <span class="tag">{isRanged(c) ? $t('defenceWizRoleFar') : $t('defenceWizRoleNear')}</span>
    {#if s.levelOf(c.id)}<span class="lv">{s.levelOf(c.id)?.level}</span>{/if}
  </button>
{/snippet}

<div class="pg left">
  <h2>{$t('defenceWizSquadHeading')}</h2>
  <p class="sub">{s.guest ? $t('defenceGuestSquad') : $t('defenceSquadText').replace('{n}', String(s.squadSize))}</p>

  <div class="sizes" role="group" aria-label={$t('defenceSquadSize')}>
    <span class="note">{$t('defenceSquadSize')}</span>
    {#each [1, 2, 3] as n (n)}
      <button type="button" class="mini" class:on={s.squadSize === n} aria-pressed={s.squadSize === n} title={$t(SIZE_KEY[n - 1])} onclick={() => size(n)}>{n}</button>
    {/each}
  </div>

  <div class="slots">
    {#each { length: s.squadSize } as _, i (i)}
      {@const c = squad[i]}
      <div class="slot" class:empty={!c} class:active={!s.guest && active === i}>
        <span class="role" class:helper={i > 0}>{i === 0 ? $t('defenceHero') : $t('defenceHelper')}</span>
        {#if s.guest}
          {#if c}{@render icon(c, i)}{/if}
        {:else}
          <button type="button" class="slotbtn" aria-pressed={active === i} aria-label={i === 0 ? $t('defenceHero') : $t('defenceHelper')} onclick={() => pickSlot(i)}>
            <span class="ico" class:on={!!c} style:background-image={c?.artUrl ? `url(${c.artUrl})` : undefined}>
              {#if c && !c.artUrl}<span class="ini">{cardTitle(c, $lang).slice(0, 1)}</span>{/if}
              {#if c}<span class="n">{i === 0 ? '★' : i + 1}</span>{/if}
            </span>
          </button>
        {/if}
        <span class="nm" class:quiet={!c}>{c ? cardTitle(c, $lang) : s.ownCards.length < s.squadSize ? $t('defenceWizLoanSlot') : $t('defenceWizEmptySlot')}</span>
        {#if !s.guest && c}
          <span class="acts">
            {#if i > 0}<button type="button" class="mini" onclick={() => { sfx.seal(); s.makeHero(c.id); slot = 0; }}>{$t('defenceWizMakeHero')}</button>{/if}
            <button type="button" class="mini" onclick={() => { sfx.pick(); s.removeAt(i); slot = i; }}>{$t('defenceWizRemove')}</button>
          </span>
        {/if}
      </div>
    {/each}
  </div>

  {#if s.guest}
    <p class="note">{$t('defenceTrialNote').replace('{n}', String(s.home?.guestWaves ?? 3))} <a href={loginHref}>{$t('defenceSignIn')}</a></p>
  {:else}
    <div class="tools">
      <button type="button" class="mini" onclick={() => { sfx.pick(); s.autoSquad(); slot = 0; }}>{$t('defenceWizAuto')}</button>
      {#if s.hasLast}<button type="button" class="mini" onclick={() => { sfx.pick(); s.applyLast(false); }}>{$t('defenceWizLast')}</button>{/if}
    </div>
    {#if s.ownCards.length < s.squadSize}<p class="note">{$t('defenceSquadLoan').replace('{n}', String(s.squadSize))}</p>{/if}
  {/if}

  <h3>{$t('defenceBonusHeading')}</h3>
  <ul class="bonuses">
    {#each bonuses as b (b.kind)}
      <li class:on={b.on} class:off={!b.on} title={$t(BONUS_TEXT_KEY[b.kind])}>{$t(BONUS_KEY[b.kind])}</li>
    {/each}
  </ul>
  {#each bonuses.filter((b) => b.on) as b (b.kind)}<p class="note">{$t(BONUS_TEXT_KEY[b.kind])}</p>{/each}
</div>

<div class="pg right">
  <p class="sub">{s.guest ? $t('defenceWizTipInfo') : $t('defenceWizPickOnLeft')}</p>
  <ul class="pool">
    {#each pool as c (c.id)}
      <li>{@render icon(c, s.guest ? pool.indexOf(c) : s.picked.indexOf(c.id))}</li>
    {/each}
  </ul>
</div>

<svelte:window onpointerdown={(e) => { if (!(e.target as Element).closest?.('.ico')) shut(); }} />

{#if tip}<CardTip card={tip.card} rect={tip.rect} level={s.levelOf(tip.card.id)} {squad} slot={active} readonly={s.guest} />{/if}
