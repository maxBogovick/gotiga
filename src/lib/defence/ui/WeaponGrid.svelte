<script lang="ts">
  // Оружие плитками-значками (как сетка предметов в играх): слоты карты сверху, ниже — оружие в продаже.
  // Наведение или фокус — подсказка (название цветом ступени, описание, цена); нажатие — карточка с кнопками,
  // она же работает на телефоне, где наведения нет. Общая для одиночной и совместной «Подготовки».
  import { t, lang } from '$lib/i18n';
  import type { CardWeaponNumbers, HeldWeapon, WeaponNumbers, WeaponOffer } from '$lib/defence/types';
  import { TIER_COLOR, tierOf } from '$lib/defence/weaponfx';
  import { TIER_KEY, weaponKey, weaponTextKey } from './view';
  import { WEAPON_DEFS, WEAPON_ICON } from './weaponIcons';

  let {
    offers,
    held,
    numbers = null,
    slots,
    dust,
    busy = false,
    why,
    swapOf,
    sellValue,
    onbuy,
    onsell,
    ondiscard,
  }: {
    offers: WeaponOffer[];
    held: HeldWeapon[];
    /** Урон оружия для выбранной карты (движок); пусто — числа не показываются. */
    numbers?: CardWeaponNumbers | null;
    slots: number;
    dust: number;
    busy?: boolean;
    /** Почему купить нельзя (текст) или null. Считает родитель: у него правила замены. */
    why: (w: WeaponOffer) => string | null;
    /** Номер оружия в слотах, которое продастся ради покупки, или null. */
    swapOf: (kind: HeldWeapon['kind']) => number | null;
    sellValue: (index: number) => number;
    onbuy: (kind: HeldWeapon['kind'], swap: number | null) => void;
    onsell: (index: number) => void;
    ondiscard: (index: number) => void;
  } = $props();

  type Target = { key: string; el: HTMLElement; offer?: WeaponOffer; held?: { h: HeldWeapon; i: number } };
  let hover = $state<Target | null>(null);
  let pinned = $state<Target | null>(null);
  const shown = $derived(pinned ?? hover);
  let pop = $state<HTMLElement | null>(null);

  const color = (tier: number) => TIER_COLOR[tier] ?? TIER_COLOR[0];
  const noDust = $derived($t('defenceNoDust'));

  function portal(node: HTMLElement) {
    document.body.appendChild(node);
    return { destroy: () => node.remove() };
  }

  /** Подсказка стоит под плиткой, а если внизу тесно — над ней; по ширине не выходит за экран. */
  function place() {
    const s = shown;
    if (!s || !pop) return;
    const r = s.el.getBoundingClientRect();
    const w = pop.offsetWidth;
    const h = pop.offsetHeight;
    let top = r.bottom + 8;
    if (top + h > window.innerHeight - 8) top = Math.max(8, r.top - h - 8);
    const left = Math.min(Math.max(8, r.left + r.width / 2 - w / 2), window.innerWidth - w - 8);
    pop.style.left = `${left}px`;
    pop.style.top = `${top}px`;
    pop.style.visibility = 'visible';
  }
  $effect(() => {
    void shown;
    void pop;
    place();
  });

  function enter(e: PointerEvent, target: Target) {
    if (e.pointerType === 'mouse') hover = target;
  }
  function leave(e: PointerEvent) {
    if (e.pointerType === 'mouse') hover = null;
  }
  function toggle(target: Target) {
    pinned = pinned?.key === target.key ? null : target;
    hover = null;
  }
  function onwindow(e: PointerEvent) {
    if (!pinned) return;
    const n = e.target as Node;
    if (pop?.contains(n) || pinned.el.contains(n)) return;
    pinned = null;
  }
  function onkey(e: KeyboardEvent) {
    if (e.key === 'Escape') {
      pinned = null;
      hover = null;
    }
  }
  /** Список оружия поменялся (купили, продали): карточка про старое состояние закрывается. */
  const sig = $derived(held.map((h) => h.kind).join(','));
  $effect(() => {
    void sig;
    pinned = null;
    hover = null;
  });

  const offerNums = (kind: HeldWeapon['kind']): WeaponNumbers | undefined => numbers?.offers.find((n) => n.kind === kind);
  const seconds = (period: number) => (period / 30).toLocaleString($lang, { maximumFractionDigits: 2 });
  const tag = (h: HeldWeapon) => (h.bought ? $t('defenceArmsBoughtTag') : $t('defenceArmsFoundTag').replace('{n}', String(h.charges)));
