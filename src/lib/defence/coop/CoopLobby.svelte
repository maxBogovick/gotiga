<script lang="ts">
  /** Шаг «Игроки» окна «Вместе»: слева работа и приглашение, справа места, причина ожидания и кнопки.
   *  Правил здесь нет: что можно, решает сервер; страница показывает места и шлёт просьбы. */
  import { t, lang } from '$lib/i18n';
  import type { TranslationKey } from '$lib/i18n';
  import type { BattleCard } from '$lib/types/api';
  import type { CoopLobby, CoopSeat } from '$lib/defence/types';
  import { cardTitle } from '$lib/defence/ui/view';
  import { SOURCES, type Source } from './inputs';
  import ScrollMore from '$lib/defence/ui/ScrollMore.svelte';

  let {
    lobby,
    you,
    isOrganizer,
    watching,
    cards,
    pickable,
    title,
    picture,
    busy,
    fault,
    clash,
    linkClosed,
    sourceOf,
    onsource,
    onready,
    onstart,
    onleave,
    onaddlocal,
    onremovelocal,
    onrename,
    oncard,
  }: {
    lobby: CoopLobby;
    /** Места этого экрана: своё и добавленное здесь. */
    you: number[];
    isOrganizer: boolean;
    watching: boolean;
    cards: BattleCard[];
    /** Карты, которые можно поставить на место этого экрана: `own` — из коллекции хозяина экрана (на добавленном месте играет без уровня). */
    pickable: { card: BattleCard; own: boolean }[];
    title: string;
    picture: string | undefined;
    busy: boolean;
    fault: string | null;
    clash: boolean;
    linkClosed: boolean;
    sourceOf: (seat: number) => Source;
    onsource: (seat: number, source: Source) => void;
    onready: (ready: boolean) => void;
    onstart: () => void;
    onleave: () => void;
    onaddlocal: (source?: Source) => void;
    onremovelocal: (seat: number) => void;
    onrename: (seat: number, name: string) => void;
    oncard: (slug: string, seat: number, local: boolean) => void;
  } = $props();

  const SEATS = 3;
  const SOURCE_KEY: Record<Source, TranslationKey> = { kbA: 'coopSrcKbA', kbB: 'coopSrcKbB', mouse: 'coopSrcMouse', pad0: 'coopSrcPad1', pad1: 'coopSrcPad2', pad2: 'coopSrcPad3' };
  /** Клавиши источника для рисунка в карточке места; у мыши и геймпада клавиш нет — пишется название. */
  const KEYCAPS: Partial<Record<Source, string[]>> = { kbA: ['W', 'A', 'S', 'D', '1', '2', '3', 'Q'], kbB: ['←', '↑', '↓', '→', ',', '.', '/', 'Shift'] };

  const cardOf = (slug: string) => cards.find((c) => c.slug === slug);
  /** Имя гостя приходит с сервера латиницей («Guest», «Guest 2»): показывается словом своего языка. */
  const nameOf = (s: CoopSeat) => s.name.replace(/^Guest(?= \d$|$)/, $t('coopGuestName'));
  const mine = (s: CoopSeat) => you.includes(s.seat);
  const own = $derived(lobby.seats.find((s) => mine(s) && !s.local));
  const canAdd = $derived(!watching && !!own && lobby.seats.length < SEATS);
  const free = $derived(Math.max(0, SEATS - lobby.seats.length));
  const iAmReady = $derived(!!own?.ready);
  const waitingFor = $derived(lobby.seats.filter((s) => !s.ready && !s.local));
  const canStart = $derived(lobby.seats.length >= 2 && waitingFor.length === 0 && !clash);
  /** Что мешает начать, одной строкой над кнопками. */
  const reason = $derived(
    clash
      ? $t('coopControlsClash')
      : lobby.seats.length < 2
        ? $t('coopNeedTwo')
        : waitingFor.length
          ? $t('coopNeedReady').replace('{list}', waitingFor.map((s) => `${$t('coopSeat').replace('{n}', String(s.seat + 1))} (${nameOf(s)})`).join(', '))
          : isOrganizer
            ? null
            : $t('coopWaitStart'),
  );

  /** Что скопировано последним: кнопка две секунды показывает «Скопировано». */
  let copied = $state<'code' | 'link' | 'watch' | 'fail' | null>(null);
  let copiedTimer = 0;
  async function copy(what: 'code' | 'link' | 'watch') {
    const text = what === 'code' ? lobby.code : what === 'link' ? `${location.origin}/battles/defence/coop?join=${lobby.code}` : `${location.origin}/battles/defence/coop?watch=${lobby.id}`;
    try {
      await navigator.clipboard.writeText(text);
      copied = what;
    } catch {
      copied = 'fail';
    }
    window.clearTimeout(copiedTimer);
    copiedTimer = window.setTimeout(() => (copied = null), 2000);
  }

  /** Место, у которого открыт выбор карты. */
  let picking = $state<number | null>(null);
  /** Место, у которого открыто поле имени. */
  let renaming = $state<number | null>(null);
  let draftName = $state('');
  let asking = $state(false);
  function leave() {
    // Один в партии — спрашивать не о ком.
    if (lobby.seats.some((s) => !mine(s)) && !asking) asking = true;
    else onleave();
  }
  function saveName(e: SubmitEvent) {
    e.preventDefault();
    if (!draftName.trim()) return;
    if (renaming !== null) onrename(renaming, draftName.trim());
    renaming = null;
  }

  // Добавленный игрок входит нажатием: Enter на клавиатуре или кнопка A на геймпаде, который ещё ни за кем не закреплён.
  function onKey(e: KeyboardEvent) {
    if (!canAdd || busy || e.code !== 'Enter' || e.repeat) return;
    if ((e.target as Element | null)?.closest?.('input, select, textarea, button, a')) return;
    e.preventDefault();
    onaddlocal();
  }
  $effect(() => {
    if (!canAdd || typeof navigator === 'undefined' || !navigator.getGamepads) return;
    let frame = 0;
    const was = new Map<number, boolean>();
    const poll = () => {
      for (const pad of navigator.getGamepads()) {
        if (!pad || pad.index > 2) continue;
        const down = !!pad.buttons[0]?.pressed;
        const source = `pad${pad.index}` as Source;
        if (down && was.get(pad.index) === false && !busy && !you.some((s) => sourceOf(s) === source)) onaddlocal(source);
        was.set(pad.index, down);
      }
      frame = requestAnimationFrame(poll);
    };
    frame = requestAnimationFrame(poll);
    return () => cancelAnimationFrame(frame);
  });
  $effect(() => () => window.clearTimeout(copiedTimer));
