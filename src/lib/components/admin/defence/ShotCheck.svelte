<script lang="ts">
  // Проверка выстрелов (§ 32): настоящий движок, одна карта и одна мишень на выбранном
  // расстоянии. Картинка рисуется так же, как в игре (между шагами положения сглаживаются),
  // а поверх — то, что считает движок: круг попадания и истинные точки. Журнал показывает
  // для каждого попадания выстрела (не обычного удара карты), на каком расстоянии от мишени
  // выстрел был на последнем кадре перед исчезновением. Правил боя вкладка не меняет и
  // ничего не сохраняет.
  //
  // Две вещи держат проверку честной:
  //  · вторая, «запасная» мишень в углу, не убивается и не двигается: пока она жива, волна
  //    не кончается, и гибель основной мишени не стирает выстрелы в полёте;
  //  · считаются только попадания способности (`ability`): обычный удар карты бьёт на свою
  //    дальность и без выстрела, иначе на малых расстояниях в журнал попадают чужие удары.
  import { onDestroy, onMount, tick } from 'svelte';
  import { lang } from '$lib/i18n';
  import { api, ApiError } from '$lib/api';
  import { PRESS_ACT, ROOM_H, ROOM_W, FIGHTER_RADIUS, CELL, loadEngine, type Engine } from '$lib/defence/engine';
  import type { BalanceView, DefenceEvent, DefenceState, ShotBuildDef } from '$lib/defence/types';
  import type { BattleCard } from '$lib/types/api';
  import { defaultsOf, nest, withDefaults } from './balanceTools';

  let {
    flash,
    builds = [],
    cardShot = {},
    cards = [],
  }: {
    flash: (message: string, ms?: number) => void;
    builds?: ShotBuildDef[];
    cardShot?: Record<string, string>;
    cards?: BattleCard[];
  } = $props();

  const L = $derived(($lang === 'ru' ? 'ru' : 'en') as 'ru' | 'en');
  const TXT = {
    ru: {
      intro: 'Настоящий движок боя: одна карта стреляет по мишени на выбранном расстоянии. Картинка — как в игре, поверх неё — то, что считает движок. Ничего не сохраняется.',
      secTarget: 'Мишень',
      secShot: 'Выстрел',
      secTime: 'Время',
      secView: 'Показ',
      distance: 'Расстояние, клеток',
      mode: 'Движение мишени',
      modes: { stand: 'стоит', toward: 'идёт к карте', away: 'уходит', across: 'идёт поперёк' },
      speed: 'Скорость, за шаг',
      speedOff: 'У этого движения скорость задаёт движок.',
      mortal: 'Мишень гибнет и возвращается',
      mortalHint: 'Выключено — мишень не умирает.',
      build: 'Числа выстрела',
      buildBase: 'общие (из баланса)',
      card: 'Как у карты',
      cardNone: 'не выбрана',
      rate: 'Темп',
      rateEvery: 'каждый шаг',
      rateCooldown: 'по перезарядке',
      lead: 'Целиться с упреждением',
      leadHint: 'Прицел ставится туда, где мишень будет к прилёту выстрела. Выключено — в то место, где она сейчас.',
      auto: 'Стрелять сами',
      fire: 'Выстрел',
      modeAim: 'Обычный',
      modeMove: 'Перетаскивать',
      moveHint: 'Берите мышью карту или мишень и переносите в любую точку.',
      overlay: 'Расчёт движка поверх картинки',
      time: 'Скорость времени',
      pause: 'Пауза',
      resume: 'Идти',
      step: 'Шаг →',
      between: 'Кадр между шагами',
      range: 'Дальность выстрела',
      hitRadius: 'Радиус попадания',
      assistRadius: 'у цели у курсора',
      cells: 'кл.',
      stats: ['Попаданий', 'Недолётов на картинке', 'Выстрелов без попадания', 'Наибольший зазор', 'Мишень убита'],
      log: 'Журнал выстрелов',
      onlyBad: 'Только недолёты и промахи',
      empty: 'Пока ничего не было.',
      emptyBad: 'Недолётов и промахов нет.',
      cols: ['Шаг', 'Событие', 'До карты, кл.', 'Выстрел → центр, кл.', 'Зазор на кадре, кл.', 'Итог'],
      colHints: ['Номер шага движка', 'Что записал движок', 'Расстояние от карты до мишени', 'Насколько выстрел был близок к центру мишени по движку', 'Зазор между краем выстрела и краем мишени на последнем кадре', 'Долетел ли выстрел до мишени на картинке'],
      hit: 'попадание',
      kill: 'мишень убита',
      miss: 'кончился, не попав',
      first: 'в тот же шаг',
      gapBad: 'недолёт',
      gapOk: 'долетел',
      clear: 'Очистить',
      restart: 'Начать заново',
      auto6: 'Прогнать по всем расстояниям',
      autoRunning: 'Считаю…',
      autoTitle: 'Автопроверка',
      autoHead: '3 расстояния × 4 вида движения, 120 шагов на каждое, стреляет каждый шаг, мишень не умирает.',
      autoCols: ['Расстояние, кл.', 'Мишень', 'Попаданий', 'Без попадания', 'Наибольший зазор, кл.', 'Итог'],
      autoSummary: (ok: number, total: number) => `${ok} из ${total} сочетаний долетают до мишени`,
      pass: 'долетает',
      fail: 'недолёт',
      noReach: 'вне дальности',
      legend: [
        ['#2f8cff', 'круг и крестик — радиус и точка попадания по движку; пунктир побольше — радиус у цели у курсора (в полтора раза шире)'],
        ['#c65f3c', 'оранжевая линия — граница дальности выстрела'],
        ['#1f9d55', 'зелёное кольцо — движок записал попадание'],
        ['#b3261e', 'красный крест — выстрел кончился в этом месте'],
        ['#8a6a52', 'серая тень — где мишень была на шаг раньше'],
      ],
      tol: 'Зазор больше 0,25 клетки между краем выстрела и краем мишени считается недолётом на картинке.',
      loading: 'Загружаю движок…',
      failed: 'Не удалось загрузить движок.',
    },
    en: {
      intro: 'The real battle engine: one card shoots a target at the chosen distance. The picture matches the game; on top of it, what the engine computes. Nothing is saved.',
      secTarget: 'Target',
      secShot: 'Shot',
      secTime: 'Time',
      secView: 'View',
      distance: 'Distance, cells',
      mode: 'Target movement',
      modes: { stand: 'stands', toward: 'walks to the card', away: 'walks away', across: 'walks across' },
      speed: 'Speed per step',
      speedOff: 'For this movement the engine sets the speed.',
      mortal: 'Target dies and comes back',
      mortalHint: 'Off — the target never dies.',
      build: 'Shot numbers',
      buildBase: 'common (from balance)',
      card: 'Like a card',
      cardNone: 'none',
      rate: 'Rate',
      rateEvery: 'every step',
      rateCooldown: 'by cooldown',
      lead: 'Aim ahead of the target',
      leadHint: 'The aim goes where the target will be when the shot arrives. Off — where it is now.',
      auto: 'Shoot automatically',
      fire: 'Shoot',
      modeAim: 'Normal',
      modeMove: 'Drag',
      moveHint: 'Grab the card or the target with the mouse and drop it anywhere.',
      overlay: 'Engine numbers over the picture',
      time: 'Time speed',
      pause: 'Pause',
      resume: 'Run',
      step: 'Step →',
      between: 'Frame between steps',
      range: 'Shot range',
      hitRadius: 'Hit radius',
      assistRadius: 'for the target at the cursor',
      cells: 'cells',
      stats: ['Hits', 'Short on screen', 'Shots without a hit', 'Largest gap', 'Target killed'],
      log: 'Shot log',
      onlyBad: 'Only short shots and misses',
      empty: 'Nothing yet.',
      emptyBad: 'No short shots or misses.',
      cols: ['Step', 'Event', 'To card, cells', 'Shot → centre, cells', 'Gap on frame, cells', 'Result'],
      colHints: ['Engine step number', 'What the engine recorded', 'Distance from the card to the target', 'How close the shot was to the target centre by the engine', 'Gap between the shot edge and the target edge on the last frame', 'Whether the shot reached the target on screen'],
      hit: 'hit',
      kill: 'target killed',
      miss: 'ran out without a hit',
      first: 'same step',
      gapBad: 'short',
      gapOk: 'arrived',
      clear: 'Clear',
      restart: 'Start over',
      auto6: 'Run all distances',
      autoRunning: 'Running…',
      autoTitle: 'Auto check',
      autoHead: '3 distances × 4 movements, 120 steps each, shoots every step, the target never dies.',
      autoCols: ['Distance, cells', 'Target', 'Hits', 'Without a hit', 'Largest gap, cells', 'Result'],
      autoSummary: (ok: number, total: number) => `${ok} of ${total} combinations reach the target`,
      pass: 'reaches',
      fail: 'falls short',
      noReach: 'out of range',
      legend: [
        ['#2f8cff', 'circle and cross — hit radius and point by the engine; the larger dashed circle — radius for the target at the cursor (1.5× wider)'],
        ['#c65f3c', 'orange line — shot range limit'],
        ['#1f9d55', 'green ring — the engine recorded a hit'],
        ['#b3261e', 'red cross — the shot ended here'],
        ['#8a6a52', 'grey shadow — where the target was one step earlier'],
      ],
      tol: 'A gap over 0.25 cell between the shot edge and the target edge counts as falling short on screen.',
      loading: 'Loading the engine…',
      failed: 'Could not load the engine.',
    },
  } as const;
  const T = $derived(TXT[L]);

  type Mode = 'stand' | 'toward' | 'away' | 'across';
  const MODES: Mode[] = ['stand', 'toward', 'away', 'across'];
  const HX0 = 2400;
  const HY0 = 5000;
  let HX = HX0;
  let HY = HY0;
  const BODY = 325; // как рисует поле
  const DOT = 110;
  /** Недолёт на картинке: зазор между краями больше четверти клетки. */
  const TOLERANCE = CELL / 4;
  /** Запасная мишень: стоит в углу, не умирает, не даёт волне кончиться. */
  const KEEP_ID = 999;
  const KEEP_X = ROOM_W - 400;
  const KEEP_Y = 300;

  interface Row {
    n: number;
    step: number;
    kind: 'hit' | 'kill' | 'miss';
    cells: number;
    engine: number | null;
    seen: number | null;
    first: boolean;
  }
  interface AutoRow {
    cells: number;
    mode: Mode;
    hits: number;
    misses: number;
    worst: number;
    reach: boolean;
  }

  let view: BalanceView | null = null;
  let flat: Record<string, number> = {};
  let cells = $state(6);
  let mode = $state<Mode>('stand');
  let tspeed = $state(60);
  let mortal = $state(true);
  let auto = $state(true);
  let everyStep = $state(false);
  let lead = $state(true);
  let overlay = $state(true);
  let onlyBad = $state(true);
  let timeScale = $state(1);
  let paused = $state(false);
  let alphaPick = $state(1);
  let buildId = $state('');
  let log = $state<Row[]>([]);
  let autoRows = $state<AutoRow[]>([]);
  let autoBusy = $state(false);
  let ready = $state(false);
  let failed = $state(false);
  let rangeCells = $state(0);
  let radius = $state(0);
  let stat = $state({ hits: 0, short: 0, miss: 0, kills: 0, worst: 0 });

  let canvas: HTMLCanvasElement;
  let box: HTMLDivElement;
  let cssW = 0;
  let cssH = 0;
  let raf = 0;
  let engine: Engine | null = null;
  let balanceNow: unknown = {};
  let cur: DefenceState | null = null;
  let prev: DefenceState | null = null;
  let acc = 0;
  let last = 0;
  let clock = 0;
  let stepNo = 0;
  let rowNo = 0;
  let fireOnce = false;
  let nextId = 1000;
  /** Мишень: где она по нашему счёту, куда идёт, когда вернуть после гибели. */
  let targetId = 0;
  let tx = 0;
  let ty = 0;
  let vy = 0;
  let respawnIn = 0;
  /** Мишень в этом шаге перенесена в начало: прежний кадр для зазора не годится. */
  let jumped = false;
  /** Номер шага, на котором мишень убита в последний раз. */
  let killedAt = -1000;
  /** Куда пользователь перетащил мишень: возвращается она туда же. */
  let home: { x: number; y: number } | null = null;
  let marks: { x: number; y: number; born: number; kind: 'hit' | 'end' }[] = [];

  const build = $derived(builds.find((b) => b.id === buildId) ?? null);
  const cardTitle = (c: BattleCard) => c.titleRu || c.slug;
  const num = (path: string) => {
    const key = path.replace('abilities.', '');
    if (build && path.startsWith('abilities.') && key in build.numbers) return build.numbers[key];
    return flat[path] ?? 0;
  };
  const dist = (ax: number, ay: number, bx: number, by: number) => Math.hypot(ax - bx, ay - by);
  function segDist(px: number, py: number, x0: number, y0: number, x1: number, y1: number) {
    const dx = x1 - x0;
    const dy = y1 - y0;
    const t = Math.max(0, Math.min(1, ((px - x0) * dx + (py - y0) * dy) / (dx * dx + dy * dy || 1)));
    return dist(px, py, x0 + dx * t, y0 + dy * t);
  }
  const fmt = (v: number | null) => (v === null ? '—' : (v / CELL).toFixed(2));

  function recount() {
    flat = { ...(view ? withDefaults(view.fields, view.balance) : defaultsOf([])) };
    balanceNow = nest(flat);
    radius = num('abilities.shotHitRadius');
    rangeCells = (num('abilities.shotSpeed') * num('abilities.shotLife')) / CELL;
  }

  const clampX = (v: number) => Math.min(ROOM_W - 700, Math.max(700, v));

  function placeTarget() {
    tx = home ? home.x : clampX(HX + cells * CELL);
    ty = home ? home.y : HY;
    vy = mode === 'across' ? tspeed : 0;
  }

  function newPest() {
    targetId = nextId++;
    const hp = mortal ? 60 : 9_000_000;
    return { id: targetId, kind: 'mouse', x: tx, y: ty, hp, maxHp: hp, cooldown: 0, target: { kind: 'fighter', id: 0 }, slowLeft: 0, speed: 0 };
  }

  function keeper() {
    return { id: KEEP_ID, kind: 'mouse', x: KEEP_X, y: KEEP_Y, hp: 900_000_000, maxHp: 900_000_000, cooldown: 0, target: { kind: 'fighter', id: 0 }, slowLeft: 0, speed: 0 };
  }

  /** Новая партия: один герой, мишень и запасная мишень. */
  function restart() {
    if (!engine || !view) return;
    recount();
    const setup = {
      seed: '1',
      work: { health: 100, armor: 1, material: 'ceramic' },
      squad: [{ power: 5, health: 9_000_000, armor: 2, ward: 1, reach: 3, step: 1, verbs: [], race: 'mages', level: 4, ...(build ? { shot: build.numbers } : {}) }],
      hard: false,
      balance: balanceNow,
    };
    if (!engine.start(setup)) return;
    placeTarget();
    const s = engine.state() as unknown as Record<string, any>;
    s.phase = 'fighting';
    s.bossCalled = true;
    s.spawns = [];
    s.pests = [newPest(), keeper()];
    s.squad[0].x = HX;
    s.squad[0].y = HY;
    s.balance = balanceNow;
    engine.load(s as unknown as DefenceState);
    cur = engine.state();
    prev = null;
    acc = 0;
    stepNo = 0;
    killedAt = -1000;
    respawnIn = 0;
    marks = [];
  }

  /** Поставить мишень и запасную мишень на наши места (кроме режима «идёт к карте»). */
  function pin(s: Record<string, any>, includeTarget: boolean) {
    for (const p of s.pests as Record<string, number>[]) {
      if (p.id === KEEP_ID) {
        p.x = KEEP_X;
        p.y = KEEP_Y;
      } else if (includeTarget) {
        p.x = tx;
        p.y = ty;
      }
    }
  }

  /** Один шаг движка с разбором: что попало, что убито, что кончилось без попадания. */
  function stepOnce(fire: boolean, sink: (r: Omit<Row, 'n'>) => void) {
    if (!engine || !cur) return;
    const shown = cur; // то, что рисовалось на последнем кадре
    let s = engine.state() as unknown as Record<string, any>;
    s.balance = balanceNow;
    s.phase = 'fighting';
    jumped = false;
    const pest0 = (s.pests as Record<string, number>[]).find((p) => p.id === targetId);
    if (respawnIn > 0) {
      respawnIn--;
      if (respawnIn === 0) {
        placeTarget();
        s.pests = [newPest(), keeper()];
      }
    } else if (pest0) {
      if (mode === 'toward') {
        tx = pest0.x;
        ty = pest0.y;
        if (dist(tx, ty, HX, HY) < 1500) {
          placeTarget();
          s.pests = [newPest(), keeper()];
        }
      } else {
        tx += mode === 'away' ? tspeed : 0;
        ty += vy;
        if (ty < 1000 || ty > 9000) vy = -vy;
        if (tx > ROOM_W - 700) {
          placeTarget();
          jumped = true;
        }
      }
    }
    pin(s, mode !== 'toward' || respawnIn > 0);
    if (fire && s.squad[0]) {
      if (everyStep) {
        s.squad[0].ready = [0, 0, 0];
        s.squad[0].cooldown = 0;
      }
    }
    engine.load(s as unknown as DefenceState);
    const before = engine.state()!;
    const target = before.pests.find((p) => p.id === targetId);
    let aimX = target ? target.x : HX + CELL * 6;
    let aimY = target ? target.y : HY;
    // Упреждение: целимся туда, где мишень будет к прилёту выстрела.
    const old = shown.pests.find((p) => p.id === targetId);
    if (lead && target && old) {
      const speed = Math.max(1, num('abilities.shotSpeed'));
      const steps = dist(target.x, target.y, HX, HY) / speed;
      aimX = Math.round(target.x + (target.x - old.x) * steps);
      aimY = Math.round(target.y + (target.y - old.y) * steps);
    }
    engine.tick(0, fire ? PRESS_ACT[0] : 0, aimX, aimY, false);
    const events = engine.events();
    s = engine.state() as unknown as Record<string, any>;
    pin(s, mode !== 'toward');
    s.phase = 'fighting';
    s.balance = balanceNow;
    engine.load(s as unknown as DefenceState);
    prev = shown;
    cur = engine.state();
    stepNo++;
    analyse(shown, before, cur!, events, sink);
  }

  function analyse(shown: DefenceState, before: DefenceState, after: DefenceState, events: DefenceEvent[], sink: (r: Omit<Row, 'n'>) => void) {
    const used = new Set<number>();
    const killed = new Set<number>();
    for (const e of events) if (e.type === 'pestDown') killed.add(e.id);
    for (const e of events) {
      // Только попадания способности, и только в основную мишень.
      if (e.type !== 'hit' || !e.ability || e.to.kind !== 'pest' || e.to.id !== targetId) continue;
      // Какой выстрел попал: тот, чей отрезок за шаг прошёл ближе всего к мишени.
      let best: (typeof before.shots)[number] | null = null;
      let bestD = Infinity;
      for (const sh of shown.shots) {
        const d = segDist(e.x, e.y, sh.x, sh.y, sh.x + sh.vx, sh.y + sh.vy);
        if (d < bestD) {
          bestD = d;
          best = sh;
        }
      }
      // Выстрел, рождённый в этом же шаге, на прошлом кадре не рисовался: самый близкий из
      // прежних тогда другой выстрел, и его зазор ничего не значит.
      if (best && bestD > radius + 2 * BODY) best = null;
      const seenPest = shown.pests.find((p) => p.id === targetId);
      const first = !best || !seenPest || jumped;
      if (best) used.add(best.id);
      // Последний кадр: выстрел дорисовывается до конца шага, мишень — на месте после шага.
      const endPest = after.pests.find((p) => p.id === targetId) ?? seenPest!;
      const seen = first ? null : Math.max(0, dist(best!.x + best!.vx, best!.y + best!.vy, endPest.x, endPest.y) - BODY - DOT);
      sink({ step: stepNo, kind: 'hit', cells: (e.x - HX) / CELL, engine: first ? null : bestD, seen, first });
      marks.push({ x: e.x, y: e.y, born: clock, kind: 'hit' });
    }
    if (killed.has(targetId)) {
      const p = before.pests.find((x) => x.id === targetId);
      sink({ step: stepNo, kind: 'kill', cells: p ? (p.x - HX) / CELL : 0, engine: null, seen: null, first: false });
      killedAt = stepNo;
      if (respawnIn === 0) respawnIn = 14;
    }
    // Выстрел был и пропал без попадания: кончился срок или вышел за комнату.
    // После гибели мишени выстрелы, уже летевшие за ней или выпущенные, пока она
    // возвращается, кончаются в пустоте: это не промах, и в счёт они не идут.
    const life = Math.max(1, num('abilities.shotLife'));
    const emptied = stepNo - killedAt <= life + 1 || respawnIn > 0 || !before.pests.some((p) => p.id === targetId);
    const alive = new Set(after.shots.map((x) => x.id));
    for (const sh of shown.shots) {
      if (alive.has(sh.id) || used.has(sh.id)) continue;
      if (emptied) continue;
      const p = before.pests.find((x) => x.id === targetId);
      sink({ step: stepNo, kind: 'miss', cells: p ? (p.x - HX) / CELL : 0, engine: p ? dist(sh.x, sh.y, p.x, p.y) : null, seen: null, first: false });
      marks.push({ x: sh.x + sh.vx, y: sh.y + sh.vy, born: clock, kind: 'end' });
    }
  }

  function addRow(r: Omit<Row, 'n'>) {
    if (r.kind === 'hit') {
      stat.hits++;
      if (r.seen !== null) stat.worst = Math.max(stat.worst, r.seen);
      if ((r.seen ?? 0) > TOLERANCE) stat.short++;
    } else if (r.kind === 'miss') stat.miss++;
    else stat.kills++;
    log = [{ ...r, n: ++rowNo }, ...log].slice(0, 400);
  }

  function frame(t: number) {
    raf = requestAnimationFrame(frame);
    const dt = Math.min(0.05, (t - last) / 1000);
    last = t;
    if (!engine || !cur) return;
    clock += dt;
    if (!paused && !autoBusy) {
      acc += dt * timeScale;
      const stepDur = 1 / engine.stepsPerSecond;
      let n = 0;
      while (acc >= stepDur && n++ < 6) {
        acc -= stepDur;
        stepOnce(auto || fireOnce, addRow);
        fireOnce = false;
      }
    }
    paint();
  }

  const lerp = (a: number, b: number, k: number) => a + (b - a) * k;

  function paint() {
    const ctx = canvas?.getContext('2d');
    if (!ctx || !cssW || !cur || !engine) return;
    const alpha = paused ? alphaPick : Math.min(1, acc * engine.stepsPerSecond);
    const dpr = window.devicePixelRatio || 1;
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.clearRect(0, 0, cssW, cssH);
    const k = cssW / ROOM_W;
    ctx.save();
    ctx.scale(k, k);
    ctx.fillStyle = '#efe3cc';
    ctx.fillRect(0, 0, ROOM_W, ROOM_H);
    ctx.strokeStyle = '#6f3b24';
    ctx.lineWidth = 60;
    ctx.strokeRect(0, 0, ROOM_W, ROOM_H);
    // Линейка по клеткам от карты и граница дальности.
    ctx.font = '280px Inter, sans-serif';
    ctx.textAlign = 'center';
    for (let i = 1; i * CELL + HX < ROOM_W; i++) {
      const x = HX + i * CELL;
      ctx.strokeStyle = 'rgba(111,59,36,0.18)';
      ctx.lineWidth = 20;
      ctx.beginPath();
      ctx.moveTo(x, 600);
      ctx.lineTo(x, ROOM_H - 600);
      ctx.stroke();
      ctx.fillStyle = 'rgba(111,59,36,0.7)';
      ctx.fillText(String(i), x, 480);
    }
    const reachX = HX + rangeCells * CELL;
    ctx.strokeStyle = '#c65f3c';
    ctx.setLineDash([140, 120]);
    ctx.lineWidth = 36;
    ctx.beginPath();
    ctx.moveTo(reachX, 600);
    ctx.lineTo(reachX, ROOM_H - 600);
    ctx.stroke();
    ctx.setLineDash([]);

    const before = new Map(prev?.pests.map((p) => [p.id, p]) ?? []);
    for (const p of cur.pests) {
      if (p.id === KEEP_ID) continue; // запасную мишень не рисуем
      const o = before.get(p.id);
      const x = o ? lerp(o.x, p.x, alpha) : p.x;
      const y = o ? lerp(o.y, p.y, alpha) : p.y;
      if (overlay && o) {
        ctx.fillStyle = 'rgba(52,37,28,0.12)';
        ctx.beginPath();
        ctx.arc(o.x, o.y, BODY, 0, Math.PI * 2);
        ctx.fill();
      }
      ctx.fillStyle = '#8a6a52';
      ctx.beginPath();
      ctx.arc(x, y, BODY, 0, Math.PI * 2);
      ctx.fill();
      ctx.fillStyle = '#34251c';
      for (const sx of [-1, 1]) {
        ctx.beginPath();
        ctx.arc(x + sx * 115, y - 50, 40, 0, Math.PI * 2);
        ctx.fill();
      }
      if (overlay) {
        ctx.strokeStyle = '#2f8cff';
        ctx.lineWidth = 28;
        ctx.setLineDash([90, 70]);
        ctx.beginPath();
        ctx.arc(p.x, p.y, radius, 0, Math.PI * 2);
        ctx.stroke();
        ctx.setLineDash([]);
        // Помощь прицела: у цели у курсора попадание в полтора раза шире.
        ctx.strokeStyle = 'rgba(47,140,255,0.45)';
        ctx.lineWidth = 20;
        ctx.setLineDash([40, 90]);
        ctx.beginPath();
        ctx.arc(p.x, p.y, (radius * 3) / 2, 0, Math.PI * 2);
        ctx.stroke();
        ctx.setLineDash([]);
        cross(ctx, p.x, p.y, '#2f8cff');
      }
    }
    const hero = cur.squad[0];
    if (hero) {
      const r = FIGHTER_RADIUS * 1.15;
      ctx.fillStyle = '#fff6e8';
      ctx.strokeStyle = '#6f3b24';
      ctx.lineWidth = 50;
      ctx.beginPath();
      ctx.roundRect(hero.x - r, hero.y - r, r * 2, r * 2, 160);
      ctx.fill();
      ctx.stroke();
    }
    // Выстрелы: положение между шагами — как в игре, шаг назад на недопройденную долю.
    const back = 1 - Math.min(1, Math.max(0, alpha));
    // Выстрел, который движок убрал на этом шаге, долетает до конца шага, как в игре.
    const aliveIds = new Set(cur.shots.map((x) => x.id));
    const ended = (prev?.shots ?? []).filter((x) => !aliveIds.has(x.id));
    const drawn = [
      ...cur.shots.map((sh) => ({ sh, x: sh.x - sh.vx * back, y: sh.y - sh.vy * back })),
      ...ended.map((sh) => ({ sh, x: sh.x + sh.vx * (1 - back), y: sh.y + sh.vy * (1 - back) })),
    ];
    for (const { sh, x, y } of drawn) {
      if (hero && dist(x, y, hero.x, hero.y) < FIGHTER_RADIUS * 0.9) continue;
      ctx.fillStyle = '#c65f3c';
      ctx.beginPath();
      ctx.arc(x, y, DOT, 0, Math.PI * 2);
      ctx.fill();
      if (overlay) {
        ctx.strokeStyle = 'rgba(198,95,60,0.45)';
        ctx.lineWidth = 24;
        ctx.beginPath();
        ctx.moveTo(sh.x - sh.vx, sh.y - sh.vy);
        ctx.lineTo(sh.x, sh.y);
        ctx.stroke();
        cross(ctx, sh.x, sh.y, '#c65f3c');
      }
    }
    // Отметки: где движок записал попадание (кольцо) и где выстрел кончился (крест).
    marks = marks.filter((m) => clock - m.born < 1.2);
    for (const m of marks) {
      const a = 1 - (clock - m.born) / 1.2;
      ctx.globalAlpha = a;
      if (m.kind === 'hit') {
        ctx.strokeStyle = '#1f9d55';
        ctx.lineWidth = 40;
        ctx.beginPath();
        ctx.arc(m.x, m.y, 420 + (1 - a) * 260, 0, Math.PI * 2);
        ctx.stroke();
      } else cross(ctx, m.x, m.y, '#b3261e', 260);
      ctx.globalAlpha = 1;
    }
    ctx.restore();
  }

  function cross(ctx: CanvasRenderingContext2D, x: number, y: number, color: string, size = 150) {
    ctx.strokeStyle = color;
    ctx.lineWidth = 30;
    ctx.beginPath();
    ctx.moveTo(x - size, y);
    ctx.lineTo(x + size, y);
    ctx.moveTo(x, y - size);
    ctx.lineTo(x, y + size);
    ctx.stroke();
  }

  /** Прогон без экрана: те же шаги, мишень не умирает; потом всё возвращается. */
  async function runAuto() {
    if (!engine || autoBusy) return;
    autoBusy = true;
    const keep = { cells, mode, mortal, paused, auto, everyStep };
    mortal = false;
    everyStep = true;
    const out: AutoRow[] = [];
    await new Promise((r) => setTimeout(r, 30));
    for (const d of [3, 6, 9]) {
      for (const m of MODES) {
        cells = d;
        mode = m;
        restart();
        const rows: Omit<Row, 'n'>[] = [];
        for (let i = 0; i < 120; i++) stepOnce(true, (r) => rows.push(r));
        const hits = rows.filter((r) => r.kind === 'hit');
        out.push({
          cells: d,
          mode: m,
          hits: hits.length,
          misses: rows.filter((r) => r.kind === 'miss').length,
          worst: Math.max(0, ...hits.map((r) => r.seen ?? 0)),
          reach: d <= rangeCells + radius / CELL,
        });
      }
    }
    autoRows = out;
    ({ cells, mode, mortal, paused, auto, everyStep } = keep);
    change();
    autoBusy = false;
  }

  function resultOf(r: AutoRow): 'pass' | 'fail' | 'noReach' {
    if (!r.hits && !r.reach) return 'noReach';
    return r.hits && r.worst <= TOLERANCE ? 'pass' : 'fail';
  }
  const autoOk = $derived(autoRows.filter((r) => resultOf(r) === 'pass').length);

  onMount(() => {
    let observer: ResizeObserver | null = null;
    (async () => {
      try {
        view = await api.adminGetDefenceBalance();
      } catch (err) {
        failed = true;
        flash(err instanceof ApiError ? err.message : String(err));
        return;
      }
      try {
        engine = await loadEngine();
      } catch {
        failed = true;
        return;
      }
      await tick();
      if (!box || !canvas) return;
      observer = new ResizeObserver(([entry]) => {
        cssW = entry.contentRect.width;
        cssH = (cssW * ROOM_H) / ROOM_W;
        const dpr = window.devicePixelRatio || 1;
        canvas.width = Math.round(cssW * dpr);
        canvas.height = Math.round(cssH * dpr);
        canvas.style.height = `${cssH}px`;
      });
      observer.observe(box);
      ready = true;
      restart();
      last = performance.now();
      raf = requestAnimationFrame(frame);
    })();
    return () => observer?.disconnect();
  });
  onDestroy(() => cancelAnimationFrame(raf));

  /** «Выстрел»: на паузе — один шаг сразу, иначе — на ближайшем шаге. */
  function fireNow() {
    if (paused) stepOnce(true, addRow);
    else fireOnce = true;
  }

  let drag = $state(false);
  let grab: 'hero' | 'pest' | null = null;
  let grabbing = $state(false);
  let over = $state<'hero' | 'pest' | null>(null);
  function roomPoint(e: PointerEvent) {
    const r = canvas.getBoundingClientRect();
    return { x: ((e.clientX - r.left) / r.width) * ROOM_W, y: ((e.clientY - r.top) / r.height) * ROOM_H };
  }
  function thingAt(x: number, y: number): 'hero' | 'pest' | null {
    const p = cur?.pests.find((q) => q.id === targetId);
    if (p && dist(x, y, p.x, p.y) < 700) return 'pest';
    if (dist(x, y, HX, HY) < 700) return 'hero';
    return null;
  }
  function onDown(e: PointerEvent) {
    if (!drag || !cur) return;
    const q = roomPoint(e);
    grab = thingAt(q.x, q.y);
    grabbing = grab !== null;
    if (grab) canvas.setPointerCapture(e.pointerId);
  }
  function onMove(e: PointerEvent) {
    if (!drag || !engine) return;
    const q = roomPoint(e);
    if (!grab) {
      over = thingAt(q.x, q.y);
      return;
    }
    // Движок принимает только целые координаты: с дробными `load` отказывает молча.
    const x = Math.round(Math.min(ROOM_W - 400, Math.max(400, q.x)));
    const y = Math.round(Math.min(ROOM_H - 400, Math.max(400, q.y)));
    const s = engine.state() as unknown as Record<string, any>;
    s.balance = balanceNow;
    if (grab === 'hero') {
      HX = x;
      HY = y;
      s.squad[0].x = x;
      s.squad[0].y = y;
    } else {
      tx = x;
      ty = y;
      home = { x, y };
      for (const p of s.pests as Record<string, number>[]) {
        if (p.id === targetId) {
          p.x = x;
          p.y = y;
        }
      }
    }
    if (!engine.load(s as unknown as DefenceState)) return;
    cur = engine.state();
    prev = null;
  }
  function onUp() {
    grab = null;
    grabbing = false;
  }

  /** Любое изменение условий: счётчики и журнал с нуля, партия заново. */
  function change() {
    home = null;
    log = [];
    stat = { hits: 0, short: 0, miss: 0, kills: 0, worst: 0 };
    restart();
  }
  function pickCard(slug: string) {
    buildId = slug ? (cardShot[slug] ?? '') : '';
    change();
  }
  let cardPicked = $state('');

  const shownLog = $derived(onlyBad ? log.filter((r) => r.kind === 'miss' || (r.kind === 'hit' && (r.seen ?? 0) > TOLERANCE)) : log);

  const btn = 'px-3 py-1 border border-[#d8c6b1] text-[11px] uppercase tracking-widest disabled:opacity-40';
  const on = 'bg-[#34251c] text-[#f8f1e7] border-[#34251c]';
  const field = 'border border-[#d8c6b1] bg-transparent px-2 py-1 text-sm';
  const card = 'border border-[#d8c6b1] p-3 space-y-3';
  const cap = 'text-[11px] uppercase tracking-widest text-[#6f3b24]';
  const row = 'flex flex-wrap items-center gap-2';