</script>

<svelte:window onpointerdown={onwindow} onkeydown={onkey} onresize={() => (pinned = null)} onscrollcapture={() => { hover = null; place(); }} />

<svg class="defs" width="0" height="0" aria-hidden="true"><defs>{@html WEAPON_DEFS}</defs></svg>

{#snippet icon(kind: keyof typeof WEAPON_ICON)}
  <svg class="gl" viewBox="0 0 64 64" aria-hidden="true">{@html WEAPON_ICON[kind]}</svg>
{/snippet}

{#snippet damage(n: WeaponNumbers | undefined)}
  {#if n}
    {#if n.hit > 0}
      <p class="dmg">
        <span>{$t('defenceArmsHit').replace('{n}', String(n.hit))}{n.count > 1 ? ' · ' + $t('defenceArmsCount').replace('{n}', String(n.count)) : ''}</span>
        <span>{$t('defenceArmsEvery').replace('{s}', seconds(n.period))}</span>
        <strong>{$t('defenceArmsDps').replace('{n}', String(n.perSecond))}</strong>
      </p>
    {:else}
      <p class="dmg"><span>{$t('defenceArmsNoDamage')}</span></p>
    {/if}
  {/if}
{/snippet}

<div class="slots" role="list" aria-label={$t('defenceArmsSlots').replace('{n}', String(held.length)).replace('{m}', String(slots))}>
  {#each held as h, i (i)}
    {@const target = (el: HTMLElement): Target => ({ key: `h${i}`, el, held: { h, i } })}
    <button
      type="button"
      class="cell mine"
      class:on={pinned?.key === `h${i}`}
      style:--tier={color(tierOf(h.kind))}
      aria-label={$t(weaponKey(h.kind))}
      aria-expanded={pinned?.key === `h${i}`}
      onpointerenter={(e) => enter(e, target(e.currentTarget as HTMLElement))}
      onpointerleave={leave}
      onfocus={(e) => (hover = target(e.currentTarget as HTMLElement))}
      onblur={() => (hover = null)}
      onclick={(e) => toggle(target(e.currentTarget as HTMLElement))}
    >
      {@render icon(h.kind)}
      {#if h.level > 1}<b class="lv">{h.level}</b>{/if}
      {#if !h.bought}<b class="ch">{h.charges}</b>{/if}
      {#if numbers?.held[i]?.perSecond}<b class="dps" title={$t('defenceArmsDps').replace('{n}', String(numbers.held[i].perSecond))}>{numbers.held[i].perSecond}</b>{/if}
    </button>
  {/each}
  {#each Array(Math.max(0, slots - held.length)) as _, i (i)}
    <div class="cell free" role="listitem" aria-label={$t('defenceArmsFree')}></div>
  {/each}
</div>

<div class="shelf" role="list">
  {#each offers as w (w.kind)}
    {@const reason = why(w)}
    {@const poor = reason === noDust}
    {@const target = (el: HTMLElement): Target => ({ key: `o${w.kind}`, el, offer: w })}
    <button
      type="button"
      class="cell offer"
      class:off={!!reason && !poor}
      class:poor
      class:on={pinned?.key === `o${w.kind}`}
      style:--tier={color(w.tier)}
      aria-label={$t(weaponKey(w.kind))}
      aria-expanded={pinned?.key === `o${w.kind}`}
      onpointerenter={(e) => enter(e, target(e.currentTarget as HTMLElement))}
      onpointerleave={leave}
      onfocus={(e) => (hover = target(e.currentTarget as HTMLElement))}
      onblur={() => (hover = null)}
      onclick={(e) => toggle(target(e.currentTarget as HTMLElement))}
    >
      {@render icon(w.kind)}
      {#if offerNums(w.kind)?.perSecond}<b class="dps">{offerNums(w.kind)?.perSecond}</b>{/if}
      <b class="price">{w.price}</b>
    </button>
  {/each}
</div>

{#if shown}
  {@const s = shown}
  {#key s.key}
    <div class="pop" class:pinned={!!pinned} role="tooltip" bind:this={pop} use:portal style:--tier={color(s.offer ? s.offer.tier : tierOf(s.held!.h.kind))} style="visibility:hidden">
      {#if s.offer}
        {@const w = s.offer}
        {@const reason = why(w)}
        {@const swap = swapOf(w.kind)}
        <div class="head">
          <svg class="gl big" viewBox="0 0 64 64" aria-hidden="true">{@html WEAPON_ICON[w.kind]}</svg>
          <div>
            <strong class="name">{$t(weaponKey(w.kind))}</strong>
            <span class="rar">{$t(TIER_KEY[w.tier] ?? TIER_KEY[0])}</span>
          </div>
        </div>
        <p class="text">{$t(weaponTextKey(w.kind))}</p>
        {@render damage(offerNums(w.kind))}
        {#if swap !== null && held[swap]}
          <p class="note">{$t('defenceArmsWillReplace').replace('{name}', $t(weaponKey(held[swap].kind)))}</p>
        {/if}
        <p class="cost" class:bad={dust < w.price}>{$t('defenceArmsPrice').replace('{n}', String(w.price))}</p>
        {#if reason}<p class="why" class:bad={reason === noDust}>{reason}</p>{/if}
        {#if pinned}
          <button type="button" class="act" disabled={busy || !!reason} onclick={() => onbuy(w.kind, swap)}>
            {swap === null || !held[swap]
              ? $t('defenceBuy').replace('{n}', String(w.price))
              : $t('defenceArmsReplace').replace('{n}', String(w.price)).replace('{name}', $t(weaponKey(held[swap].kind)))}
          </button>
        {:else}
          <p class="tap">{$t('defenceArmsTapHint')}</p>
        {/if}
      {:else if s.held}
        {@const { h, i } = s.held}
        <div class="head">
          <svg class="gl big" viewBox="0 0 64 64" aria-hidden="true">{@html WEAPON_ICON[h.kind]}</svg>
          <div>
            <strong class="name">{$t(weaponKey(h.kind))}</strong>
            <span class="rar">{$t('defenceArmsLevel').replace('{n}', String(h.level))} · {tag(h)}</span>
          </div>
        </div>
        <p class="text">{$t(weaponTextKey(h.kind))}</p>
        {@render damage(numbers?.held[i])}
        {#if pinned}
          <div class="row">
            <button type="button" class="act" disabled={busy} onclick={() => onsell(i)}>{$t('defenceSell').replace('{n}', String(sellValue(i)))}</button>
            {#if !h.bought}
              <button type="button" class="act ghost" disabled={busy} onclick={() => ondiscard(i)}>{$t('defenceArmsDiscard')}</button>
            {/if}
          </div>
        {:else}
          <p class="tap">{$t('defenceArmsTapHint')}</p>
        {/if}
      {/if}
    </div>
  {/key}
{/if}

<style>
  .slots, .shelf { display: flex; flex-wrap: wrap; gap: 0.45rem; }
  .shelf { margin-top: 0.7rem; padding-top: 0.7rem; border-top: 1px solid #d8c6b1; }
  .defs { position: absolute; width: 0; height: 0; overflow: hidden; }
  .cell { position: relative; width: 5rem; height: 5rem; padding: 0; display: grid; place-items: center; background: radial-gradient(circle at 50% 36%, #fbf1dc 0%, #ecd9b5 60%, #d6bd92 100%); border: 2px solid var(--tier, #d8c6b1); box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.5), inset 0 -0.5rem 0.7rem rgba(120, 80, 40, 0.22); color: #f8f1e7; font: inherit; cursor: pointer; transition: transform 0.12s, box-shadow 0.12s, filter 0.12s; }
  .cell:hover, .cell.on { transform: translateY(-2px); box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.6), 0 0 0.9rem var(--tier), 0 0.4rem 0.8rem rgba(52, 37, 28, 0.3); }
  .cell.on { filter: brightness(1.15); }
  .cell:focus-visible { outline: 3px solid #c65f3c; outline-offset: 2px; }
  .cell.free { border: 2px dashed #b89b7e; background: rgba(52, 37, 28, 0.06); box-shadow: none; cursor: default; transform: none; }
  .cell.off { border-color: color-mix(in srgb, var(--tier) 45%, #3b2a20); }
  .cell.off .gl { opacity: 0.8; filter: saturate(0.75) drop-shadow(0 2px 2px rgba(0, 0, 0, 0.35)); }
  .cell.poor .gl { filter: saturate(0.7) brightness(0.9); }
  .gl { width: 4.2rem; height: 4.2rem; filter: drop-shadow(0 2px 2px rgba(0, 0, 0, 0.35)); }
  .gl.big { width: 3.6rem; height: 3.6rem; flex: none; border: 2px solid var(--tier); background: radial-gradient(circle at 50% 36%, #fbf1dc 0%, #d6bd92 100%); box-sizing: border-box; padding: 0.2rem; }
  .price, .lv, .ch { position: absolute; font: 700 0.68rem/1.1rem system-ui, sans-serif; min-width: 1.1rem; padding: 0 0.25rem; text-align: center; }
  .price { right: -2px; bottom: -2px; background: #c65f3c; color: #f8f1e7; }
  .cell.poor .price { background: #a33a2a; }
  .cell.off .price { background: #8a6a55; }
  .dps { position: absolute; left: -2px; top: -2px; min-width: 1.1rem; padding: 0 0.3rem; background: #34251c; color: #f8f1e7; font: 700 0.72rem/1.1rem system-ui, sans-serif; text-align: center; }
  .dmg { margin: 0 0 0.45rem; padding: 0.35rem 0.5rem; display: grid; gap: 0.1rem; background: rgba(214, 189, 146, 0.35); font-size: 0.8rem; line-height: 1.3; color: #4a3629; }
  .dmg strong { font: 400 1rem/1.25 Georgia, 'Fraunces', serif; color: #34251c; }
  .lv { right: -2px; top: -2px; background: var(--tier); color: #fff; }
  .ch { left: -2px; bottom: -2px; background: rgba(43, 30, 23, 0.8); color: #f8f1e7; }

  .pop { position: fixed; left: 0; top: 0; z-index: 200; width: min(17rem, calc(100vw - 1rem)); padding: 0.8rem 0.9rem 0.9rem; background: #fffaf2; color: #34251c; border: 2px solid var(--tier); box-shadow: 0 0 0 3px #3b2a20, 0 1rem 2rem rgba(0, 0, 0, 0.4); font-family: Inter, system-ui, sans-serif; pointer-events: none; }
  .pop.pinned { pointer-events: auto; }
  .head { display: flex; gap: 0.6rem; align-items: center; margin-bottom: 0.45rem; }
  .name { display: block; font: 400 1.15rem/1.15 Georgia, 'Fraunces', serif; color: var(--tier); filter: brightness(0.82); }
  .rar { display: block; margin-top: 0.15rem; font-size: 0.72rem; letter-spacing: 0.06em; text-transform: uppercase; color: #6f5646; }
  .text { margin: 0 0 0.45rem; font-size: 0.86rem; line-height: 1.35; }
  .note { margin: 0 0 0.45rem; font-size: 0.8rem; color: #6f3b24; font-style: italic; }
  .cost { margin: 0; padding-top: 0.4rem; border-top: 1px solid #d8c6b1; font: 400 1rem/1.2 Georgia, 'Fraunces', serif; }
  .cost.bad, .why.bad { color: #a33a2a; }
  .why { margin: 0.2rem 0 0; font-size: 0.78rem; color: #6f5646; }
  .tap { margin: 0.5rem 0 0; font-size: 0.72rem; color: #8a6a55; }
  .row { display: flex; gap: 0.4rem; margin-top: 0.4rem; }
  .act { margin-top: 0.55rem; width: 100%; padding: 0.5rem 0.7rem; background: #6f3b24; color: #f8f1e7; border: 2px solid #6f3b24; font: 400 0.95rem/1.2 Georgia, 'Fraunces', serif; cursor: pointer; }
  .row .act { margin-top: 0; }
  .act.ghost { background: transparent; color: #6f3b24; }
  .act:disabled { background: #b8a18f; border-color: #b8a18f; color: #f8f1e7; cursor: not-allowed; }
  .act:focus-visible { outline: 3px solid #c65f3c; outline-offset: 2px; }
  @media (prefers-reduced-motion: reduce) { .cell { transition: none; } }
</style>