</script>

<svelte:window onkeydown={onKey} />

<div class="pg left">
  <h2>{title}</h2>
  <div class="scene" style:background-image={picture ? `url(${picture})` : undefined}>
    <div class="badges">
      <span>{lobby.hard ? $t('defenceHard') : $t('defenceModeCalm')}</span>
      {#if lobby.locked}<span>{$t('coopLocked')}</span>{/if}
    </div>
  </div>
  <h3>{$t('coopInvite')}</h3>
  <p class="code" aria-label={$t('coopInviteCode')}>{lobby.code}</p>
  <div class="copies">
    <button type="button" class="mini" onclick={() => copy('code')}>{copied === 'code' ? $t('coopCopied') : $t('coopCopyCode')}</button>
    <button type="button" class="mini" onclick={() => copy('link')}>{copied === 'link' ? $t('coopCopied') : $t('coopCopyLink')}</button>
    <button type="button" class="mini" onclick={() => copy('watch')}>{copied === 'watch' ? $t('coopCopied') : $t('coopWatchCopy')}</button>
  </div>
  <p class="note" role="status">{copied === 'fail' ? $t('coopCopyFail') : $t('coopRewardsNote')}</p>
</div>

<div class="pg right">
  <h2>{$t('coopPlayersCount').replace('{n}', String(lobby.seats.length)).replace('{total}', String(SEATS))}</h2>
  {#if fault}<p class="fault" role="alert">{fault}</p>{/if}
  <ul class="seats">
    {#each lobby.seats as s (s.seat)}
      {@const c = cardOf(s.card)}
      {@const src = sourceOf(s.seat)}
      <li class="seat" class:you={mine(s)} class:away={!s.connected}>
        <span class="portrait" style:background-image={c?.artUrl ? `url(${c.artUrl})` : undefined}>
          {#if !c?.artUrl}<span class="ini">{(c ? cardTitle(c, $lang) : s.card).slice(0, 1)}</span>{/if}
        </span>
        <div class="body">
          <div class="line">
            {#if renaming === s.seat && mine(s) && s.local}
              <form class="rename" onsubmit={saveName}>
                <!-- svelte-ignore a11y_autofocus -->
                <input type="text" bind:value={draftName} maxlength="24" aria-label={$t('coopNameLabel')} autofocus />
                <button type="submit" class="mini" disabled={!draftName.trim() || busy}>{$t('coopSave')}</button>
              </form>
            {:else}
              <strong class="name">{nameOf(s)}</strong>
              {#if mine(s) && s.local && !watching}
                <button type="button" class="mini" onclick={() => { draftName = nameOf(s); renaming = s.seat; }}>{$t('coopRename')}</button>
              {/if}
            {/if}
            {#if s.seat === lobby.organizer}<span class="tag">{$t('coopOrganizer')}</span>{/if}
            {#if mine(s)}<span class="who">{s.local ? $t('coopOnThisScreen') : $t('coopYou')}</span>{/if}
            {#if !s.connected}<span class="who off">{$t('coopOffline')}</span>{/if}
            <span class="state" class:ok={s.ready}>{s.ready ? $t('coopReady') : $t('coopNotReady')}</span>
          </div>
          <div class="line">
            <span>{c ? cardTitle(c, $lang) : s.card}</span>
            {#if mine(s) && !watching}
              <button type="button" class="mini" class:on={picking === s.seat} aria-expanded={picking === s.seat} onclick={() => (picking = picking === s.seat ? null : s.seat)}>{$t('coopChangeCard')}</button>
              {#if s.local}<button type="button" class="mini push" disabled={busy} onclick={() => { renaming = null; picking = null; onremovelocal(s.seat); }}>{$t('coopRemoveLocal')}</button>{/if}
            {/if}
          </div>
          {#if picking === s.seat && mine(s)}
            <ul class="cardpick" aria-label={$t('coopPickCard')}>
              {#each pickable as p (p.card.slug)}
                <li>
                  <button
                    type="button" class="ico" class:on={p.card.slug === s.card}
                    disabled={busy} title={cardTitle(p.card, $lang)} aria-label={cardTitle(p.card, $lang)}
                    style:background-image={p.card.artUrl ? `url(${p.card.artUrl})` : undefined}
                    onclick={() => { oncard(p.card.slug, s.seat, s.local); picking = null; }}
                  >
                    {#if !p.card.artUrl}<span class="ini">{cardTitle(p.card, $lang).slice(0, 1)}</span>{/if}
                  </button>
                </li>
              {/each}
            </ul>
          {/if}
          {#if mine(s) && !watching}
            <div class="line keys">
              {#if KEYCAPS[src]}
                <span class="caps" aria-label={$t('coopKeys')}>{#each KEYCAPS[src] ?? [] as k (k)}<kbd>{k}</kbd>{/each}</span>
              {/if}
              <select value={src} onchange={(e) => onsource(s.seat, e.currentTarget.value as Source)} aria-label={$t('coopControls')}>
                {#each SOURCES as o (o)}
                  <option value={o}>{$t(SOURCE_KEY[o])}</option>
                {/each}
              </select>
            </div>
            {#if s.local}<p class="note">{$t('coopLocalNoReward')}</p>{/if}
          {/if}
        </div>
      </li>
    {/each}
    {#each Array.from({ length: free }, (_, i) => i) as i (i)}
      <li class="seat free">
        <span>{$t('coopWaiting')}</span>
        {#if i === 0 && canAdd}
          <button type="button" class="btn small" disabled={busy} onclick={() => onaddlocal()}>{$t('coopAddLocal')}</button>
          <span class="note">{$t('coopJoinByKey')}</span>
        {/if}
      </li>
    {/each}
  </ul>
  {#if linkClosed}<p class="note">{$t('coopConnecting')}</p>{/if}

  {#if asking}
    <p class="reason" role="alert">{$t('coopLeaveAsk')}</p>
  {:else}
    <p class="reason" role="status">{reason ?? ''}</p>
  {/if}
  <ScrollMore lift="0px" bleed="1.6rem" fadeBottom="-1.4rem" bg="#f8f1e7" />
</div>

<div class="nav">
  {#if asking}
    <button type="button" class="btn" onclick={onleave}>{$t('coopLeaveRoom')}</button>
    <button type="button" class="btn primary" onclick={() => (asking = false)}>{$t('coopStay')}</button>
  {:else}
    <button type="button" class="btn" onclick={leave}>{$t('defenceWizBack')}</button>
    <div class="acts">
      {#if !watching && own}
        <button type="button" class="btn ready" class:primary={!iAmReady} aria-pressed={iAmReady} onclick={() => onready(!iAmReady)}>{iAmReady ? $t('coopCancelReady') : $t('coopImReady')}</button>
      {/if}
      {#if isOrganizer}
        <button type="button" class="btn start" class:primary={iAmReady} disabled={!canStart} onclick={onstart}>{$t('coopStart')}</button>
      {/if}
    </div>
  {/if}
</div>

<style>
  .code { margin: 0; padding: 0.5rem; text-align: center; font-family: ui-monospace, monospace; font-size: 1.7rem; letter-spacing: 0.22em; background: #fffaf2; border: 2px dashed #6f3b24; user-select: all; }
  .copies { display: flex; flex-wrap: wrap; gap: 0.4rem; }
  .copies .mini { flex: 1 1 8rem; min-height: 2.2rem; }
  .fault { margin: 0; }
  .seats { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 0.5rem; }
  .seat { display: grid; grid-template-columns: 3.6rem minmax(0, 1fr); gap: 0.6rem; padding: 0.5rem; background: #fffaf2; border: 2px solid #d8c6b1; border-radius: 0.25rem; }
  .seat.you { border-color: #c65f3c; }
  .seat.away .portrait { filter: grayscale(1); opacity: 0.6; }
  .seat.free .btn { max-width: 100%; white-space: normal; }
  .seat.free { display: flex; flex-wrap: wrap; align-items: center; gap: 0.5rem 0.7rem; border-style: dashed; background: transparent; color: #6f3b24; }
  .portrait { display: block; width: 3.6rem; height: 3.6rem; border: 2px solid #d8c6b1; background: #e4d6bf center / cover no-repeat; }
  .portrait .ini, .ico .ini { display: grid; place-items: center; height: 100%; font-family: Georgia, serif; font-size: 1.4rem; color: #6f3b24; }
  .body { display: grid; gap: 0.3rem; min-width: 0; }
  .line { display: flex; flex-wrap: wrap; align-items: center; gap: 0.3rem 0.5rem; font-size: 0.9rem; min-width: 0; }
  .name { font-family: Georgia, 'Fraunces', serif; font-size: 1.05rem; font-weight: 400; overflow-wrap: anywhere; }
  .tag { padding: 0.05rem 0.45rem; background: #6f3b24; color: #f8f1e7; font-size: 0.68rem; letter-spacing: 0.06em; text-transform: uppercase; }
  .who { font-size: 0.8rem; color: #6f3b24; }
  .who.off { color: #b0392b; }
  .state { margin-left: auto; font-size: 0.8rem; color: #8a6a55; white-space: nowrap; }
  .state.ok { color: #3b6d11; font-weight: 600; }
  .push { margin-left: auto; }
  .rename { display: flex; gap: 0.3rem; flex: 1 1 10rem; min-width: 0; }
  .rename input { flex: 1; min-width: 0; padding: 0.3rem 0.45rem; border: 1px solid #6f3b24; background: #fff; font: inherit; }
  .cardpick { list-style: none; margin: 0; padding: 0; display: grid; grid-template-columns: repeat(auto-fill, minmax(3rem, 1fr)); gap: 0.35rem; }
  .keys select { margin-left: auto; padding: 0.25rem 0.4rem; border: 1px solid #d8c6b1; background: #fff; font: inherit; font-size: 0.82rem; max-width: 100%; }
  .caps { display: inline-flex; flex-wrap: wrap; gap: 0.18rem; }
  kbd { min-width: 1.5rem; padding: 0.08rem 0.32rem; text-align: center; font: 0.74rem ui-monospace, monospace; color: #34251c; background: #fff; border: 1px solid #6f3b24; border-bottom-width: 2px; border-radius: 0.2rem; }
  .btn.small { padding: 0.4rem 0.7rem; font-size: 0.82rem; }
  .reason { margin: 0.4rem 0 0; min-height: 1.3em; font-size: 0.85rem; color: #6f3b24; }
  .acts { display: flex; gap: 0.5rem; align-items: center; }
  .btn.ready { min-width: 8.4rem; }
  .btn.start { min-width: 6.5rem; }
</style>
