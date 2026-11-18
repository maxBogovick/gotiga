// Партия «Обороны работы» на странице: состояние, загрузка, команды серверу,
// волны. Правил игры здесь нет (они в движке `defence-core`), рисования и
// ввода тоже: их делает страница через `DefenceHooks`. Страница читает и пишет
// поля, панели получают их пропсами.

import { loadShotControl, saveShotControl, type ShotControl } from './shotControl';
import { get } from 'svelte/store';
import { t, lang, type TranslationKey } from '$lib/i18n';
import { api, ApiError } from '$lib/api';
import { interact } from '$lib/analytics';
import { authStore } from '$lib/stores/auth.svelte';
import { matchChrome } from '$lib/stores/match-chrome.svelte';
import { sfx } from '$lib/sfx';
import type { BattleCard, BattleFrame, FigurineListItem, Motion } from '$lib/types/api';
import {
  loadEngine,
  COLS,
  ROWS,
  type Catalog,
  type CardWeaponNumbers,
  type DefenceCommand,
  type DefenceEvent,
  type DefenceHome,
  type DefenceRun,
  type DefenceState,
  type Condition,
  CONDITIONS,
  type DefenceWork,
  type Engine,
  type Group,
  type LandKind,
  type OfferKind,
  type Up,
  type PestKind,
  type Side,
  type Unlock,
} from './engine';
import { cardTitle, type PrepTab } from './ui/view';
import { FrameMeter } from './frames';

export const SQUAD = 3;
const SQUAD_KEY = 'gotiga_defence_squad';
const SQUAD_DEFAULT = 2;

/** Запомненный размер отряда, 1–3; нет записи или она испорчена — два. */
function readSquadSize(): number {
  try {
    const n = Number(localStorage.getItem(SQUAD_KEY));
    return Number.isInteger(n) && n >= 1 && n <= SQUAD ? n : SQUAD_DEFAULT;
  } catch {
    return SQUAD_DEFAULT;
  }
}
const BOOST_STRIP_KEY = 'gotiga_defence_boost_strip';

/** Как показывать окно усиления: полосой снизу без затемнения (`1`) или на весь экран. */
function readBoostStrip(): boolean {
  try {
    return localStorage.getItem(BOOST_STRIP_KEY) === '1';
  } catch {
    return false;
  }
}
const GUEST_KEY = 'gotiga_battle_guest';
const RIBBON_GAP_SECONDS = 2;
const TIPS_KEY = 'gotiga_defence_tips';

/** Подсказки про босса, которые игрок уже усвоил: показываются, пока не усвоены. */
type Learned = { mirror: boolean; fire: boolean; arms: boolean };

function readLearned(): Learned {
  try {
    const raw = JSON.parse(localStorage.getItem(TIPS_KEY) ?? '{}');
    return { mirror: !!raw.mirror, fire: !!raw.fire, arms: !!raw.arms };
  } catch {
    return { mirror: false, fire: false, arms: false };
  }
}

function writeLearned(l: Learned) {
  try {
    localStorage.setItem(TIPS_KEY, JSON.stringify(l));
  } catch {
    // Хранилище закрыто: подсказка просто покажется снова.
  }
}

const tr = (key: TranslationKey) => get(t)(key);

/** Что страница делает со своей стороны: рисует поле, ведёт цикл и ввод,
 *  грузит картинки. Сессия вызывает это в нужные моменты и ничего о них не знает. */
export interface DefenceHooks {
  /** Картинки, которые прислал сервер вместе с `home`. */
  images(images: Record<string, string | null | undefined>): void;
  /** Партия открыта (`run` и `game` уже стоят): сбросить вспышки и движения,
   *  загрузить картинки работы и отряда, запустить цикл. */
  entered(run: DefenceRun): void;
  /** Отряд сменился заменой: картинки карт — заново. */
  squadChanged(): void;
  /** Волна началась: обнулить нажатые клавиши и накопленное время. */
  waveBegun(): void;
  /** Событие движка за шаг: звуки, вспышки, движения карт. */
  event(e: DefenceEvent, now: number): void;
  /** Конец волны: поле может задержать итог, пока доигрывает гибель босса. */
  finale(): Promise<void>;
  /** Вернуть фокус на поле, когда оно открылось. */
  focusField(): void;
  /** Страница закрыла партию (возврат к выбору): остановить цикл. */
  left(): void;
}

/** Шаги мастера начала партии. «resume» стоит первым, только если есть открытая партия. */
export type WizardStep = 'resume' | 'mode' | 'work' | 'squad' | 'ready';
export const WIZARD_STEPS: WizardStep[] = ['mode', 'work', 'squad', 'ready'];

