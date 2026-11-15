<script lang="ts">
  /** Окно с описанием карты у значка: помогает понять, нужна ли карта в отряде.
   *  Ставится рядом со значком и не выходит за края экрана. Мышь не перехватывает. */
  import { t, lang } from '$lib/i18n';
  import type { TranslationKey } from '$lib/i18n';
  import { abilityCopy, cardCopy, headerCopy } from '$lib/battles';
  import type { BattleCard } from '$lib/types/api';
  import type { DefenceCardLevel } from '$lib/defence/engine';
  import { BONUS_KEY, BONUS_TEXT_KEY } from '../view';
  import { bonusesFor, isRanged } from './squadBonus';

  let {
    card,
    rect,
    level,
    squad,
    slot,
    readonly = false,
  }: {
    card: BattleCard;
    rect: DOMRect;
    level?: DefenceCardLevel;
    /** Карты, которые уже в отряде. */
    squad: BattleCard[];
    /** Слот, в который встанет карта по нажатию. */
    slot: number;
    /** Гость: отряд готовый, взять или убрать карту нельзя. */
    readonly?: boolean;
  } = $props();

  let w = $state(0);
  let h = $state(0);
  let vw = $state(1200);
  let vh = $state(800);

  const copy = $derived(cardCopy(card, $lang));
  const head = $derived(headerCopy(card, $lang));
  const inSquad = $derived(squad.some((c) => c.id === card.id));

  /** Что изменится в бонусах, если поставить карту в выбранный слот (она заменит стоящую там). */
  const gain = $derived.by(() => {
    if (inSquad || readonly) return [];
    const rest = squad.filter((_, i) => i !== slot);
    const before = bonusesFor(squad);
    return bonusesFor([...rest, card]).filter((b, i) => b.on && !before[i].on);
  });

  // Справа от значка; нет места — слева; по вертикали по центру значка, но в пределах экрана.
  const x = $derived.by(() => {
    const right = rect.right + 14;
    if (right + w <= vw - 8) return right;
    const left = rect.left - w - 14;
    return left >= 8 ? left : Math.max(8, (vw - w) / 2);
  });
  const y = $derived(Math.min(Math.max(8, rect.top + rect.height / 2 - h / 2), Math.max(8, vh - h - 8)));

  const stat = (k: TranslationKey, v: number) => ({ k, v });
  const stats = $derived([
    stat('defenceWizTipPower', card.power),
    stat('defenceWizTipHealth', card.health),
    stat('battleStatArmour', card.armor),
    stat('battleStatWard', card.ward),
  ]);
  const trim = (s: string) => (s.length > 170 ? `${s.slice(0, 167).trimEnd()}…` : s);
</script>

<svelte:window bind:innerWidth={vw} bind:innerHeight={vh} />

<div class="tip" role="tooltip" style:left="{x}px" style:top="{y}px" bind:clientWidth={w} bind:clientHeight={h}>
  <div class="tip-head">
    {#if card.artUrl}<img src={card.artUrl} alt="" />{/if}
    <div>
      <strong>{copy.title}</strong>
      <span>{head.race}{head.race && card.tier ? ' · ' : ''}{card.tier ? `${card.tier}` : ''}</span>
      {#if level}
        <span>{$t('defenceLevel').replace('{n}', String(level.level))}{level.nextXp != null ? ` · ${$t('defenceLevelXp').replace('{xp}', String(level.xp)).replace('{next}', String(level.nextXp))}` : ` · ${$t('defenceLevelMax')}`}</span>
      {/if}
    </div>
  </div>

  <p class="tip-role"><b>{$t('defenceWizTipRole')}:</b> {isRanged(card) ? $t('defenceWizRoleFar') : $t('defenceWizRoleNear')} · {$t('battleStatReach')} {card.reach}</p>

  <ul class="tip-stats">
    {#each stats as s (s.k)}<li><span>{$t(s.k)}</span><b>{s.v}</b></li>{/each}
  </ul>

  <p class="tip-h">{$t('defenceWizTipAbilities')}</p>
  {#if card.abilities?.length}
    <ul class="tip-abil">
      {#each card.abilities.slice(0, 4) as a (a.id)}<li>{abilityCopy(a, $lang).name}</li>{/each}
    </ul>
  {:else}
    <p class="tip-q">{$t('defenceWizTipNoAbilities')}</p>
  {/if}
  {#if copy.effect}<p class="tip-effect">{trim(copy.effect)}</p>{/if}

  <p class="tip-h">{$t('defenceWizTipFit')}</p>
  {#if readonly}
    <p class="tip-q">{$t('defenceWizTipInSquad')}</p>
  {:else if inSquad}
    <p class="tip-q">{$t('defenceWizTipInSquad')}</p>
  {:else}
    {#each gain as g (g.kind)}
      <p class="tip-gain"><b>{$t('defenceWizTipFitGain').replace('{name}', $t(BONUS_KEY[g.kind]))}</b><br />{$t(BONUS_TEXT_KEY[g.kind])}</p>
    {/each}
    {#if !gain.length}<p class="tip-q">{$t('defenceWizTipFitNone')}</p>{/if}
    <p class="tip-q">{$t('defenceWizTipAdd')}</p>
  {/if}
</div>