</script>

<div class="space-y-5 text-sm">
  <p class="text-[#6f3b24] max-w-3xl">{T.intro}</p>

  <div class="grid gap-3 md:grid-cols-2 xl:grid-cols-4">
    <section class={card}>
      <h3 class={cap}>{T.secTarget}</h3>
      <div class="space-y-1">
        <div class="flex items-center justify-between"><span>{T.distance}</span><span class="tabular-nums">{cells}</span></div>
        <div class={row}>
          {#each [3, 6, 9, 12] as d (d)}
            <button type="button" class="{btn} {cells === d ? on : ''}" onclick={() => { cells = d; change(); }}>{d}</button>
          {/each}
        </div>
        <input type="range" min="2" max="12.5" step="0.5" bind:value={cells} oninput={change} class="w-full accent-[#c65f3c]" aria-label={T.distance} />
      </div>
      <div class="space-y-1">
        <span>{T.mode}</span>
        <div class={row}>
          {#each MODES as m (m)}
            <button type="button" class="{btn} {mode === m ? on : ''}" onclick={() => { mode = m; change(); }}>{T.modes[m]}</button>
          {/each}
        </div>
      </div>
      <label class="flex items-center justify-between gap-2" title={mode === 'toward' ? T.speedOff : ''}>
        <span class={mode === 'toward' ? 'opacity-40' : ''}>{T.speed}</span>
        <input type="number" min="0" max="300" step="10" bind:value={tspeed} onchange={change} disabled={mode === 'toward' || mode === 'stand'} class="{field} w-20 disabled:opacity-40" />
      </label>
      <label class="flex items-center gap-2" title={T.mortalHint}><input type="checkbox" bind:checked={mortal} onchange={change} class="accent-[#c65f3c]" /> {T.mortal}</label>
    </section>

    <section class={card}>
      <h3 class={cap}>{T.secShot}</h3>
      <label class="block space-y-1">
        <span>{T.build}</span>
        <select value={buildId} onchange={(e) => { buildId = e.currentTarget.value; cardPicked = ''; change(); }} class="{field} w-full">
          <option value="">{T.buildBase}</option>
          {#each builds as b (b.id)}<option value={b.id}>{b.name}</option>{/each}
        </select>
      </label>
      {#if cards.length}
        <label class="block space-y-1">
          <span>{T.card}</span>
          <select value={cardPicked} onchange={(e) => { cardPicked = e.currentTarget.value; pickCard(cardPicked); }} class="{field} w-full">
            <option value="">{T.cardNone}</option>
            {#each cards.filter((c) => cardShot[c.slug]) as c (c.id)}<option value={c.slug}>{cardTitle(c)}</option>{/each}
          </select>
        </label>
      {/if}
      <div class="space-y-1">
        <span>{T.rate}</span>
        <div class={row}>
          <button type="button" class="{btn} {!everyStep ? on : ''}" onclick={() => { everyStep = false; change(); }}>{T.rateCooldown}</button>
          <button type="button" class="{btn} {everyStep ? on : ''}" onclick={() => { everyStep = true; change(); }}>{T.rateEvery}</button>
        </div>
      </div>
      <label class="flex items-center gap-2" title={T.leadHint}><input type="checkbox" bind:checked={lead} class="accent-[#c65f3c]" /> {T.lead}</label>
      <div class={row}>
        <label class="flex items-center gap-2"><input type="checkbox" bind:checked={auto} class="accent-[#c65f3c]" /> {T.auto}</label>
        <button type="button" class="{btn} {on}" onclick={fireNow}>{T.fire}</button>
      </div>
    </section>

    <section class={card}>
      <h3 class={cap}>{T.secTime}</h3>
      <div class="space-y-1">
        <span>{T.time}</span>
        <div class={row}>
          {#each [1, 0.25, 0.05] as v (v)}
            <button type="button" class="{btn} {timeScale === v ? on : ''}" onclick={() => (timeScale = v)}>{v}×</button>
          {/each}
        </div>
      </div>
      <div class={row}>
        <button type="button" class="{btn} {paused ? on : ''}" onclick={() => (paused = !paused)}>{paused ? T.resume : T.pause}</button>
        <button type="button" class={btn} disabled={!paused} onclick={() => stepOnce(auto || fireOnce, addRow)}>{T.step}</button>
      </div>
      <label class="block space-y-1" class:opacity-40={!paused}>
        <span class="flex items-center justify-between">{T.between}<span class="tabular-nums">{alphaPick.toFixed(2)}</span></span>
        <input type="range" min="0" max="1" step="0.05" bind:value={alphaPick} disabled={!paused} class="w-full accent-[#c65f3c]" />
      </label>
    </section>

    <section class={card}>
      <h3 class={cap}>{T.secView}</h3>
      <div class={row}>
        <button type="button" class="{btn} {!drag ? on : ''}" onclick={() => (drag = false)}>{T.modeAim}</button>
        <button type="button" class="{btn} {drag ? on : ''}" title={T.moveHint} onclick={() => (drag = true)}>{T.modeMove}</button>
      </div>
      {#if drag}<p class="text-[12px] text-[#6f3b24]">{T.moveHint}</p>{/if}
      <label class="flex items-center gap-2"><input type="checkbox" bind:checked={overlay} class="accent-[#c65f3c]" /> {T.overlay}</label>
      <p class="text-[12px] text-[#6f3b24]">
        {T.range}: <b class="tabular-nums">{rangeCells.toFixed(1)}</b> {T.cells}<br />
        {T.hitRadius}: <b class="tabular-nums">{(radius / CELL).toFixed(2)}</b> {T.cells}, {T.assistRadius}: <b class="tabular-nums">{((radius * 1.5) / CELL).toFixed(2)}</b> {T.cells}
      </p>
    </section>
  </div>

  <div class="grid grid-cols-2 gap-2 sm:grid-cols-5" aria-live="off">
    {#each [stat.hits, stat.short, stat.miss, (stat.worst / CELL).toFixed(2), stat.kills] as v, i (i)}
      <div class="border border-[#d8c6b1] px-3 py-2 {i === 1 && stat.short ? 'border-[#b3261e] text-[#b3261e]' : ''} {i === 2 && stat.miss ? 'text-[#b3261e]' : ''}">
        <div class="text-xl tabular-nums">{v}</div>
        <div class="text-[11px] uppercase tracking-widest text-[#6f3b24]">{T.stats[i]}</div>
      </div>
    {/each}
  </div>

  <div class="space-y-2">
    <div bind:this={box} class="border border-[#d8c6b1] bg-[#efe3cc]">
      <canvas
        bind:this={canvas}
        class="block w-full"
        style:cursor={drag ? (grabbing ? 'grabbing' : over ? 'grab' : 'default') : 'default'}
        style:touch-action={drag ? 'none' : 'auto'}
        onpointerdown={onDown}
        onpointermove={onMove}
        onpointerup={onUp}
        onpointercancel={onUp}
      ></canvas>
    </div>
    {#if failed}<p class="text-[#b3261e]">{T.failed}</p>{:else if !ready}<p class="text-[#6f3b24]">{T.loading}</p>{/if}
    <ul class="flex flex-wrap gap-x-5 gap-y-1 text-[12px] text-[#6f3b24]">
      {#each T.legend as [color, text] (text)}
        <li class="flex items-center gap-2"><span class="inline-block h-2.5 w-2.5 rounded-full" style:background={color}></span>{text}</li>
      {/each}
    </ul>
  </div>

  <section class="space-y-2">
    <div class="flex flex-wrap items-center gap-3">
      <h3 class={cap}>{T.log}</h3>
      <label class="flex items-center gap-2 text-[12px]"><input type="checkbox" bind:checked={onlyBad} class="accent-[#c65f3c]" /> {T.onlyBad}</label>
      <button type="button" class={btn} onclick={change}>{T.restart}</button>
      <button type="button" class={btn} onclick={() => (log = [])}>{T.clear}</button>
    </div>
    <p class="text-[12px] text-[#6f3b24]">{T.tol}</p>
    {#if !shownLog.length}
      <p class="text-[#6f3b24]">{log.length ? T.emptyBad : T.empty}</p>
    {:else}
      <div class="max-h-80 overflow-auto border border-[#d8c6b1]">
        <table class="w-full text-left text-[12px]">
          <thead class="sticky top-0 bg-[#f8f1e7]">
            <tr class="text-[#6f3b24]">{#each T.cols as c, i (i)}<th class="px-3 py-1 font-normal whitespace-nowrap" title={T.colHints[i]}>{c}</th>{/each}</tr>
          </thead>
          <tbody>
            {#each shownLog as r (r.n)}
              {@const bad = r.kind === 'miss' || (r.kind === 'hit' && (r.seen ?? 0) > TOLERANCE)}
              <tr class="border-t border-[#d8c6b1] {bad ? 'text-[#b3261e]' : ''}">
                <td class="px-3 py-1 tabular-nums">{r.step}</td>
                <td class="px-3">{r.kind === 'hit' ? T.hit : r.kind === 'kill' ? T.kill : T.miss}</td>
                <td class="px-3 tabular-nums">{r.cells.toFixed(1)}</td>
                <td class="px-3 tabular-nums">{fmt(r.engine)}</td>
                <td class="px-3 tabular-nums">{r.first ? T.first : fmt(r.seen)}</td>
                <td class="px-3">{#if r.kind === 'hit' && !r.first}{(r.seen ?? 0) > TOLERANCE ? T.gapBad : T.gapOk}{/if}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {/if}
  </section>

  <section class="space-y-2">
    <div class="flex flex-wrap items-center gap-3">
      <h3 class={cap}>{T.autoTitle}</h3>
      <button type="button" class="{btn} {on}" disabled={autoBusy || !ready} onclick={runAuto}>{autoBusy ? T.autoRunning : T.auto6}</button>
      {#if autoRows.length}<b class={autoOk === autoRows.length ? 'text-[#1f7a46]' : 'text-[#b3261e]'}>{T.autoSummary(autoOk, autoRows.length)}</b>{/if}
    </div>
    <p class="text-[12px] text-[#6f3b24]">{T.autoHead}</p>
    {#if autoRows.length}
      <div class="overflow-x-auto border border-[#d8c6b1]">
        <table class="w-full text-left text-[12px]">
          <thead>
            <tr class="text-[#6f3b24]">{#each T.autoCols as c, i (i)}<th class="px-3 py-1 font-normal whitespace-nowrap">{c}</th>{/each}</tr>
          </thead>
          <tbody>
            {#each autoRows as r, i (i)}
              {@const res = resultOf(r)}
              <tr class="border-t border-[#d8c6b1] {res === 'fail' ? 'text-[#b3261e]' : res === 'noReach' ? 'text-[#6f3b24]' : ''}">
                <td class="px-3 py-1 tabular-nums">{r.cells}</td>
                <td class="px-3">{T.modes[r.mode]}</td>
                <td class="px-3 tabular-nums">{r.hits}</td>
                <td class="px-3 tabular-nums">{r.misses}</td>
                <td class="px-3 tabular-nums">{fmt(r.worst)}</td>
                <td class="px-3">{T[res]}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {/if}
  </section>
</div>