const MIRROR_TIP_MS = 14000;

export class DefenceSession {
  screen = $state<'choose' | 'play'>('choose');
  /** Шаг мастера; его ставит страница по адресу (`?step=`). */
  step = $state<WizardStep>('mode');
  /** Игрок отказался продолжать открытую партию и начинает новую. */
  freshChosen = $state(false);
  home = $state<DefenceHome | null>(null);
  cards = $state<BattleCard[]>([]);
  frames = $state<BattleFrame[]>([]);
  motions: Motion[] = [];
  figurines = $state<FigurineListItem[]>([]);
  loading = $state(true);
  fault = $state<string | null>(null);
  notice = $state<string | null>(null);
  workId = $state<string | null>(null);
  hard = $state(false);
  /** Управление выстрелом: «Сам» (прицел мышью) или «Автоматически» (ближайший вредитель). Хранится в браузере. */
  shotControl = $state<ShotControl>(loadShotControl());
  setShotControl = (c: ShotControl) => {
    this.shotControl = c;
    saveShotControl(c);
  };
  /** Бесконечные волны и условие партии: выбираются перед началом. */
  endless = $state(false);
  condition = $state<Condition | ''>('');
  picked = $state<string[]>([]);
  /** Сколько карт в отряде, 1–3; запоминается в браузере. */
  squadSize = $state(readSquadSize());
  busy = $state(false);
  rewardPick = $state<number | null>(null);
  /** Между волнами: открыт ли экран подготовки (магазин, дерево, земли) вместо итога волны. */
  prep = $state(false);
  guestToken = $state<string | null>(null);
  runOpen = $state(false);

  engine: Engine | null = null;
  /** Замер кадров волны для протокола боя; пишет поле, читает конец волны. */
  meter = new FrameMeter();
  // Не `state`: так в компоненте называть нельзя (§ 14.1).
  game = $state.raw<DefenceState | null>(null);
  run = $state.raw<DefenceRun | null>(null);
  /** Состояние до последнего шага: поле рисует между ними. */
  prevGame: DefenceState | null = null;
  paused = $state(false);
  /** Окно выбора усиления открыто игроком (клавиша E); пока открыто, время стоит. */
  boostOpen = $state(false);
  /** Галочка в окне: в следующий раз показать полосу снизу без затемнения. */
  boostStrip = $state(readBoostStrip());
  /** Как показано открытое сейчас окно: решается при открытии, галочка меняет только следующее. */
  boostShownAsStrip = $state(false);

  /** Открыть окно усиления; вид берётся из галочки на этот момент. */
  openBoost = () => {
    this.boostShownAsStrip = this.boostStrip;
    this.boostOpen = true;
  };

  setBoostStrip = (on: boolean) => {
    this.boostStrip = on;
    try {
      localStorage.setItem(BOOST_STRIP_KEY, on ? '1' : '0');
    } catch {
      // Хранилище закрыто: выбор действует до перезагрузки страницы.
    }
  };
  coming = $state<Group[]>([]);
  /** Цены и пороги ступеней — из движка, после его загрузки. */
  catalog = $state<Catalog | null>(null);
  tab = $state<PrepTab>('shop');
  upgradeSlot = $state(0);
  placing = $state<LandKind | null>(null);
  hoverCell = $state<{ cx: number; cy: number } | null>(null);
  replacing = $state<number | null>(null);
  saving = $state(false);
  saveFault = $state(false);
  giveUpArmed = $state(false);
  levelNotes = $state<string[]>([]);
  /** Итог последней волны: сколько убито, пыли, урона работе. Только в этой вкладке, после перезагрузки нет. */
  summary = $state<{ killed: number; dust: number; lost: number } | null>(null);
  /** Оценка последней волны: звёзды и какие из трёх условий выполнены. */
  lastRating = $state<{ stars: number; flags: boolean[] } | null>(null);
  waveStart: { hp: number; dust: number } | null = null;
  /** Считает страница по событиям `pestDown`; сессия берёт число в итог волны. */
  waveKilled = 0;
  waveTotal = $state(0);
  unlockedNow = $state<Unlock | null>(null);

