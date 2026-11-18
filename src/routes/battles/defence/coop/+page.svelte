<script lang="ts">
  // «Оборона работы» вместе: до трёх игроков в одной партии, каждый в своём браузере
  // (`TASKS-DEFENCE-MULTIPLAYER.md`, этап E: одно место на браузер). Партию ведёт сервер, страница шлёт ввод
  // и команды и рисует снимки; правил боя здесь нет.
  import { onMount, onDestroy, untrack } from 'svelte';
  import { matchChrome } from '$lib/stores/match-chrome.svelte';
  import { t, lang } from '$lib/i18n';
  import type { TranslationKey } from '$lib/i18n';
  import { api, ApiError } from '$lib/api';
  import { authStore } from '$lib/stores/auth.svelte';
  import { workName } from '$lib/workText';
  import { loadEngine } from '$lib/defence/engine';
  import type { Catalog, DefenceHome, DefenceState } from '$lib/defence/engine';
  import type { CoopRoomSummary } from '$lib/defence/types';
  import type { BattleCard } from '$lib/types/api';
  import { LAND_KEY, cardTitle, weaponKey } from '$lib/defence/ui/view';
  import { CoopSession } from '$lib/defence/coop/session.svelte';
  import { CoopField } from '$lib/defence/coop/field.svelte';
  import { LEGEND, SOURCES, defaultSources, nextFree, validAssignment, type Source } from '$lib/defence/coop/inputs';
  import CoopPrep from '$lib/defence/coop/CoopPrep.svelte';
  import CoopLobby from '$lib/defence/coop/CoopLobby.svelte';
  import Stamp from '$lib/defence/ui/wizard/Stamp.svelte';
  import '$lib/defence/ui/shared.css';
  import '$lib/defence/ui/wizard/wizard.css';

  import { ALL_TRACKS } from '$lib/music-tracks';
  import MusicVolume from '$lib/defence/ui/MusicVolume.svelte';
  import ScrollMore from '$lib/defence/ui/ScrollMore.svelte';

  function cycleTrack() {
    const i = ALL_TRACKS.findIndex((x) => x.id === field.musicTrack);
    field.setMusicTrack(ALL_TRACKS[(i + 1) % ALL_TRACKS.length].id);
  }

  const GUEST_KEY = 'gotiga_battle_guest';
  const coop = new CoopSession();
  const hashOf = (s: string) => [...s].reduce((h, c) => (h * 31 + c.charCodeAt(0)) >>> 0, 7);

  let home = $state<DefenceHome | null>(null);
  let cards = $state<BattleCard[]>([]);
  type Fig = { id: string; slug?: string | null; faceImageLargeUrl?: string | null; faceImageUrl?: string | null };
  let figurines = $state<Fig[]>([]);
  let token = $state<string | null>(null);
  let fault = $state<string | null>(null);
  let rooms = $state<CoopRoomSummary[]>([]);
  let workId = $state<string | null>(null);
  let hard = $state(false);
  let password = $state('');
  let joinKey = $state('');
  let joinPassword = $state('');
  let busy = $state(false);
  /** Своя карта для места: нет выбора — первая своя или карта гостя. */
  let cardId = $state('');
  /** Общая карта, выбранная при создании: ставится сразу после создания (сервер принимает при создании только свою). */
  let sharedSlug = $state('');
  let catalog = $state<Catalog | null>(null);
  let canvas = $state<HTMLCanvasElement | null>(null);
  let poll = 0;
  const BINDS_KEY = 'gotiga_defence_coop_binds';
  /** Источник ввода каждого места на этом экране; хранится в браузере. */
  let assign = $state<Record<number, Source>>({});
  /** Чья «Подготовка» открыта на этом экране. */
  let activeSeat = $state(0);
  /** Зритель: смотрит партию без места (ссылка `?watch=`). */
  let watchId = $state<string | null>(null);
  let watchPassword = $state('');
  /** Шаг окна до входа в партию; в партии открыт шаг «Игроки». */
  type Step = 'party' | 'work';
  let step = $state<Step>('party');
  const STEPS = ['party', 'work', 'players'] as const;
  const STEP_NAME: Record<(typeof STEPS)[number], TranslationKey> = { party: 'coopStepParty', work: 'coopWork', players: 'coopStepPlayers' };

  const fieldLabels = $derived({
    land: Object.fromEntries(Object.entries(LAND_KEY).map(([k, key]) => [k, $t(key)])),
    sec: $t('defenceSecShort'),
    range: $t('defenceRange'),
    boss: $t('defencePestSunBoss'),
    quench: $t('defenceQuenchHere'),
    special: $t('defenceSpecial'),
    specialReady: $t('defenceSpecialReady'),
    boostBar: $t('defenceBoostBar'),
    eventSwarm: $t('defenceEventSwarm'),
    eventDraft: $t('defenceEventDraft'),
    eventRush: $t('defenceEventRush'),
    eventIn: $t('defenceEventIn'),
  });
  const field = new CoopField(coop, () => fieldLabels, () => hashOf(coop.lobby?.work ?? ''));

  const works = $derived(home?.works ?? []);
  const workTitle = (slug: string) => {
    const f = figurines.find((x) => x.slug === slug || x.id === slug);
    return f ? workName(f as unknown as Parameters<typeof workName>[0], $lang) : slug;
  };
  const workPic = (slug: string | null) => {
    const f = figurines.find((x) => x.slug === slug || x.id === slug);
    return f?.faceImageUrl ?? f?.faceImageLargeUrl ?? undefined;
  };
  const lobby = $derived(coop.lobby);
  const at = $derived(lobby ? 'players' : step);
  const watching = $derived(!!watchId && !!lobby && coop.you.length === 0);
  const view = $derived<DefenceState | null>(coop.viewFor(coop.you.includes(activeSeat) ? activeSeat : coop.seat));
  const viewSeat = $derived(coop.you.includes(activeSeat) ? activeSeat : coop.seat);
  /** Двое на одном экране: после волны страница делится на две половины, у каждого свои награда, «Магазин» и оружие. */
  const split = $derived(coop.you.length === 2 ? coop.you : null);
  const splitViewA = $derived(split ? coop.viewFor(split[0]) : null);
  const splitViewB = $derived(split ? coop.viewFor(split[1]) : null);
  const between = $derived(!!view && view.phase === 'ready' && lobby?.phase === 'playing');
  const cardOf = (slug: string) => cards.find((c) => c.slug === slug);
  const pending = $derived(!!coop.game?.players?.some((p) => p.offer.length > 0));
  const ownCards = $derived(home?.guest ? [] : cards.filter((c) => home?.ownCards.includes(c.id)));
  /** Карты для смены в ожидании: общие (карты гостя) и свои — любому месту этого экрана; на добавленном месте своя карта играет без уровня. */
  const pickable = $derived([
    ...cards.filter((c) => home?.guestCards.includes(c.slug)).map((card) => ({ card, own: false })),
    ...ownCards.filter((c) => !home?.guestCards.includes(c.slug)).map((card) => ({ card, own: true })),
  ]);
  /** Общие карты (карты гостя), кроме тех, что у человека есть своими: они в «Ваших». */
  const sharedCards = $derived(cards.filter((c) => home?.guestCards.includes(c.slug) && !ownCards.some((o) => o.id === c.id)));
  const levelOf = (id: string) => home?.levels.find((l) => l.cardId === id);
  /** Нажатие на выбранную карту снимает выбор: тогда берётся первая свободная. */
  function pickCard(c: BattleCard, own: boolean) {
    const was = own ? cardId === c.id : sharedSlug === c.slug;
    cardId = !was && own ? c.id : '';
    sharedSlug = !was && !own ? c.slug : '';
  }
  const hardOpen = $derived(!!works.find((w) => w.figurineId === workId)?.won || !!home?.hardOpen);

  const ERR: Record<string, TranslationKey> = {
    coopBadPassword: 'coopErrPassword',
    coopFull: 'coopErrFull',
    coopNoRoom: 'coopErrNoRoom',
    coopStarted: 'coopErrStarted',
    coopSeatsFull: 'coopErrSeats',
    coopCardTaken: 'coopErrCard',
    coopAlreadySeated: 'coopErrSeated',
    coopOneRoom: 'coopErrSeated',
    coopOff: 'coopErrOff',
    hardClosed: 'coopErrHard',
    notOrganizer: 'coopErrOrganizer',
    coopNotReady: 'coopErrReady',
    coopRewardsPending: 'coopErrRewards',
    coopWatchFull: 'coopErrSeats',
    coopNotSeated: 'coopErrGeneric',
    noDust: 'coopErrDust',
    giftLimit: 'coopErrGiftLimit',
    badAmount: 'coopErrAmount',
    noSuchSeat: 'coopErrAmount',
    notYourCard: 'coopErrMine',
    notYourSeat: 'coopErrMine',
    coopTooFast: 'coopErrFast',
    notBetweenWaves: 'coopErrBetween',
    unauthorized: 'coopErrAuth',
    closed: 'coopErrClosed',
    unreachable: 'coopErrUnreachable',
    coopLocalTaken: 'coopErrLocal',
    coopWaitReturn: 'coopErrWait',
    badName: 'coopErrName',
  };
  const say = (word: string | null | undefined) => {
    const w = (word ?? '').replace(/^.*defence:/, '').replace(/["}].*$/, '');
    return w ? $t(ERR[w] ?? 'coopErrGeneric') : null;
  };

  async function ensureToken(): Promise<string | null> {
    if (authStore.token) return authStore.token;
    let g: string | null = null;
    try {
      g = localStorage.getItem(GUEST_KEY);
    } catch {
      g = null;
    }
    if (g) return g;
    try {
      g = await api.startBattleGuest();
      try {
        localStorage.setItem(GUEST_KEY, g);
      } catch {
        // Хранилище закрыто — гость живёт до закрытия вкладки.
      }
      return g;
    } catch {
      fault = $t('battleGuestUnavailable');
      return null;
    }
  }

  async function refresh() {
    if (!token || lobby) return;
    try {
      rooms = await api.coopList(token);
    } catch {
      rooms = [];
    }
  }

  async function guarded<T>(job: () => Promise<T>): Promise<T | null> {
    busy = true;
    fault = null;
    try {
      return await job();
    } catch (e) {
      fault = say(e instanceof ApiError ? e.message : String(e));
      return null;
    } finally {
      busy = false;
    }
  }

  async function create() {
    if (!token || !workId) return;
    const made = await guarded(() => api.coopCreate(token!, { figurineId: workId!, hard: hard && hardOpen, password: password || null, cardId: cardId || null }));
    if (!made) return;
    if (sharedSlug) {
      try {
        await api.coopCard(token, made.id, { card: sharedSlug, local: false });
      } catch {
        // Карту сменить не вышло — остаётся первая свободная, её можно сменить в ожидании.
      }
    }
    coop.connect(made.id, token, { password: password || undefined });
  }

  async function join(key: string, pw?: string) {
    if (!token || !key.trim()) return;
    const got = await guarded(() => api.coopJoin(token!, key.trim(), { password: pw || null, cardId: cardId || null }));
    if (!got) return;
    if (sharedSlug) {
      try {
        await api.coopCard(token, got.id, { card: sharedSlug, local: false });
      } catch {
        // Не вышло — остаётся первая свободная.
      }
    }
    coop.connect(got.id, token, { password: pw || undefined });
  }

  function watch() {
    if (!token || !watchId) return;
    coop.connect(watchId, token, { watch: true, password: watchPassword || undefined });
  }

  function leave() {
    remember(null);
    coop.leave();
    coop.lobby = null;
    coop.game = null;
    void refresh();
  }

  const watchUrl = $derived(lobby ? `${location.origin}/battles/defence/coop?watch=${lobby.id}` : '');
  async function copyWatch() {
    try {
      await navigator.clipboard.writeText(watchUrl);
    } catch {
      // Буфер закрыт — ссылка не скопирована.
    }
  }
  /** Источник места на этом экране: назначенный или по порядку мест. */
  const sourceOf = (seat: number): Source => {
    const i = coop.you.indexOf(seat);
    return assign[seat] ?? defaultSources(coop.you.length)[i] ?? 'kbA';
  };
  const chosen = $derived(Object.fromEntries(coop.you.map((s) => [s, sourceOf(s)])) as Record<number, Source>);
  const clash = $derived(!validAssignment(chosen));
  function setSource(seat: number, source: Source) {
    assign = { ...assign, [seat]: source };
    field.assign = assign;
    try {
      localStorage.setItem(BINDS_KEY, JSON.stringify(assign));
    } catch {
      // Хранилище закрыто — раскладка живёт до закрытия вкладки.
    }
  }
  /** Источник, с которого вошёл добавленный игрок: достаётся его месту, когда сервер пришлёт место. */
  let pendingSource: Source | null = null;
  /** Сколько мест было у экрана до просьбы добавить: источник назначается, когда их стало больше. */
  let pendingFrom = 0;
  async function addLocal(source?: Source) {
    if (!token) return;
    const taken = coop.you.map(sourceOf);
    pendingFrom = coop.you.length;
    pendingSource = source ?? nextFree(taken, ['kbB', 'kbA', 'mouse']);
    if (!(await guarded(() => coop.addLocal(token!)))) pendingSource = null;
  }
  /** Убрать добавленное место. Места после него сдвигаются на одно, и их источники ввода сдвигаются вместе с ними. */
  async function removeLocal(seat: number) {
    if (!token) return;
    const done = await guarded(async () => {
      await coop.removeLocal(token!, seat);
      return true;
    });
    if (!done) return;
    const next: Record<number, Source> = {};
    for (const [k, v] of Object.entries(assign)) {
      const n = Number(k);
      if (n !== seat) next[n > seat ? n - 1 : n] = v;
    }
    assign = next;
    field.assign = assign;
    try {
      localStorage.setItem(BINDS_KEY, JSON.stringify(assign));
    } catch {
      // Хранилище закрыто — раскладка живёт до закрытия вкладки.
    }
  }
  $effect(() => {
    const seats = coop.you;
    if (!pendingSource || seats.length <= pendingFrom) return;
    const source = pendingSource;
    pendingSource = null;
    untrack(() => setSource(seats[seats.length - 1], source));
  });
  $effect(() => {
    field.assign = assign;
  });

  let destroyed = false;
  const ROOM_KEY = 'gotiga_coop_room';
  const remember = (id: string | null) => {
    try {
      if (id) sessionStorage.setItem(ROOM_KEY, id);
      else sessionStorage.removeItem(ROOM_KEY);
    } catch {
      // Хранилище закрыто — возврат в партию после перезагрузки недоступен.
    }
  };
  // Партия запоминается, пока человек в ней сидит: после перезагрузки вкладки страница возвращает его на место.
  $effect(() => {
    if (lobby && coop.you.length && (lobby.phase === 'lobby' || lobby.phase === 'playing')) remember(lobby.id);
    else if (lobby && (lobby.phase === 'won' || lobby.phase === 'lost')) remember(null);
  });
  // Сервер сказал, что партии или места больше нет: запоминать нечего.
  $effect(() => {
    if (!lobby && (coop.error === 'coopNoRoom' || coop.error === 'coopNotSeated')) remember(null);
  });

  onMount(async () => {
    // Совместная игра занимает весь экран на всех шагах: шапка и подвал сайта скрыты.
    matchChrome.cover();
    try {
      const saved = JSON.parse(localStorage.getItem(BINDS_KEY) ?? '{}') as Record<number, Source>;
      assign = Object.fromEntries(Object.entries(saved).filter(([, v]) => (SOURCES as string[]).includes(v))) as Record<number, Source>;
    } catch {
      assign = {};
    }
    token = await ensureToken();
    if (destroyed) return;
    try {
      const [deck, list, h] = await Promise.all([api.getBattleCards(), api.getFigurinesPage().then((r) => r.items), api.getDefenceHome(token)]);
      cards = deck.filter((c) => c.kind === 'unit');
      figurines = list as unknown as Fig[];
      home = h;
      workId = h.works[0]?.figurineId ?? null;
    } catch {
      fault = $t('defenceLoadFault');
    }
    const want = new URLSearchParams(location.search).get('join');
    if (want) joinKey = want;
    watchId = new URLSearchParams(location.search).get('watch');
    if (destroyed) return;
    let back: string | null = null;
    try {
      back = sessionStorage.getItem(ROOM_KEY);
    } catch {
      back = null;
    }
    if (back && token && !watchId && !want) coop.connect(back, token);
    await refresh();
    // Страницу могли покинуть, пока шли запросы: таймер после этого не заводится.
    if (!destroyed) poll = window.setInterval(refresh, 5000);
  });

  onDestroy(() => {
    matchChrome.uncover();
    destroyed = true;
    window.clearInterval(poll);
    field.destroy();
    coop.close();
  });

  // Экран сменился (меню, ожидание, бой): страница показывается с начала, а не с места прошлого экрана.
  $effect(() => {
    void lobby?.phase;
    window.scrollTo(0, 0);
  });

  // Холст появляется, когда идёт игра: поле берёт его и рисует.
  $effect(() => {
    if (canvas) field.mount(canvas);
    return () => field.destroy();
  });

  // Картинки: работа и карты по местам.
  // Перерисовываются только при смене работы или набора карт: смена организатора и голоса картинки не трогают.
  const imageKey = $derived(lobby && lobby.phase !== 'lobby' ? `${lobby.work}|${lobby.seats.map((s) => s.card).join(',')}|${cards.length}|${figurines.length}` : '');
  $effect(() => {
    if (!imageKey) return;
    const l = untrack(() => lobby);
    if (!l) return;
    const f = figurines.find((x) => x.slug === l.work || x.id === l.work);
    field.setImages(
      f?.faceImageLargeUrl ?? f?.faceImageUrl ?? undefined,
      l.seats.map((s) => cardOf(s.card)?.artUrl ?? undefined),
      home?.images ?? {},
    );
  });

  // Цены «Магазина» и проверка земель берёт модуль движка: он знает числа партии.
  $effect(() => {
    const g = coop.game;
    if (!g || g.phase !== 'ready' || !g.balance) return;
    void loadEngine().then((e) => {
      if (e.load(g)) catalog = e.catalog();
    });
  });

  let engineReady = $state<Awaited<ReturnType<typeof loadEngine>> | null>(null);
  $effect(() => {
    void loadEngine().then((e) => (engineReady = e));
  });
  /** Движок в браузере отвечает про клетку по своему состоянию, а партия лежит на сервере: перед ответом
   *  ему отдают вид текущего места (один раз на каждый новый вид, не на каждую клетку). */
  let engineSeen: unknown = null;
  const place = (cx: number, cy: number) => {
    if (!engineReady || !view) return false;
    if (engineSeen !== view) {
      engineSeen = view;
      if (!engineReady.load(view)) engineSeen = null;
    }
    return engineSeen === view && engineReady.canPlace(cx, cy);
  };

  // Отказ команды живёт недолго: показывается в строке боя и сам уходит.
  $effect(() => {
    // Постоянные: партию закрыли, связь не вернулась, вход закрыт — их строка не гаснет.
    // Вне партии (меню, просмотр) отказ остаётся на виду, пока человек не сделает следующее действие.
    if (!coop.error || !lobby || ['closed', 'unreachable', 'unauthorized'].includes(coop.error)) return;
    const id = window.setTimeout(() => (coop.error = null), 4000);
    return () => window.clearTimeout(id);
  });

  const hpOf = (i: number) => {
    const f = coop.game?.squad[i];
    return f ? Math.max(0, Math.round((f.hp / Math.max(1, f.maxHp)) * 100)) : 0;
  };
  const dustOf = (i: number) => (coop.game as unknown as { players?: { dust: number }[] } | null)?.players?.[i]?.dust ?? 0;
  const seatName = (i: number) => lobby?.seats[i]?.name ?? `${i + 1}`;
  /** Места для левой страницы «Подготовки»: имя, карта, здоровье и невзятая награда. */
  const prepCrew = $derived(
    (lobby?.seats ?? []).map((s) => {
      const f = coop.game?.squad[s.seat];
      return {
        seat: s.seat,
        name: s.name,
        art: cardOf(s.card)?.artUrl ?? null,
        hpPct: hpOf(s.seat),
        hpText: f ? `${Math.max(0, Math.round(f.hp))} / ${Math.round(f.maxHp)}` : '',
        mine: coop.you.includes(s.seat),
        picking: (((coop.game as unknown as { players?: { offer: string[] }[] } | null)?.players?.[s.seat]?.offer.length) ?? 0) > 0,
      };
    }),
  );
</script>

{#snippet cardGrid(list: BattleCard[], own: boolean)}
  <ul class="pool cardgrid">
    {#each list as c (c.id)}
      {@const on = (own ? cardId === c.id : sharedSlug === c.slug)}
      <li>
        <button
          type="button" class="ico" class:on role="radio" aria-checked={on}
          title={cardTitle(c, $lang)} aria-label={cardTitle(c, $lang)}
          style:background-image={c.artUrl ? `url(${c.artUrl})` : undefined}
          onclick={() => pickCard(c, own)}
        >
          {#if !c.artUrl}<span class="ini">{cardTitle(c, $lang).slice(0, 1)}</span>{/if}
          {#if own && levelOf(c.id)}<span class="lv">{levelOf(c.id)?.level}</span>{/if}
          {#if on}<Stamp />{/if}
        </button>
      </li>
    {/each}
  </ul>
{/snippet}

<svelte:head>
  <title>{$t('coopTitle')}</title>
</svelte:head>

{#if lobby && lobby.phase !== 'lobby'}
<main class="coop defence">
    <section class="stage">
      <div class="hud" class:prepping={between && !watching && lobby.phase !== 'won' && lobby.phase !== 'lost'} role="status">
        {#if coop.game}
          <strong>{$t('defenceWave').replace('{n}', String(Math.min(coop.game.wave + 1, coop.game.waves))).replace('{total}', String(coop.game.waves))}</strong>
          {#if between}
            <span class="workhp">{$t('coopWork')}: {coop.game.work.hp} / {coop.game.work.maxHp}</span>
          {:else}
            <span>{coop.game.pests.length + coop.game.spawns.length}</span>
          {/if}
        {/if}
        <ul class="people">
          {#each lobby.seats as s (s.seat)}
            <li class:you={coop.you.includes(s.seat)} class:away={!s.connected}>
              <span>{seatName(s.seat)}</span>
              {#if coop.you.includes(s.seat) && coop.you.length > 1}<span class="legend">{LEGEND[sourceOf(s.seat)]}</span>{/if}
              <i class="bar"><b style:width={`${hpOf(s.seat)}%`}></b></i>
              <em>{dustOf(s.seat)}</em>
              {#if coop.you.includes(s.seat)}
                {#each coop.game?.squad[s.seat]?.weapons ?? [] as w, i (i)}
                  <button type="button" class="arm" title={$t(weaponKey(w.kind))} onclick={() => field.dropWeapon(s.seat, i)}>
                    {$t(weaponKey(w.kind))}{w.bought ? '' : ` ·${w.charges}`}
                  </button>
                {/each}
              {/if}
            </li>
          {/each}
        </ul>
        {#if lobby.paused}<span class="paused">{$t('coopPaused')}</span>{/if}
        {#if watching}<span class="quiet">{$t('coopWatching')}</span>{/if}
        {#if coop.error}<span class="paused" role="alert">{say(coop.error)}</span>{/if}
        {#if coop.link !== 'open'}<span class="paused">{$t('coopConnecting')}</span>{/if}
        <span class="grow"></span>
        <button type="button" onclick={cycleTrack}>{$t('defenceMusic')}: {$t((ALL_TRACKS.find((x) => x.id === field.musicTrack)?.nameKey ?? 'defenceMusic') as TranslationKey)}</button>
        <MusicVolume />
        {#if !watching}
          {#if coop.isOrganizer}<button type="button" onclick={copyWatch}>{$t('coopWatchCopy')}</button>{/if}
          {#if lobby.paused === 'vote'}
            <button type="button" onclick={() => coop.resume()}>{$t('coopResume')}</button>
          {:else}
            <button type="button" onclick={() => coop.voteFor('pause')}>{$t('defencePause')}</button>
          {/if}
          <button type="button" onclick={() => coop.voteFor('giveUp')}>{$t('coopGiveUp')}</button>
        {/if}
        {#if coop.vote}
          <span class="quiet">{coop.vote.kind === 'giveUp' ? $t('coopGiveUp') : $t('defencePause')} · {$t('coopVote').replace('{yes}', String(coop.vote.yes)).replace('{of}', String(coop.vote.of))}</span>
          {#if !watching}<button type="button" onclick={() => coop.voteFor(coop.vote!.kind as 'pause' | 'giveUp', false)}>{$t('coopVoteNo')}</button>{/if}
        {/if}
        <button type="button" onclick={leave}>{$t('defenceLeave')}</button>
      </div>

      <div class="playarea">
      <canvas
        bind:this={canvas}
        class="field"
        class:covered={between && !watching && lobby.phase !== 'won' && lobby.phase !== 'lost'}
        aria-label={$t('coopTitle')}
        onpointermove={field.onPointerMove}
        onpointerleave={field.onPointerLeave}
        onpointerdown={field.onPointerDown}
        onmousedown={field.onMouseDown}
        oncontextmenu={(e) => e.preventDefault()}
      ></canvas>

      {#if lobby.phase === 'won' || lobby.phase === 'lost'}
        <div class="over">
          <h2>{lobby.phase === 'won' ? $t('defenceWon') : $t('defenceLost')}</h2>
          {#if coop.game}
            <p>{(lobby.phase === 'won' ? $t('defenceWonText') : $t('defenceLostText')).replace('{n}', String(Math.min(coop.game.wave, coop.game.waves))).replace('{total}', String(coop.game.waves))}</p>
          {/if}
          <div class="row">
            <button type="button" class="primary" onclick={leave}>{$t('coopBackToMenu')}</button>
            <a class="link" href="/battles/defence">{$t('coopBack')}</a>
          </div>
        </div>
      {:else if between && view && !watching}
        <div class="wiz prepwiz">
          <div class="bk" class:splitbk={!!split}>
            {#if split && splitViewA && splitViewB}
              <CoopPrep
              game={splitViewA}
              seat={split[0]}
              {catalog}
              canPlace={place}
              crew={prepCrew}
              work={{ title: workTitle(lobby.work), pic: workPic(lobby.work) ?? null }}
              isOrganizer={coop.isOrganizer}
              {pending}
              onnext={() => coop.nextWave()}
              onleave={leave}
              onsend={(c) => coop.command(c, split[0])}
              weaponValue={(slot, index) => engineReady?.weaponValue(slot, index) ?? 0}
              weaponNumbers={(slot) => engineReady?.weaponNumbers(slot) ?? null}
              half="a"
            />
              <CoopPrep
              game={splitViewB}
              seat={split[1]}
              {catalog}
              canPlace={place}
              crew={prepCrew}
              work={{ title: workTitle(lobby.work), pic: workPic(lobby.work) ?? null }}
              isOrganizer={coop.isOrganizer}
              {pending}
              onnext={() => coop.nextWave()}
              onleave={leave}
              onsend={(c) => coop.command(c, split[1])}
              weaponValue={(slot, index) => engineReady?.weaponValue(slot, index) ?? 0}
              weaponNumbers={(slot) => engineReady?.weaponNumbers(slot) ?? null}
              half="b"
            />
            {:else}
            <CoopPrep
              game={view}
              seat={viewSeat}
              {catalog}
              canPlace={place}
              crew={prepCrew}
              work={{ title: workTitle(lobby.work), pic: workPic(lobby.work) ?? null }}
              isOrganizer={coop.isOrganizer}
              {pending}
              onselect={(seat) => (activeSeat = seat)}
              onnext={() => coop.nextWave()}
              onleave={leave}
              onsend={(c) => coop.command(c, viewSeat)}
              weaponValue={(slot, index) => engineReady?.weaponValue(slot, index) ?? 0}
              weaponNumbers={(slot) => engineReady?.weaponNumbers(slot) ?? null}
            />
            {/if}
          </div>
        </div>
      {/if}
      </div>
    </section>
</main>
{:else}
<main class="wiz defence">
  <div class="door">
    <a class="back" href="/battles/defence">‹ {$t('coopBack')}</a>
  </div>
  {#if home && !home.enabled}
    <p class="quiet">{$t('coopErrOff')}</p>
  {:else}
    <div class="room" style:background-image={home?.images?.room ? `url(${home.images.room})` : undefined}>
      <div class="bk">
        <h1 class="kicker">{$t('defenceTitle')} · {$t('coopTitle')}</h1>
        {#if lobby || !watchId}
          <ol class="rib" aria-label={$t('defenceWizStepsLabel')}>
            {#each STEPS as st, i (st)}
              <li class:now={st === at} class:past={i < STEPS.indexOf(at)}>
                <button type="button" aria-current={st === at ? 'step' : undefined} disabled={st !== at && (!!lobby || st === 'players')} onclick={() => (step = st as Step)}>
                  {i + 1}<span class="t">&nbsp;{$t(STEP_NAME[st])}</span>
                </button>
              </li>
            {/each}
          </ol>
        {/if}

        {#if lobby}
          <CoopLobby
            {lobby}
            you={coop.you}
            isOrganizer={coop.isOrganizer}
            {watching}
            {cards}
            {pickable}
            title={workTitle(lobby.work)}
            picture={workPic(lobby.work)}
            {busy}
            fault={say(coop.error) ?? fault}
            {clash}
            linkClosed={coop.link === 'closed'}
            {sourceOf}
            onsource={setSource}
            onready={(r) => coop.ready(r)}
            onstart={() => coop.start()}
            onleave={leave}
            onaddlocal={addLocal}
            onremovelocal={removeLocal}
            onrename={(seat, name) => token && guarded(() => coop.renameLocal(token!, seat, name))}
            oncard={(slug, seat, local) => token && guarded(() => coop.setCard(token!, slug, seat, local))}
          />
        {:else if watchId}
          <div class="pg left">
            <h2>{$t('coopWatchTitle')}</h2>
            <p class="sub">{$t('coopWatching')}</p>
            <div class="scene"></div>
          </div>
          <div class="pg right">
            {#if fault || coop.error}<p class="fault" role="alert">{say(coop.error) ?? fault}</p>{/if}
            <label class="entry">
              <span>{$t('coopPassword')}</span>
              <input type="password" bind:value={watchPassword} autocomplete="off" maxlength="40" />
            </label>
          </div>
          <div class="nav">
            <a class="btn" href="/battles/defence/coop">{$t('coopBack')}</a>
            <button type="button" class="btn primary" disabled={!token} onclick={watch}>{$t('coopWatchGo')}</button>
          </div>
        {:else if step === 'party'}
          <div class="pg left">
            <h2>{$t('coopTitle')}</h2>
            <p class="sub">{$t('coopIntro')}</p>
            <div class="scene" style:background-image={workPic(workId) ? `url(${workPic(workId)})` : undefined}></div>
          </div>
          <div class="pg right">
            {#if fault}<p class="fault" role="alert">{fault}</p>{/if}
            <h3>{$t('coopCreate')}</h3>
            <button type="button" class="card" onclick={() => (step = 'work')}>
              <strong>{$t('coopCreate')}</strong>
              <small>{$t('coopNewRoomText')}</small>
            </button>

            <h3>{$t('coopJoinCode')}</h3>
            <form class="join" onsubmit={(e) => { e.preventDefault(); void join(joinKey, joinPassword); }}>
              <label class="entry">
                <span>{$t('coopCode')}</span>
                <input type="text" bind:value={joinKey} maxlength="40" autocomplete="off" autocapitalize="characters" />
              </label>
              <label class="entry">
                <span>{$t('coopPassword')}</span>
                <input type="password" bind:value={joinPassword} autocomplete="off" maxlength="40" />
              </label>
              <button type="submit" class="btn" disabled={busy || !joinKey.trim()}>{$t('coopJoinGo')}</button>
            </form>

            <h3>{$t('coopOpenRooms')}</h3>
            {#if rooms.length === 0}
              <p class="note">{$t('coopNoRooms')}</p>
            {/if}
            <ul class="rooms">
              {#each rooms as r (r.id)}
                <li>
                  <span class="what">
                    <strong>{workTitle(r.work)}</strong>
                    <small>{r.hard ? $t('defenceHard') : $t('defenceModeCalm')} · {$t('coopSeatsTaken').replace('{n}', String(r.taken)).replace('{total}', String(r.seats))}{#if r.locked} · {$t('coopLocked')}{/if}</small>
                  </span>
                  <button type="button" class="btn small" disabled={busy} onclick={() => (r.locked ? (joinKey = r.id) : join(r.id))}>{$t('coopJoinGo')}</button>
                </li>
              {/each}
            </ul>
            <ScrollMore lift="0px" bleed="1.6rem" fadeBottom="-1.4rem" bg="#f8f1e7" />
          </div>
          <div class="nav">
            <a class="btn" href="/battles/defence">{$t('defenceWizBack')}</a>
            <button type="button" class="btn primary" onclick={() => (step = 'work')}>{$t('defenceWizNext')}</button>
          </div>
        {:else}
          <div class="pg left">
            <h2>{workId ? workTitle(workId) : $t('coopWork')}</h2>
            <div class="scene" style:background-image={workPic(workId) ? `url(${workPic(workId)})` : undefined}>
              <div class="badges"><span>{hard && hardOpen ? $t('defenceHard') : $t('defenceModeCalm')}</span>{#if password}<span>{$t('coopLocked')}</span>{/if}</div>
            </div>
            <p class="note">{$t('coopRewardsNote')}</p>
          </div>
          <div class="pg right">
            {#if fault}<p class="fault" role="alert">{fault}</p>{/if}
            <h3>{$t('coopWork')}</h3>
            <ul class="works">
              {#each works as w (w.figurineId)}
                {@const on = workId === w.figurineId}
                <li>
                  <button type="button" class="work" class:on aria-pressed={on} onclick={() => (workId = w.figurineId)}>
                    <span class="pic" style:background-image={workPic(w.figurineId) ? `url(${workPic(w.figurineId)})` : undefined}></span>
                    <span class="cap">{workTitle(w.figurineId)}</span>
                    {#if on}<Stamp />{/if}
                  </button>
                </li>
              {/each}
            </ul>

            <h3>{$t('defenceModeLabel')}</h3>
            <div class="row" role="radiogroup" aria-label={$t('defenceModeLabel')}>
              <button type="button" role="radio" aria-checked={!(hard && hardOpen)} class="card" class:on={!(hard && hardOpen)} onclick={() => (hard = false)}>
                <strong>{$t('defenceModeCalm')}</strong>
                <small>{$t('defenceWizCalmShort')}</small>
              </button>
              <button type="button" role="radio" aria-checked={hard && hardOpen} class="card hardcard" class:on={hard && hardOpen} disabled={!hardOpen} onclick={() => (hard = true)}>
                <strong>{$t('defenceHard')}</strong>
                <small>{$t('defenceWizHardShort')}</small>
                {#if !hardOpen}<span class="lock">{$t('defenceModeHardLocked')}</span>{/if}
              </button>
            </div>

            {#if ownCards.length || sharedCards.length}
              <h3>{$t('coopCard')}</h3>
              <div class="cardgroups" role="radiogroup" aria-label={$t('coopCard')}>
                {#if ownCards.length}
                  <h4>{$t('coopCardsOwn')}</h4>
                  {@render cardGrid(ownCards, true)}
                {/if}
                {#if sharedCards.length}
                  <h4>{$t('coopCardsShared')}</h4>
                  {@render cardGrid(sharedCards, false)}
                {/if}
              </div>
              {#if !cardId && !sharedSlug}<p class="note">{$t('coopCardAutoHint')}</p>{/if}
            {/if}

            <label class="entry">
              <span>{$t('coopPassword')}</span>
              <input type="password" bind:value={password} autocomplete="off" maxlength="40" />
            </label>
            <ScrollMore lift="0px" bleed="1.6rem" fadeBottom="-1.4rem" bg="#f8f1e7" />
          </div>
          <div class="nav">
            <button type="button" class="btn" onclick={() => (step = 'party')}>{$t('defenceWizBack')}</button>
            <button type="button" class="btn primary" disabled={busy || !workId} onclick={create}>{$t('coopCreateGo')}</button>
          </div>
        {/if}
      </div>
    </div>
  {/if}
</main>
{/if}

<style>
  /* На весь экран: страница занимает высоту окна, шапка управления сверху, поле или подготовка под ней. */
  .coop { max-width: none; height: 100dvh; box-sizing: border-box; margin: 0; padding: 0.5rem 0.7rem; display: flex; flex-direction: column; color: #34251c; }
  .coop h2 { margin: 0 0 0.5rem; font-size: 1.05rem; }
  .entry { display: flex; flex-direction: column; gap: 0.2rem; font-size: 0.85rem; color: #6f3b24; }
  .entry input { padding: 0.45rem 0.55rem; border: 1px solid #6f3b24; border-radius: 0.2rem; background: #fff; font: inherit; color: #34251c; }
  .join { display: grid; grid-template-columns: 1fr 1fr auto; gap: 0.5rem; align-items: end; }
  .btn.small { padding: 0.35rem 0.9rem; font-size: 0.92rem; }
  a.btn { text-decoration: none; display: inline-block; }
  .rooms li { display: flex; align-items: center; justify-content: space-between; gap: 0.6rem; padding: 0.45rem 0.6rem; border: 2px solid #d8c6b1; background: #fffaf2; }
  .rooms .what { display: grid; min-width: 0; }
  .rooms small { color: #6f3b24; font-size: 0.78rem; }
  @media (max-width: 34rem) { .join { grid-template-columns: 1fr; } }
  .fault { color: #a02a1c; }
  .quiet { color: #7a6556; }
  .rooms { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 0.4rem; }
  .coop .row { display: flex; flex-wrap: wrap; gap: 0.6rem; align-items: center; margin-top: 0.6rem; }
  .stage { position: relative; display: flex; flex-direction: column; gap: 0.4rem; flex: 1; min-height: 0; }
  .hud { display: flex; flex-wrap: wrap; align-items: center; gap: 0.3rem 0.8rem; padding: 0.3rem 0.6rem; font-size: 0.85rem; background: #fffaf2; border: 1px solid #d8c6b1; border-radius: 4px; }
  .hud button { padding: 0.15rem 0.5rem; font: inherit; font-size: 0.82rem; color: #6f3b24; background: transparent; border: 1px solid transparent; border-radius: 3px; cursor: pointer; text-decoration: underline; text-underline-offset: 3px; }
  .hud button:hover { border-color: #c65f3c; }
  .hud.prepping .people { display: none; }
  .workhp { color: #6f3b24; }
  .people { display: flex; gap: 0.8rem; list-style: none; margin: 0; padding: 0; }
  .people li { display: flex; align-items: center; gap: 0.4rem; font-size: 0.85rem; }
  .people li.you { font-weight: 600; }
  .people li.away { opacity: 0.5; }
  .bar { display: inline-block; width: 4rem; height: 0.5rem; background: #e6d8c4; border-radius: 3px; overflow: hidden; }
  .bar b { display: block; height: 100%; background: #6a9a3a; }
  .people .arm { padding: 0.05rem 0.4rem; font-size: 0.72rem; background: #fffaf2; border: 1px solid #d8c6b1; color: #6f3b24; cursor: pointer; }
  .people .arm:hover { border-color: #c65f3c; }
  .people em { font-style: normal; color: #c65f3c; }
  .paused { color: #a02a1c; font-weight: 600; }
  .grow { flex: 1; }
  /* Поле вписывается в оставшуюся высоту окна с сохранением пропорций 16:10. */
  .field { width: min(100cqw, 160cqh); height: auto; aspect-ratio: 16 / 10; justify-self: center; align-self: center; background: #f1e6d4; border: 1px solid #d8c6b1; border-radius: 6px; touch-action: none; }
  .playarea { display: grid; flex: 1; min-height: 0; container-type: size; }
  .playarea > * { grid-area: 1 / 1; min-width: 0; }
  .field.covered { visibility: hidden; }
  .prepwiz { padding: 0; max-width: none; margin: 0; height: 100%; min-height: 0; }
  .prepwiz :global(.bk) { height: 100%; min-height: 0; max-width: none; }
  /* Компьютер: у всех экранов совместной игры книга фиксированной высоты, правая страница прокручивается,
     кнопки стоят в нижней панели (фон и линия), содержимое не уходит под них. */
  @media (min-width: 52.01rem) {
    :global(.wiz .bk.splitbk > .nav) { left: 0; right: 0; }
    :global(.wiz .bk > .nav) { left: 50%; right: 0; bottom: 0; padding: 0.8rem 1.6rem; background: #f8f1e7; border-top: 1px solid #d8c6b1; align-items: center; }
    :global(.wiz .bk > .pg.right) { padding-bottom: 6.6rem; }
    :global(.wiz .bk > .nav .btn.primary) { padding: 0.7rem 1.8rem; }
  }
  /* Список работ не сжимается в полоску, когда ниже идут режим, карта и пароль: своя высота, внутри прокручивается. */
  :global(.wiz .bk > .pg.right .works) { flex: none; min-height: 8rem; max-height: 15rem; }
  @media (max-width: 52rem) {
    :global(.wiz .bk > .nav) { flex-wrap: wrap; align-items: center; }
  }
  .over { position: relative; z-index: 2; margin: 0.5rem; display: flex; flex-direction: column; gap: 0.5rem; background: rgb(248 241 231 / 0.96); border-radius: 6px; padding: 0.5rem; overflow: auto; }
  .over { align-items: center; justify-content: center; text-align: center; }
  .legend { font-size: 0.8rem; color: #7a6556; }
</style>