  readonly token = $derived(authStore.token ?? this.guestToken);
  readonly guest = $derived(!this.home || this.home.guest);
  readonly works = $derived(
    (this.home?.works ?? [])
      .map((w) => ({ w, item: this.figurines.find((f) => f.id === w.figurineId) ?? null }))
      .filter((x): x is { w: DefenceWork; item: FigurineListItem } => !!x.item),
  );
  readonly chosen = $derived(this.works.find((x) => x.w.figurineId === this.workId) ?? this.works[0] ?? null);
  /** Можно ли взять эту работу при выбранном режиме: хард и бесконечные волны открываются победой на ней. */
  workAllowed = (w: DefenceWork) => (!this.hard || !!this.home?.hardOpen || w.won) && (!this.endless || w.won);
  /** Открыт ли хард вообще: настройкой автора или победой хоть на одной работе. */
  readonly hardAvailable = $derived(!this.guest && (!!this.home?.hardOpen || (this.home?.works ?? []).some((w) => w.won)));
  readonly endlessAvailable = $derived(!this.guest && (this.home?.works ?? []).some((w) => w.won));
  readonly openRun = $derived(this.home?.current?.status === 'active' ? this.home.current : null);
  /** Шаги по порядку: с «resume» впереди, пока есть открытая партия и игрок не выбрал новую. */
  readonly steps = $derived<WizardStep[]>(this.openRun && !this.freshChosen ? ['resume', ...WIZARD_STEPS] : WIZARD_STEPS);
  readonly ownCards = $derived(this.cards.filter((c) => this.home?.ownCards.includes(c.id)));
  readonly guestCards = $derived(
    (this.home?.guestCards ?? [])
      .slice(0, this.squadSize)
      .map((slug) => this.cards.find((c) => c.slug === slug))
      .filter((c): c is BattleCard => !!c),
  );
  readonly squadCards = $derived(
    (this.run?.squadSlugs ?? []).map((slug) => this.cards.find((c) => c.slug === slug)).filter((c): c is BattleCard => !!c),
  );
  readonly fighting = $derived(this.game?.phase === 'fighting');
  readonly pestsLeft = $derived(this.game ? this.game.pests.length + this.game.spawns.length : 0);
  readonly showHints = $derived(!!this.game && this.game.wave < 2);
  /** Подсказка про босса на поле: зеркало, пока игрок не отразил ни одного луча;
   *  тушение, пока он не потушил огонь сам. */
  tip = $state<'mirror' | 'fire' | 'arms' | null>(null);
  private mirrorTipUntil = 0;
  private learned: Learned = { mirror: false, fire: false, arms: false };
  /** Босс этой волны ещё не вышел: в расписании стоит его метка. */
  /** Хард: сколько секунд до конца волны; 0, пока волну держит босс. */
  readonly hardSecondsLeft = $derived.by(() => {
    if (!this.game?.waveEnd) return 0;
    return Math.max(0, Math.ceil((this.game.waveEnd - this.game.tick) / (this.engine?.stepsPerSecond ?? 30)));
  });
  /** Хард: часы волны над полем. Время М:СС; последняя треть волны жёлтая, последние
   *  10 секунд красные; пока волну держит босс, вместо времени слово «Босс». */
  readonly hardClock = $derived.by(() => {
    const g = this.game;
    if (!g?.waveEnd || !this.fighting) return null;
    const sps = this.engine?.stepsPerSecond ?? 30;
    const left = g.waveEnd - g.tick;
    if (left <= 0) return { boss: true, text: '', tone: 'last' as const };
    const sec = Math.ceil(left / sps);
    const text = `${Math.floor(sec / 60)}:${String(sec % 60).padStart(2, '0')}`;
    const tone = sec <= 10 ? ('last' as const) : left * 3 <= g.waveEnd ? ('warn' as const) : ('calm' as const);
    return { boss: false, text, tone };
  });
  /** Хард: сколько секунд до выхода босса. */
  readonly hardBossSeconds = $derived.by(() => {
    if (!this.game?.bossAt) return 0;
    return Math.max(0, Math.ceil((this.game.bossAt - this.game.tick) / (this.engine?.stepsPerSecond ?? 30)));
  });
  readonly bossComing = $derived(!!this.game && this.fighting && !!this.game.bossNext && !this.game.bossCalled);
  /** Расписание волны: кто, откуда и через сколько секунд. Подряд идущие
   *  вредители одного вида с одной стороны (не дольше 2 с) — одна группа. */
  readonly ribbon = $derived.by(() => {
    if (!this.game) return [];
    const sps = this.engine?.stepsPerSecond ?? 30;
    const out: { side: Side; kind: PestKind; n: number; at: number }[] = [];
    for (const s of [...this.game.spawns].sort((a, b) => a.at - b.at)) {
      const last = out.find((g) => g.side === s.side && g.kind === s.kind && s.at - g.at <= RIBBON_GAP_SECONDS * sps);
      if (last) last.n++;
      else out.push({ side: s.side, kind: s.kind, n: 1, at: s.at });
    }
    return out;
  });
  readonly between = $derived(this.game?.phase === 'ready' && !this.saving && !this.saveFault);
  /** Итог или подготовка закрывают игровой экран: под ними нельзя ни нажать, ни дойти табом. */
  readonly covered = $derived(this.between && this.run?.status === 'active' && !this.placing);
  /** Была ли работа защищена до этой партии: тогда хард уже не новость.
   *  `home` читается заново только при возврате к выбору. */
  readonly wonBefore = $derived(!!this.home?.works.find((w) => w.figurineId === this.run?.figurineId)?.won);
  readonly runWork = $derived(this.run ? (this.figurines.find((f) => f.id === this.run!.figurineId) ?? null) : null);

  private hooks: DefenceHooks;
  private seenWave = -1;

  constructor(hooks: DefenceHooks) {
    this.hooks = hooks;
  }

  /** Первый заход: ключ гостя, режимы в полосе, загрузка. */
  init() {
    try {
      this.guestToken = authStore.token ? null : localStorage.getItem(GUEST_KEY);
    } catch {
      this.guestToken = null;
    }
    api.getBattleRoutes().then((r) => (this.runOpen = r.length > 0)).catch(() => {});
    void this.boot();
  }

  /** Работа из ссылки `?work=` (страница работы): номер или слаг. */
  private fromLink(works: DefenceWork[]): string | null {
    if (typeof location === 'undefined') return null;
    const want = new URLSearchParams(location.search).get('work');
    if (!want) return null;
    const hit = works.find((w) => {
      const f = this.figurines.find((x) => x.id === w.figurineId);
      return w.figurineId === want || f?.slug === want;
    });
    return hit?.figurineId ?? null;
  }

  private async boot() {
    try {
      const [deck, dressing, moving, list, h] = await Promise.all([
        api.getBattleCards(),
        api.getBattleFrames(),
        api.getBattleMotions(),
        api.getFigurinesPage().then((r) => r.items),
        api.getDefenceHome(this.token),
      ]);
      this.cards = deck.filter((c) => c.kind === 'unit');
      this.frames = dressing.frames;
      this.motions = moving.motions;
      this.figurines = list;
      this.home = h;
      this.hooks.images(h.images);
      this.workId = this.fromLink(h.works) ?? h.works[0]?.figurineId ?? null;
      this.linked = this.fromLink(h.works) !== null;
      // Свои карты: по умолчанию первые по размеру отряда, чтобы «Начать» работало сразу.
      this.picked = h.ownCards.slice(0, this.squadSize);
      // Прошлый выбор подставляется сам, но не поверх работы из ссылки.
      this.applyLast(!this.linked);
      if (h.current) await this.enter(h.current);
    } catch {
      this.fault = tr('defenceLoadFault');
    }
    this.loading = false;
  }

  /** Выбор награды и подготовка сбрасываются, когда меняется волна. Страница
   *  вызывает это из `$effect`: он срабатывает при каждой новой копии `game`,
   *  поэтому сравнивается номер волны. */
  syncWave() {
    const wave = this.game?.wave ?? -1;
    if (wave === this.seenWave) return;
    this.seenWave = wave;
    this.rewardPick = null;
    this.prep = false;
  }

  /** Ключ входа для партии: свой, иначе гостя (заводится при первой партии). */
  private async tokenForPlay(): Promise<string | null> {
    if (authStore.token) return authStore.token;
    if (this.guestToken) return this.guestToken;
    try {
      const made = await api.startBattleGuest();
      this.guestToken = made;
      try {
        localStorage.setItem(GUEST_KEY, made);
      } catch {
        // Хранилище закрыто — гость живёт до закрытия вкладки.
      }
      interact('defence_guest');
      return made;
    } catch {
      this.fault = tr('battleGuestUnavailable');
      return null;
    }
  }

  private forgetGuest() {
    this.guestToken = null;
    try {
      localStorage.removeItem(GUEST_KEY);
    } catch {
      // Хранилище закрыто — ключ и так живёт только во вкладке.
    }
  }

  /** Отказ сервера словами: код `defence:…` в теле ответа. */
  private faultLine(err: unknown): string {
    const text = err instanceof ApiError ? err.message : '';
    if (text.includes('defence:off')) return tr('defenceFaultOff');
    if (text.includes('defence:noDust')) return tr('defenceNoDust');
    if (text.includes('defence:stale')) return tr('defenceFaultStale');
    return tr('defenceFault');
  }

  levelOf = (cardId: string) => this.home?.levels.find((l) => l.cardId === cardId);

  /** Работа пришла ссылкой `?work=`: шаг «Работа» пропускается. */
  linked = false;

  /** Есть ли что подставить кнопкой «Как в прошлый раз». */
  readonly hasLast = $derived(!!this.home?.lastChoice && !this.guest);

  /** Подставить прошлый выбор. Работа, карта или режим, которых уже нет или которые закрыты, остаются как были. */
  applyLast = (withWork = true) => {
    const last = this.home?.lastChoice;
    const home = this.home;
    if (!last || !home || this.guest) return;
    const work = home.works.find((w) => w.figurineId === last.figurineId);
    this.hard = last.hard && (home.hardOpen || !!work?.won);
    this.endless = last.endless && !!work?.won;
    this.condition = CONDITIONS.find((c) => c === last.condition) ?? '';
    if (withWork && work && this.workAllowed(work)) this.workId = work.figurineId;
    if (Number.isInteger(last.squadSize) && last.squadSize >= 1 && last.squadSize <= SQUAD) this.squadSize = last.squadSize;
    const own = home.ownCards;
    const kept = last.cardIds.filter((id) => own.includes(id)).slice(0, this.squadSize);
    this.picked = [...kept, ...own.filter((id) => !kept.includes(id))].slice(0, this.squadSize);
  };

  /** Выбор режима: работа, которая ему не подходит, заменяется первой подходящей. */
  setMode = (hard: boolean, endless: boolean) => {
    this.hard = hard && this.hardAvailable;
    this.endless = endless && this.endlessAvailable;
    if (this.chosen && !this.workAllowed(this.chosen.w)) {
      this.workId = this.works.find((x) => this.workAllowed(x.w))?.w.figurineId ?? this.workId;
    }
  };

  /** Условие выпало случайно: кнопка в мастере тогда называется «Перебросить». */
  conditionRolled = $state(false);

  /** Случайное условие партии. */
  randomCondition = () => {
    this.condition = CONDITIONS[Math.floor(Math.random() * CONDITIONS.length)];
    this.conditionRolled = true;
  };

  /** Выбор условия руками. */
  pickCondition = (c: Condition | '') => {
    this.condition = c;
    this.conditionRolled = false;
  };

  /** Поставить карту в слот отряда: на занятое место — взамен, карта из другого слота — обмен местами. */
  placeAt = (slot: number, id: string) => {
    const cur = [...this.picked];
    const from = cur.indexOf(id);
    const at = Math.min(Math.max(slot, 0), cur.length);
    if (from >= 0) {
      if (from === at) return;
      if (at >= cur.length) {
        cur.splice(from, 1);
        cur.push(id);
      } else {
        [cur[from], cur[at]] = [cur[at], cur[from]];
      }
    } else if (at < cur.length) {
      cur[at] = id;
    } else {
      cur.push(id);
    }
    this.picked = cur.slice(0, this.squadSize);
  };

  /** Убрать карту из слота. */
  removeAt = (slot: number) => {
    this.picked = this.picked.filter((_, i) => i !== slot);
  };

  /** «Собрать за меня»: карты с самым высоким уровнем обороны. */
  autoSquad = () => {
    const own = [...this.ownCards].sort((a, b) => {
      const x = this.levelOf(a.id);
      const y = this.levelOf(b.id);
      return (y?.level ?? 1) - (x?.level ?? 1) || (y?.xp ?? 0) - (x?.xp ?? 0);
    });
    this.picked = own.slice(0, this.squadSize).map((c) => c.id);
  };

  /** Сделать выбранную карту героем (первое место). */
  makeHero = (id: string) => {
    if (!this.picked.includes(id)) return;
    this.picked = [id, ...this.picked.filter((p) => p !== id)];
  };

  /** Новая партия вместо открытой: шаги идут без «resume». */
  chooseFresh = () => {
    this.freshChosen = true;
  };

  seconds = (ticks: number) => Math.ceil(ticks / (this.engine?.stepsPerSecond ?? 30));

  toggle = (id: string) => {
    if (this.picked.includes(id)) this.picked = this.picked.filter((p) => p !== id);
    else if (this.picked.length < this.squadSize) this.picked = [...this.picked, id];
  };

  /** Размер отряда: лишние выбранные карты снимаются с конца, пустые места
   *  заполняются первыми свободными своими, как при загрузке. */
  setSquadSize = (n: number) => {
    if (!Number.isInteger(n) || n < 1 || n > SQUAD) return;
    this.squadSize = n;
    try {
      localStorage.setItem(SQUAD_KEY, String(n));
    } catch {
      // Хранилище закрыто: размер действует до закрытия вкладки.
    }
    const own = this.home?.ownCards ?? [];
    const kept = this.picked.filter((id) => own.includes(id)).slice(0, n);
    this.picked = [...kept, ...own.filter((id) => !kept.includes(id))].slice(0, n);
  };

  startGame = async () => {
    const chosen = this.chosen;
    if (!chosen || this.busy) return;
    // Сервер возвращает открытую партию вместо новой, поэтому «Начать новую»
    // сначала сдаёт её; продолжить можно отдельной кнопкой (`resume`).
    const open = this.home?.current;
    this.busy = true;
    this.notice = null;
    this.fault = null;
    const key = await this.tokenForPlay();
    if (!key) {
      this.busy = false;
      return;
    }
    if (open && open.status === 'active') {
      try {
        await api.abandonDefenceRun(key, open.id);
        this.home = await api.getDefenceHome(key);
      } catch (err) {
        this.fault = this.faultLine(err);
        this.busy = false;
        return;
      }
    }
    const begin = (k: string) => api.startDefenceRun(k, chosen.w.figurineId, this.guest ? [] : this.picked, this.hard && !this.guest, this.squadSize, this.endless && !this.guest, this.guest || !this.condition ? null : this.condition);
    try {
      let r: DefenceRun;
      try {
        r = await begin(key);
      } catch (err) {
        // Ключ гостя истёк (гостей убирают через несколько дней): новый гость.
        if (!(err instanceof ApiError && err.status === 401) || authStore.token) throw err;
        this.forgetGuest();
        const fresh = await this.tokenForPlay();
        if (!fresh) throw err;
        r = await begin(fresh);
      }
      interact('defence_start', chosen.item.slug ?? chosen.item.id, r.hard ? 1 : 0);
      interact('defence_squad', String(this.squadSize), null, false);
      await this.enter(r);
    } catch (err) {
      this.fault = this.faultLine(err);
    }
    this.busy = false;
  };

  resume = () => {
    const open = this.home?.current;
    if (open && !this.busy) void this.enter(open);
  };

  /** Открыть партию: состояние сервера — в модуль движка. */
  private async enter(r: DefenceRun) {
    try {
      this.engine = await loadEngine();
    } catch {
      this.fault = tr('defenceEngineFault');
      return;
    }
    this.levelNotes = [];
    this.unlockedNow = null;
    this.giveUpArmed = false;
    this.saveFault = false;
    this.apply(r);
    // Каталог — после загрузки партии: числа берутся из её баланса, а не из умолчаний.
    this.catalog = this.engine.catalog();
    this.paused = false;
    this.tab = 'shop';
    this.summary = null;
    this.screen = 'play';
    matchChrome.cover();
    this.hooks.entered(r);
  }

  /** Взять партию от сервера. Карты отряда могли смениться заменой. */
  private apply(r: DefenceRun) {
    const before = this.run?.squadSlugs.join();
    this.run = r;
    if (!this.engine?.load(r.state)) {
      this.fault = tr('defenceEngineFault');
      return;
    }
    this.game = this.engine.state();
    this.prevGame = null;
    this.coming = this.engine.preview(this.game?.wave ?? 0);
    if (before !== undefined && before !== r.squadSlugs.join()) this.hooks.squadChanged();
  }

  send = async (cmd: DefenceCommand | null, replace: { slot: number; cardId: string } | null = null) => {
    if (!this.run || !this.token || this.busy) return false;
    this.busy = true;
    this.notice = null;
    try {
      this.apply(await api.defenceCommand(this.token, this.run.id, cmd, replace));
      this.busy = false;
      return true;
    } catch (err) {
      this.notice = this.faultLine(err);
      this.busy = false;
      return false;
    }
  };

  pickReward = async (i: number) => {
    const reward = this.game?.offer[i];
    if (reward !== undefined && (await this.send({ type: 'reward', index: i }))) {
      if (this.game?.shop.length) this.tab = 'shop';
    }
  };

  buy = async (i: number) => {
    const item = this.game?.shop[i];
    if (item && (await this.send({ type: 'buy', index: i }))) {
      sfx.buy();
      interact('defence_buy', item, null, false);
    }
  };

  moreOptions = async (of: OfferKind) => {
    if (await this.send({ type: 'moreOptions', of })) {
      this.rewardPick = null;
      interact('defence_more', of, null, false);
    }
  };

  removeOption = async (of: OfferKind, index: number) => {
    if (await this.send({ type: 'remove', of, index })) {
      this.rewardPick = null;
      interact('defence_remove', of, null, false);
    }
  };

  sell = async (index: number) => {
    const item = this.game?.bought[index];
    if (item && (await this.send({ type: 'sell', index }))) interact('defence_sell', item, null, false);
  };

  pickUp = async (slot: number, index: number) => {
    const f = this.game?.squad[slot];
    const at = `${slot}:${f?.menu?.[index] ?? ''}:${this.game?.wave ?? 0}:${f?.card.level ?? 1}`;
    if (await this.send({ type: 'pick', slot, index })) interact('defence_pick', at, null, false);
  };

  freeUp = async (slot: number, up: Up) => {
    if (await this.send({ type: 'free', slot, up })) interact('defence_pick', `${slot}:${up}:${this.game?.wave ?? 0}:free`, null, false);
  };

  takeUp = async (slot: number, up: Up) => {
    if (await this.send({ type: 'take', slot, up })) interact('defence_pick', `${slot}:${up}:${this.game?.wave ?? 0}:take`, null, false);
  };

  removeUp = async (slot: number, index: number) => {
    if (await this.send({ type: 'removeUpgrade', slot, index })) interact('defence_remove', 'upgrade', null, false);
  };

  moreUps = async (slot: number) => {
    if (await this.send({ type: 'moreUpgrades', slot })) interact('defence_more', 'upgrades', null, false);
  };

  /** Улучшения, которые карта может взять сейчас, — у движка (свободное очко). */
  upgradesOpen = (slot: number): Up[] => this.engine?.upgradesOpen(slot) ?? [];
  /** Сколько пыли даст продажа оружия (по правилам движка; страница только показывает). */
  weaponValue = (slot: number, index: number): number => this.engine?.weaponValue(slot, index) ?? 0;
  /** Урон оружия для карты (по правилам движка). */
  weaponNumbers = (slot: number): CardWeaponNumbers | null => this.engine?.weaponNumbers(slot) ?? null;

  retake = async (slot: number) => {
    if (await this.send({ type: 'retake', slot })) interact('defence_retake', String(slot), null, false);
  };

  replaceWith = async (cardId: string) => {
    if (this.replacing === null) return;
    const slot = this.replacing;
    if (await this.send(null, { slot, cardId })) {
      this.replacing = null;
      interact('defence_replace', this.cards.find((c) => c.id === cardId)?.slug ?? null, null, false);
    }
  };

  startPlacing = (kind: LandKind) => {
    this.placing = kind;
    this.hoverCell = null;
    this.hooks.focusField();
  };

  place = async (cx: number, cy: number) => {
    const kind = this.placing;
    if (!kind || !this.game || !this.canPlace(cx, cy)) return;
    if (await this.send({ type: 'place', land: kind, cx, cy })) {
      sfx.drop();
      interact('defence_land', kind, null, false);
      if (!this.game?.landPicks) this.placing = null;
    }
  };

  /** Тот же ответ, что даст сервер на «Поставить» (`defence_core::can_place`). */
  canPlace = (cx: number, cy: number) => {
    return !!this.engine && cx >= 0 && cy >= 0 && cx < COLS && cy < ROWS && this.engine.canPlace(cx, cy);
  };

  beginWave = () => {
    if (!this.engine || !this.between || this.game?.offer.length) return;
    this.prep = false;
    this.engine.begin();
    this.meter.reset();
    this.take(performance.now() / 1000);
    this.waveStart = this.game ? { hp: this.game.work.hp, dust: this.game.dust } : null;
    this.waveKilled = 0;
    this.waveTotal = this.game ? this.game.pests.length + this.game.spawns.length : 0;
    this.summary = null;
    this.prevGame = null;
    this.lastRating = null;
    this.paused = false;
    this.placing = null;
    this.replacing = null;
    this.levelNotes = [];
    this.hooks.waveBegun();
    sfx.start();
    this.hooks.focusField();
  };

  /** Взять состояние и события движка после шага. Кончилась волна — запись
   *  нажатий уходит на сервер. */
  take(now: number) {
    if (!this.engine) return;
    const was = this.game?.phase;
    this.prevGame = this.game;
    this.game = this.engine.state();
    for (const e of this.engine.events()) {
      this.hooks.event(e, now);
      this.noteTip(e);
    }
    if (was === 'fighting' && this.game && this.game.phase !== 'fighting') void this.saveWave();
  }

  /** Подсказки про босса показываются в нужный момент и гаснут, когда игрок
   *  сделал то, о чём они говорят. */
  private noteTip(e: DefenceEvent) {
    if (e.type === 'bossAppears') {
      this.learned = readLearned();
      // Подсказка про зеркало висит `MIRROR_TIP_MS`: её не убирает ни первое отражение, ни другая подсказка.
      this.tip = 'mirror';
      this.mirrorTipUntil = Date.now() + MIRROR_TIP_MS;
      setTimeout(() => {
        if (this.tip !== 'mirror') return;
        this.tip = null;
        if (!this.learned.fire && (this.game?.work.fire ?? 0) > 0) this.tip = 'fire';
      }, MIRROR_TIP_MS);
    } else if (e.type === 'reflected') {
      this.learned.mirror = true;
      writeLearned(this.learned);
    } else if (e.type === 'workBurning') {
      const stored = readLearned();
      this.learned = { mirror: this.learned.mirror || stored.mirror, fire: stored.fire, arms: this.learned.arms || stored.arms };
      if (!this.learned.fire && Date.now() >= this.mirrorTipUntil) this.tip = 'fire';
    } else if ((e.type === 'fireLevel' && e.level === 0) || e.type === 'workExtinguished') {
      if (this.tip === 'fire') {
        this.learned.fire = true;
        writeLearned(this.learned);
        this.tip = null;
      }
    } else if (e.type === 'waveRated') {
      this.lastRating = { stars: e.stars, flags: e.flags };
    } else if (e.type === 'weaponTaken') {
      // Первое найденное оружие: подсказка про выброс на `R`, пока волна не кончится.
      if (!this.learned.arms) this.learned = { ...this.learned, arms: readLearned().arms };
      if (!this.learned.arms && !this.tip) this.tip = 'arms';
    } else if (e.type === 'waveCleared' || e.type === 'won' || e.type === 'lost') {
      if (this.tip === 'arms') {
        this.learned.arms = true;
        writeLearned(this.learned);
      }
      this.tip = null;
    }
  }

  /** Конец волны: запись нажатий — серверу. Пока он не ответил, между
   *  волнами ничего нельзя: его состояние ещё прежнее. */
  saveWave = async () => {
    const { engine, run, token, game } = this;
    if (!engine || !run || !token || !game) return;
    this.saving = true;
    this.saveFault = false;
    const log = engine.log();
    const local = game;
    const won = local.phase !== 'lost';
    // Сыгранная волна — та, перед которой стоит партия у сервера.
    const played = run.state.wave;
    try {
      await this.hooks.finale();
      // Протокол боя включён у партии: кадры и отпечатки состояния уходят вместе с записью.
      const page = local.trace
        ? { ...this.meter.summary(), hashes: engine.digests(), wasm: `bytes:${engine.wasmBytes}` }
        : undefined;
      const r = await api.finishDefenceWave(token, run.id, played, log, { workHp: local.work.hp, tick: local.tick, won }, page);
      this.apply(r);
      const start = this.waveStart;
      this.summary = start
        ? { killed: this.waveKilled, dust: r.state.dust - start.dust, lost: Math.max(0, start.hp - r.state.work.hp) }
        : null;
      if (r.mismatch) this.notice = tr('defenceMismatch');
      this.levelNotes = r.levelUps.map(([slot, level]) =>
        tr('defenceLevelUp').replace('{name}', cardTitle(this.squadCards[slot], get(lang))).replace('{n}', String(level)),
      );
      this.unlockedNow = r.unlocked;
      // Опыт карт вырос: дерево показывает его до следующего уровня.
      api.getDefenceHome(token).then((h) => (this.home = h)).catch(() => {});
      interact('defence_wave_finish', String(played), won ? 1 : 0, false);
      if (r.status !== 'active') {
        interact('defence_end', r.status, r.state.wave, false);
        if (r.status === 'won') sfx.cleared();
        else sfx.lost();
      } else {
        sfx.cleared();
        this.tab = 'shop';
      }
    } catch (err) {
      if (err instanceof ApiError && err.status >= 400 && err.status < 500 && this.run) {
        // Сервер запись не принял: повтор её не поможет. Берётся партия, какая
        // она у сервера сейчас (её могла продвинуть другая вкладка); волна
        // начнётся заново с того места.
        const before = this.run;
        let current: DefenceRun | null = null;
        try {
          current = (await api.getDefenceHome(token)).current;
        } catch {
          current = null;
        }
        this.apply(current?.id === before.id ? current : before);
        this.notice = tr('defenceWaveRefused');
        interact('defence_wave_refused', String(played), err.status, false);
      } else {
        this.saveFault = true;
      }
    }
    this.saving = false;
  };

  giveUp = async () => {
    if (!this.run || !this.token) return;
    if (!this.giveUpArmed) {
      this.giveUpArmed = true;
      return;
    }
    this.giveUpArmed = false;
    try {
      const r = await api.abandonDefenceRun(this.token, this.run.id);
      interact('defence_end', 'gaveUp', r.state.wave, false);
      this.apply(r);
    } catch (err) {
      this.notice = this.faultLine(err);
    }
  };

  toChoose = async () => {
    this.hooks.left();
    this.game = null;
    this.run = null;
    this.placing = null;
    this.screen = 'choose';
    this.freshChosen = false;
    // Уровни, открытое и защищённые работы могли смениться.
    try {
      this.home = await api.getDefenceHome(this.token);
    } catch {
      // Останется прежнее.
    }
  };
}
