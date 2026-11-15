<script lang="ts">
  // Лаборатория выстрела (§ 32): настоящий движок боя в маленькой комнате с мишенями.
  // Числа выстрела (скорость, рикошет, цепь, осколки, бумеранг, взрыв, разгон, толчок)
  // меняются ползунками и сразу видны. Сборка выстрела сохраняется на сервере и назначается
  // картам (`Member::shot`, § 32); «Сделать числами для всех карт» пишет общий баланс,
  // а вид и динамику для карт без сборки — в браузере. Правила считает движок, как в игре.
  import { onDestroy, onMount } from 'svelte';
  import { lang } from '$lib/i18n';
  import { api, ApiError, webPublicUrl } from '$lib/api';
  import { PRESS_ACT, ROOM_H, ROOM_W, FIGHTER_RADIUS, loadEngine, type Engine } from '$lib/defence/engine';
  import { Fx } from '$lib/defence/fx';
  import { drawBolt } from '$lib/defence/bolt';
  import { DYN_NOW, onHit, onShot, drawShot, saveCustomDyn, type Dyn } from '$lib/defence/dynamics';
  import { IMPACT_SECONDS, MUZZLE_SECONDS, PROJECTILE_KINDS, drawImpact, drawMuzzle, impactFor, newPreset } from '$lib/defence/attackfx';
  import type { BalanceField, BalanceView, DefenceEvent, DefenceState, FxProjectileKind, ShotBuildDef } from '$lib/defence/types';
  import type { BattleCard } from '$lib/types/api';
  import { BALANCE_LABELS } from './balanceLabels';
  import { defaultsOf, nest, toShown, withDefaults } from './balanceTools';
  import { BUILDS, DYN_SLIDERS, KIND_NAMES, NEEDS, TABS, TXT, type Build } from './labText';

  let {
    images = {},
    flash,
    builds = [],
    cardShot = {},
    cards = [],
    onsave,
  }: {
    images?: Record<string, string>;
    flash: (message: string, ms?: number) => void;
    /** Сборки выстрела на сервере и кому какая назначена (слаг карты → id сборки). */
    builds?: ShotBuildDef[];
    cardShot?: Record<string, string>;
    cards?: BattleCard[];
    onsave: (builds: ShotBuildDef[], cardShot: Record<string, string>) => Promise<boolean>;
  } = $props();

  const L = $derived(($lang === 'ru' ? 'ru' : 'en') as 'ru' | 'en');
  const T = $derived(TXT[L]);

  const KEYS = [
    'abilities.shotSpeed', 'abilities.shotLife', 'abilities.shotHitRadius', 'abilities.shotDamage', 'abilities.cooldownShot',
    'abilities.shotVolley', 'abilities.shotPierce', 'abilities.shotSlowSteps', 'abilities.shotBounces', 'abilities.shotChainJumps', 'abilities.shotChainRadius', 'abilities.shotChainPercent',
    'abilities.shotSplit', 'abilities.shotSplitPercent', 'abilities.shotBoomerang',
    'abilities.shotBlastRadius', 'abilities.shotBlastPercent', 'abilities.shotAccel', 'abilities.shotKnock',
  ];

  let view = $state<BalanceView | null>(null);
  let fields = $state<BalanceField[]>([]);
  let values = $state<Record<string, number>>({});
  let dyn = $state<Dyn>({ ...DYN_NOW, id: 'custom' });
  let kind = $state<FxProjectileKind>('orb');
  /** Свои цвета сборки; пусто — цвета вида по умолчанию. */
  let tint = $state<[string, string] | null>(null);
  let scene = $state<'row' | 'cluster' | 'ring' | 'free'>('row');
  /** Мышь на сцене: целиться и стрелять или перетаскивать карту и противников. */
  let mode = $state<'aim' | 'move'>('aim');
  let hovered = $state<string>('');
  let heroAt = { x: 2400, y: 5000 };
  let drag = $state<{ kind: 'hero' } | { kind: 'pest'; id: number } | null>(null);
  let auto = $state(true);
  let slow = $state(false);
  let busy = $state(false);
  let ready = $state(false);
  let picked = $state('');
  let tab = $state('flight');
  // ── Свои сборки: лежат на сервере, их можно назначить картам ──
  const OLD_STORE = 'gotiga_defence_lab_builds';
  type Snap = Pick<Build, 'numbers' | 'kind' | 'colors' | 'dyn'>;
  let loaded = $state<Snap | null>(null);
  let naming = $state(false);
  let nameDraft = $state('');
  let confirmDelete = $state(false);
  let adding = $state('');
  /** Идёт запрос к серверу: кнопки сборок не нажимаются второй раз. */
  let saving = $state(false);
  async function save(builds2: ShotBuildDef[], cards2: Record<string, string>): Promise<boolean> {
    if (saving) return false;
    saving = true;
    try {
      return await onsave(builds2, cards2);
    } finally {
      saving = false;
    }
  }
  const toBuild = (d: ShotBuildDef): Build => ({
    id: d.id,
    name: { en: d.name, ru: d.name },
    note: { en: '', ru: '' },
    // На сервере ключи без группы (`shotSpeed`), в лаборатории — путь (`abilities.shotSpeed`).
    numbers: Object.fromEntries(Object.entries(d.numbers).map(([k, v]) => [`abilities.${k}`, v])),
    kind: (d.kind || 'orb') as Build['kind'],
    colors: d.color ? [d.color, d.color2 || d.color] : undefined,
    dyn: d.dynamics,
  });
  const custom = $derived(builds.map(toBuild));
  const allBuilds = $derived([...BUILDS, ...custom]);
  const current = $derived(allBuilds.find((b) => b.id === picked) ?? null);
  const isCustom = $derived(!!picked && builds.some((b) => b.id === picked));
  /** Карты, у которых выбрана сейчас редактируемая сборка. */
  const assigned = $derived(cards.filter((c) => cardShot[c.slug] === picked));
  const cardTitle = (c: BattleCard) => c.titleRu || c.slug;
  function snapshot(): Snap {
    const { id: _id, ...d } = dyn as unknown as Record<string, number | string>;
    return { numbers: Object.fromEntries(KEYS.map((k) => [k, values[k]])), kind, colors: tint ?? undefined, dyn: d as Record<string, number> };
  }
  const dirty = $derived(!!loaded && JSON.stringify(snapshot()) !== JSON.stringify(loaded));
  const bare = (n: Record<string, number>) => Object.fromEntries(Object.entries(n).map(([k, v]) => [k.replace(/^abilities\./, ''), v]));
  function toDef(id: string, name: string): ShotBuildDef {
    const sn = snapshot();
    return { id, name, numbers: bare(sn.numbers), kind: sn.kind, color: sn.colors?.[0] ?? '', color2: sn.colors?.[1] ?? '', dynamics: sn.dyn as Record<string, number> };
  }
  function startNaming() {
    nameDraft = current ? (isCustom ? current.name[L] : `${current.name[L]} ${T.copySuffix}`) : T.newBuild;
    naming = true;
  }
  async function saveCopy() {
    const name = nameDraft.trim() || T.newBuild;
    const id = `u:${Date.now().toString(36)}`;
    if (await save([...builds, toDef(id, name)], cardShot)) {
      picked = id;
      loaded = snapshot();
      naming = false;
      flash(T.copySaved);
    }
  }
  async function saveOver() {
    if (!isCustom) return;
    const name = current?.name[L] ?? T.newBuild;
    if (await save(builds.map((b) => (b.id === picked ? toDef(picked, name) : b)), cardShot)) {
      loaded = snapshot();
      flash(T.copySaved);
    }
  }
  async function renameBuild() {
    const name = nameDraft.trim();
    if (!isCustom || !name) return;
    if (await save(builds.map((b) => (b.id === picked ? { ...b, name } : b)), cardShot)) naming = false;
  }
  async function deleteBuild() {
    if (!confirmDelete) {
      confirmDelete = true;
      // Второе нажатие нужно скоро: иначе согласие остаётся висеть.
      setTimeout(() => (confirmDelete = false), 4000);
      return;
    }
    const gone = picked;
    const rest = Object.fromEntries(Object.entries(cardShot).filter(([, id]) => id !== gone));
    if (await save(builds.filter((b) => b.id !== gone), rest)) {
      picked = '';
      loaded = null;
      confirmDelete = false;
    }
  }
  async function assign(slug: string) {
    if (!slug || !isCustom) return;
    adding = '';
    await save(builds, { ...cardShot, [slug]: picked });
  }
  async function unassign(slug: string) {
    const { [slug]: _gone, ...rest } = cardShot;
    await save(builds, rest);
  }
  /** Сборки, сохранённые раньше в этом браузере, переезжают на сервер один раз. */
  async function moveOldBuilds() {
    try {
      const raw = JSON.parse(localStorage.getItem(OLD_STORE) ?? '[]') as Build[];
      if (!Array.isArray(raw) || !raw.length) return;
      const fresh = raw
        .filter((b) => !builds.some((x) => x.id === b.id))
        .map((b): ShotBuildDef => ({ id: b.id, name: b.name?.ru || b.name?.en || T.newBuild, numbers: bare(b.numbers ?? {}), kind: b.kind ?? 'orb', color: b.colors?.[0] ?? '', color2: b.colors?.[1] ?? '', dynamics: b.dyn ?? {} }));
      if (fresh.length && !(await onsave([...builds, ...fresh], cardShot))) return;
      localStorage.removeItem(OLD_STORE);
    } catch {
      /* нечего переносить */
    }
  }
  let renaming = $state(false);
  /** Поле названия получает фокус сразу, как открылось. */
  function focusNow(node: HTMLInputElement) {
    node.focus();
    node.select();
  }
  /** Числа, как они сейчас в игре: от них считается «изменено» и возврат по одному. */
  let base = $state<Record<string, number>>({});
  let dynBase = $state<Record<string, number>>({ ...DYN_NOW } as unknown as Record<string, number>);
  /** Сколько шагов ещё ждать, пока карта выстрелит один раз по просьбе. */
  let wantShot = 0;
  let balanceNow: unknown = {};

  let canvas: HTMLCanvasElement;
  let box: HTMLDivElement;
  let cssW = 0;
  let cssH = 0;
  let raf = 0;
  let engine: Engine | null = null;
  const fx = new Fx();
  fx.set('norm');
  let clock = 0;
  let last = 0;
  let acc = 0;
  let aim = { x: 9000, y: 5000 };
  let manual = false;
  let held = false;
  let sim: DefenceState | null = null;
  let arcs: { x: number; y: number; x2: number; y2: number; born: number; ring: number; color: string }[] = [];
  let homes = $state<{ id: number; x: number; y: number }[]>([]);
  let sweep = 0;
  let chainAt = -1;
  let chainN = 0;
  let resetAt = 0;
  let room: HTMLImageElement | null = null;

  const preset = $derived.by(() => {
    const p = newPreset('lab', 'lab', kind);
    if (tint) p.projectile = { ...p.projectile, color: tint[0], color2: tint[1] };
    return p;
  });
  $effect(() => fx.setDyn(dyn));

  $effect(() => {
    const src = images.room ? (webPublicUrl(images.room) ?? images.room) : null;
    if (!src) return;
    const img = new Image();
    img.onload = () => (room = img);
    img.src = src;
  });

  const field = (path: string) => fields.find((f) => f.path === path);
  const label = (path: string) => BALANCE_LABELS[path]?.[L] ?? path;
  const dynRec = $derived(dyn as unknown as Record<string, number>);
  const isOff = (path: string) => !!NEEDS[path] && !((values[NEEDS[path]] ?? 0) > 0);
  const tabChanged = (t: (typeof TABS)[number]) =>
    (t.paths ?? []).filter((p) => values[p] !== base[p]).length + (t.dyn ?? []).filter((k) => dynRec[k] !== dynBase[k]).length;
  const changedCount = $derived(TABS.reduce((n, t) => n + tabChanged(t), 0));
  const activeTab = $derived(TABS.find((x) => x.id === tab) ?? TABS[0]);
  function setDyn(key: string, v: number) {
    dynRec[key] = v;
    wantShot = 90;
  }
  const step = (f: BalanceField) => (f.unit === 'milli' ? 50 : 1);

  function layout(): { x: number; y: number }[] {
    if (scene === 'free' && homes.length) return homes.map((h) => ({ x: h.x, y: h.y }));
    if (scene === 'row') return [0, 1, 2, 3, 4].map((i) => ({ x: 11800, y: 1800 + i * 1600 }));
    if (scene === 'cluster') return [[0, 0], [1, 0], [-1, 0], [0, 1], [0, -1], [1, 1], [-1, -1]].map(([a, b]) => ({ x: 11500 + a * 1000, y: 5000 + b * 1000 }));
    return [0, 1, 2, 3, 4, 5, 6, 7].map((i) => ({ x: 11000 + Math.cos((i / 8) * Math.PI * 2) * 2700, y: 5000 + Math.sin((i / 8) * Math.PI * 2) * 2700 }));
  }

  /** Все числа игры: сохранённые на сервере, поверх них — ползунки лаборатории. */
  function flatNow(): Record<string, number> {
    return { ...(view ? withDefaults(view.fields, view.balance) : defaultsOf(fields)), ...values };
  }

  /** Подставить числа ползунков в идущую партию, не перезапуская её. Состояние страницы
   *  приходит без чисел баланса, поэтому при каждой загрузке их надо вложить обратно. */
  function pushBalance() {
    balanceNow = nest(flatNow());
    patchState(() => {});
  }

  /** Правка состояния идущей партии: взять, изменить, вложить числа баланса, загрузить. */
  function patchState(change: (s: Record<string, any>) => void) {
    if (!engine) return;
    const s = engine.state() as unknown as Record<string, any> | null;
    if (!s) return;
    change(s);
    s.balance = balanceNow;
    engine.load(s as unknown as DefenceState);
    sim = engine.state();
  }

  const mkPest = (h: { id: number; x: number; y: number }) => ({ id: h.id, kind: 'mouse', x: h.x, y: h.y, hp: 9_000_000, maxHp: 9_000_000, cooldown: 0, target: { kind: 'fighter', id: 0 }, slowLeft: 0, speed: 0 });

  /** «Выстрел»: карта готова сразу, без ожидания перезарядки. */
  function fireNow() {
    patchState((s) => {
      s.squad[0].ready = [0, 0, 0];
      s.squad[0].cooldown = 0;
    });
    wantShot = 90;
  }

  const clampX = (v: number) => Math.min(ROOM_W - 500, Math.max(500, v));
  const clampY = (v: number) => Math.min(ROOM_H - 500, Math.max(500, v));

  function addEnemy() {
    if (homes.length >= 12) return;
    const id = Math.max(99, ...homes.map((h) => h.id)) + 1;
    const h = { id, x: clampX(11000 + (homes.length % 4) * 600), y: clampY(2500 + (homes.length % 5) * 1200) };
    homes.push(h);
    scene = 'free';
    patchState((s) => s.pests.push(mkPest(h)));
  }

  function removeEnemy(id: number) {
    if (homes.length <= 1) return;
    homes = homes.filter((h) => h.id !== id);
    scene = 'free';
    patchState((s) => (s.pests = (s.pests as { id: number }[]).filter((p) => p.id !== id)));
  }

  /** Что под точкой: противник (его круг) или карта. */
  function thingAt(x: number, y: number): { kind: 'hero' } | { kind: 'pest'; id: number } | null {
    const hero = sim?.squad[0];
    if (hero && Math.hypot(hero.x - x, hero.y - y) <= FIGHTER_RADIUS * 1.3) return { kind: 'hero' };
    let best: { id: number; d: number } | null = null;
    for (const h of homes) {
      const d = Math.hypot(h.x - x, h.y - y);
      if (d <= 420 && (!best || d < best.d)) best = { id: h.id, d };
    }
    return best ? { kind: 'pest', id: best.id } : null;
  }

  function moveDragged(x: number, y: number) {
    if (!drag) return;
    const nx = clampX(x);
    const ny = clampY(y);
    if (drag.kind === 'hero') {
      heroAt = { x: nx, y: ny };
      patchState((s) => {
        s.squad[0].x = nx;
        s.squad[0].y = ny;
      });
    } else {
      const id = drag.id;
      const h = homes.find((q) => q.id === id);
      if (!h) return;
      h.x = nx;
      h.y = ny;
      scene = 'free';
      patchState((s) => {
        const p = (s.pests as Record<string, number>[]).find((q) => q.id === id);
        if (p) Object.assign(p, { x: nx, y: ny, kx: 0, ky: 0 });
      });
    }
  }

  /** Новая партия с числами из ползунков и мишенями, которых не убить. */
  function restart() {
    if (!engine || !fields.length) return;
    const flat = flatNow();
    balanceNow = nest(flat);
    const setup = {
      seed: '1',
      work: { health: 100, armor: 1, material: 'ceramic' },
      squad: [{ power: 5, health: 80, armor: 2, ward: 1, reach: 3, step: 1, verbs: [], race: 'mages', level: 4 }],
      hard: false,
      balance: balanceNow,
    };
    if (!engine.start(setup)) return;
    const s = engine.state() as unknown as Record<string, any>;
    s.phase = 'fighting';
    s.bossCalled = true;
    s.spawns = [];
    homes = layout().map((p, i) => ({ id: 100 + i, ...p }));
    s.pests = homes.map(mkPest);
    s.nextId = 1000;
    s.squad[0].actions = ['shot', 'throw', 'area'];
    s.squad[0].x = heroAt.x;
    s.squad[0].y = heroAt.y;
    s.balance = balanceNow;
    engine.load(s as unknown as DefenceState);
    fx.reset();
    fx.setDyn(dyn);
    arcs = [];
    sim = engine.state();
  }

  function setNumber(path: string, v: number) {
    values[path] = v;
    pushBalance();
    wantShot = 90;
  }

  function applyBuild(b: Build) {
    const d = defaultsOf(fields);
    values = { ...Object.fromEntries(KEYS.map((k) => [k, d[k]])), ...b.numbers };
    dyn = { ...DYN_NOW, ...b.dyn, id: 'custom' };
    kind = b.kind;
    tint = b.colors ?? null;
    picked = b.id;
    naming = false;
    confirmDelete = false;
    restart();
    loaded = snapshot();
  }

  /** Выбрать сборку; несохранённые правки не теряются молча. */
  function pick(b: Build) {
    if ((dirty || (!current && changedCount > 0)) && !confirm(T.discard)) return;
    applyBuild(b);
  }

  function resetAll() {
    if ((dirty || (!current && changedCount > 0)) && !confirm(T.discard)) return;
    const d = defaultsOf(fields);
    values = Object.fromEntries(KEYS.map((k) => [k, d[k]]));
    dyn = { ...DYN_NOW, id: 'custom' };
    kind = 'orb';
    tint = null;
    picked = '';
    loaded = null;
    naming = false;
    restart();
  }

  async function applyToGame() {
    if (!view) return;
    busy = true;
    saveCustomDyn({ ...dyn, kind, color: tint?.[0], color2: tint?.[1] });
    try {
      const flat = { ...withDefaults(view.fields, view.balance), ...values };
      const name = current?.name[L] ?? '';
      const note = `${L === 'ru' ? 'Лаборатория выстрела' : 'Shot lab'}${name ? `: ${name}` : ''}`;
      await api.adminSaveDefenceBalance(nest(flat), note);
      base = { ...values };
      dynBase = { ...(dyn as unknown as Record<string, number>) };
      flash(T.applied);
    } catch (err) {
      flash(err instanceof ApiError ? err.message : T.unsaved);
    } finally {
      busy = false;
    }
  }

  // ── События движка → отклик, как в игре ──
  function handle(e: DefenceEvent) {
    if (!sim) return;
    const hero = sim.squad[0];
    if (e.type === 'acted' && hero && (e.action === 'shot' || e.action === 'throw')) {
      wantShot = 0;
      const angle = Math.atan2(e.y - hero.y, e.x - hero.x);
      fx.muzzle(hero.x, hero.y, angle, clock, preset);
      onShot(fx, dyn, 'hero', hero.x, hero.y, angle, preset.muzzle.color, clock);
    } else if (e.type === 'hit' && e.to.kind === 'pest' && hero) {
      const key = `p${e.to.id}`;
      fx.hit(key, clock);
      fx.impact(impactFor(preset, 'shot'), e.x, e.y, clock);
      onHit(fx, dyn, key, e.x, e.y, Math.atan2(e.y - hero.y, e.x - hero.x), preset.impact.color, clock);
    } else if (e.type === 'shotFx') {
      const color = e.kind === 'chain' ? '#2f8cff' : e.kind === 'blast' ? '#ff9a3c' : e.kind === 'split' ? '#ffd86b' : '#cfa2ff';
      // Прыжки цепи идут по очереди, по 70 мс.
      if (e.kind === 'chain') {
        if (clock - chainAt > 0.05) chainN = 0;
        chainAt = clock;
      }
      const delay = e.kind === 'chain' ? chainN++ * 0.07 : 0;
      arcs.push({ x: e.x, y: e.y, x2: e.x2, y2: e.y2, born: clock + delay, ring: e.kind === 'blast' ? e.x2 : e.kind === 'chain' ? 0 : 800, color });
      fx.pop(e.kind === 'chain' ? e.x2 : e.x, e.kind === 'chain' ? e.y2 : e.y, e.kind === 'blast' ? 16 : 7, color, e.kind === 'blast' ? 6500 : 4500, clock);
    }
  }

  function tickEngine() {
    if (!engine || !sim) return;
    // Прицел: то бежит по мишеням сам, то следует за мышью.
    if (!manual && homes.length) {
      const t = homes[Math.floor(sweep) % homes.length];
      aim = { x: t.x, y: t.y };
    }
    const fire = (auto && !manual) || held || wantShot > 0;
    if (wantShot > 0) wantShot--;
    engine.tick(0, fire ? PRESS_ACT[0] : 0, aim.x, aim.y, false);
    sim = engine.state();
    for (const e of engine.events()) handle(e);
    if (sim) fx.follow(sim.shots);
  }

  function frame(t: number) {
    raf = requestAnimationFrame(frame);
    const dt = Math.min(0.05, (t - last) / 1000) * fx.timeScale() * (slow ? 0.2 : 1);
    last = t;
    if (!engine || !sim) return;
    clock += dt;
    sweep += dt / 1.4;
    fx.update(dt, clock);
    if (clock - resetAt > 1.3) {
      // Мишени возвращаются на места: их отбрасывает, а убить нельзя.
      resetAt = clock;
      const s = engine.state() as unknown as Record<string, any>;
      for (const p of s.pests as Record<string, number>[]) {
        const h = homes.find((x) => x.id === p.id);
        if (h) Object.assign(p, { x: h.x, y: h.y, kx: 0, ky: 0, hp: 9_000_000 });
      }
      s.balance = balanceNow;
      engine.load(s as unknown as DefenceState);
    }
    if (!fx.frozen(clock)) {
      acc += dt;
      const stepDur = 1 / engine.stepsPerSecond;
      let n = 0;
      while (acc >= stepDur && n++ < 6) {
        acc -= stepDur;
        tickEngine();
      }
    }
    paint();
  }

  function paint() {
    const ctx = canvas?.getContext('2d');
    if (!ctx || !cssW || !sim) return;
    const dpr = window.devicePixelRatio || 1;
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.clearRect(0, 0, cssW, cssH);
    const k = cssW / ROOM_W;
    ctx.save();
    ctx.scale(k, k);
    const sh = fx.shakeOffset();
    if (sh.x || sh.y || sh.rot) {
      ctx.translate(ROOM_W / 2, ROOM_H / 2);
      ctx.rotate(sh.rot);
      ctx.scale(sh.scale, sh.scale);
      ctx.translate(-ROOM_W / 2 + sh.x, -ROOM_H / 2 + sh.y);
    }
    ctx.fillStyle = '#e9dcc4';
    ctx.fillRect(0, 0, ROOM_W, ROOM_H);
    if (room) ctx.drawImage(room, 0, 0, ROOM_W, ROOM_H);
    ctx.strokeStyle = '#6f3b24';
    ctx.lineWidth = 60;
    ctx.strokeRect(0, 0, ROOM_W, ROOM_H);
    for (const p of sim.pests) {
      const pose = fx.pose(`p${p.id}`, clock);
      ctx.save();
      ctx.translate(p.x + pose.dx, p.y + pose.dy);
      ctx.scale(pose.sx, pose.sy);
      ctx.fillStyle = 'rgba(52,37,28,0.18)';
      ctx.beginPath();
      ctx.ellipse(0, 260, 300, 90, 0, 0, Math.PI * 2);
      ctx.fill();
      ctx.fillStyle = '#8a6a52';
      ctx.beginPath();
      ctx.arc(0, 0, 325, 0, Math.PI * 2);
      ctx.fill();
      ctx.fillStyle = '#34251c';
      for (const sx of [-1, 1]) {
        ctx.beginPath();
        ctx.arc(sx * 115, -50, 40, 0, Math.PI * 2);
        ctx.fill();
      }
      if (pose.flash > 0) {
        ctx.globalAlpha = pose.flash * 0.9;
        ctx.fillStyle = '#fff';
        ctx.beginPath();
        ctx.arc(0, 0, 325, 0, Math.PI * 2);
        ctx.fill();
      }
      ctx.restore();
    }
    if (mode === 'move') {
      ctx.save();
      ctx.lineWidth = 36;
      for (const p of sim.pests) {
        const on = (drag?.kind === 'pest' && drag.id === p.id) || hovered === `p${p.id}`;
        ctx.strokeStyle = on ? 'rgba(198,95,60,0.95)' : 'rgba(111,59,36,0.35)';
        ctx.setLineDash(on ? [] : [120, 120]);
        ctx.beginPath();
        ctx.arc(p.x, p.y, 420, 0, Math.PI * 2);
        ctx.stroke();
      }
      ctx.restore();
    }
    const hero = sim.squad[0];
    if (hero) {
      const pose = fx.pose('hero', clock);
      const r = FIGHTER_RADIUS * 1.15;
      ctx.save();
      ctx.translate(hero.x + pose.dx, hero.y + pose.dy);
      ctx.fillStyle = '#fff6e8';
      ctx.strokeStyle = '#6f3b24';
      ctx.lineWidth = 50;
      ctx.beginPath();
      ctx.roundRect(-r, -r, r * 2, r * 2, 160);
      ctx.fill();
      ctx.stroke();
      ctx.restore();
      ctx.save();
      ctx.strokeStyle = 'rgba(198,95,60,0.5)';
      ctx.lineWidth = 30;
      ctx.beginPath();
      ctx.arc(aim.x, aim.y, 260, 0, Math.PI * 2);
      ctx.moveTo(aim.x - 420, aim.y);
      ctx.lineTo(aim.x + 420, aim.y);
      ctx.moveTo(aim.x, aim.y - 420);
      ctx.lineTo(aim.x, aim.y + 420);
      ctx.stroke();
      ctx.restore();
    }
    for (const a of arcs) {
      const age = (clock - a.born) / 0.4;
      if (age < 0 || age > 1) continue;
      if (a.ring) {
        ctx.globalAlpha = 1 - age;
        ctx.strokeStyle = a.color;
        ctx.lineWidth = 80 * (1 - age);
        ctx.beginPath();
        ctx.arc(a.x, a.y, a.ring * (0.3 + 0.7 * age), 0, Math.PI * 2);
        ctx.stroke();
      } else {
        drawBolt(ctx, a.x, a.y, a.x2, a.y2, { color: a.color, width: 110, alpha: Math.max(0, 1 - age * 2.2), now: clock, seed: Math.round(a.x + a.y * 3), branches: 2 });
      }
    }
    arcs = arcs.filter((a) => clock - a.born < 0.4);
    ctx.globalAlpha = 1;
    // Снаряды, как в игре: сглаживание между шагами.
    const sps = engine?.stepsPerSecond ?? 30;
    const back = 1 - Math.min(1, Math.max(0, acc * sps));
    for (const cur of sim.shots) {
      const s = {
        ...cur,
        x: Math.min(ROOM_W, Math.max(0, cur.x - cur.vx * back)),
        y: Math.min(ROOM_H, Math.max(0, cur.y - cur.vy * back)),
      };
      const trail = fx.trails.get(cur.id);
      if (hero && Math.hypot(s.x - hero.x, s.y - hero.y) < FIGHTER_RADIUS * 0.9) continue;
      drawShot(ctx, preset, s, trail, clock, dyn, (trail?.length ?? 0) / sps, false);
    }
    for (const i of fx.impacts) {
      const a = (clock - i.born) / IMPACT_SECONDS;
      if (a >= 0 && a <= 1) drawImpact(ctx, i.preset, i.x, i.y, a, i.seed);
    }
    for (const m of fx.muzzles) {
      const a = (clock - m.born) / MUZZLE_SECONDS;
      if (m.preset && a >= 0 && a <= 1) drawMuzzle(ctx, m.preset, m.x, m.y, m.angle, a);
    }
    for (const p of fx.particles) {
      ctx.globalAlpha = Math.max(0, 1 - (clock - p.born) / p.life);
      ctx.fillStyle = p.color;
      ctx.beginPath();
      ctx.arc(p.x, p.y, p.r, 0, Math.PI * 2);
      ctx.fill();
    }
    ctx.globalAlpha = 1;
    ctx.restore();
  }

  function roomPoint(e: PointerEvent | MouseEvent) {
    const r = canvas.getBoundingClientRect();
    return { x: ((e.clientX - r.left) / r.width) * ROOM_W, y: ((e.clientY - r.top) / r.height) * ROOM_H };
  }

  function onDown(e: PointerEvent) {
    const p = roomPoint(e);
    if (mode === 'move') {
      const t = thingAt(p.x, p.y);
      if (!t) return;
      drag = t;
      canvas.setPointerCapture(e.pointerId);
      return;
    }
    manual = true;
    held = true;
    aim = p;
  }

  function onMove(e: PointerEvent) {
    const p = roomPoint(e);
    if (mode === 'move') {
      if (drag) moveDragged(p.x, p.y);
      else {
        const t = thingAt(p.x, p.y);
        hovered = t ? (t.kind === 'hero' ? 'hero' : `p${t.id}`) : '';
      }
      return;
    }
    manual = true;
    aim = p;
  }

  function onUp() {
    drag = null;
    held = false;
  }

  /** Двойное нажатие на противника в режиме перетаскивания убирает его. */
  function onDouble(e: MouseEvent) {
    if (mode !== 'move') return;
    const p = roomPoint(e);
    const t = thingAt(p.x, p.y);
    if (t?.kind === 'pest') removeEnemy(t.id);
  }

  function pointer(e: PointerEvent) {
    const r = canvas.getBoundingClientRect();
    aim = { x: ((e.clientX - r.left) / r.width) * ROOM_W, y: ((e.clientY - r.top) / r.height) * ROOM_H };
  }

  onMount(() => {
    void moveOldBuilds();
    let observer: ResizeObserver | null = null;
    (async () => {
      try {
        view = await api.adminGetDefenceBalance();
        fields = view.fields;
        const defaults = defaultsOf(fields);
        const saved = withDefaults(fields, view.balance);
        values = Object.fromEntries(KEYS.map((k) => [k, saved[k] ?? defaults[k]]));
        base = { ...values };
      } catch (err) {
        flash(err instanceof ApiError ? err.message : String(err));
        return;
      }
      try {
        engine = await loadEngine();
      } catch {
        return;
      }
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

  onDestroy(() => {
    cancelAnimationFrame(raf);
  });
</script>

<div class="space-y-4 text-sm">
  <p class="text-[#6f3b24]">{T.intro}</p>

  <div class="flex flex-wrap items-center gap-2">
    <span class="text-[11px] uppercase tracking-widest text-[#6f3b24]">{T.builds}</span>
    {#each allBuilds as b (b.id)}
      {@const n = Object.values(cardShot).filter((id) => id === b.id).length}
      <button type="button" class="border px-3 py-1 text-xs hover:bg-[#34251c] hover:text-[#f8f1e7] {b.id.startsWith('u:') ? 'border-[#c65f3c]' : 'border-[#d8c6b1]'} {picked === b.id ? 'bg-[#34251c] text-[#f8f1e7]' : ''}" title={n ? `${b.note[L]} ${T.cardsCount} ${n}`.trim() : b.note[L]} disabled={!ready} onclick={() => pick(b)}>{b.name[L]}{#if n}<span class="ml-1 opacity-70">· {n}</span>{/if}</button>
    {/each}
    <button type="button" class="border border-[#d8c6b1] px-3 py-1 text-xs" disabled={!ready} onclick={resetAll}>{T.reset}</button>
  </div>
  {#if current?.note[L]}<p class="text-xs text-[#6f3b24]">{current.note[L]}</p>{/if}

  <div class="flex flex-wrap items-center gap-2 border border-[#d8c6b1] bg-[#fffaf1] px-3 py-2">
    <span class="text-[11px] uppercase tracking-widest text-[#6f3b24]">{T.editing}</span>
    <b class="text-base">{current ? current.name[L] : T.gameNow}</b>
    {#if dirty || (!current && changedCount > 0)}<span class="text-xs text-[#c65f3c]">● {T.changed}</span>{/if}
    <span class="text-xs text-[#6f3b24]">· {KIND_NAMES[kind][L]}</span>
    <span class="ml-auto flex flex-wrap items-center gap-2 text-xs">
      {#if naming}
        <input class="border border-[#d8c6b1] bg-white px-2 py-1" bind:value={nameDraft} use:focusNow maxlength="60" onkeydown={(e) => (e.key === 'Enter' ? (renaming ? renameBuild() : saveCopy()) : e.key === 'Escape' && (naming = false))} aria-label={T.nameLabel} />
        <button type="button" class="border border-[#34251c] bg-[#34251c] px-3 py-1 text-[#f8f1e7] disabled:opacity-50" disabled={saving} onclick={() => (renaming ? renameBuild() : saveCopy())}>OK</button>
        <button type="button" class="border border-[#d8c6b1] px-3 py-1" onclick={() => (naming = false)}>{T.cancel}</button>
      {:else}
        <button type="button" class="border border-[#34251c] px-3 py-1 disabled:opacity-50" disabled={!ready || saving} onclick={() => { renaming = false; startNaming(); }}>{T.saveCopy}</button>
        {#if isCustom}
          <button type="button" class="border border-[#d8c6b1] px-3 py-1 disabled:opacity-40" disabled={!dirty || saving} onclick={saveOver}>{T.saveOver}</button>
          <button type="button" class="border border-[#d8c6b1] px-3 py-1" onclick={() => { renaming = true; nameDraft = current?.name[L] ?? ''; naming = true; }}>{T.rename}</button>
          <button type="button" class="border border-[#d8c6b1] px-3 py-1 disabled:opacity-50 {confirmDelete ? 'bg-[#6f3b24] text-[#f8f1e7]' : ''}" disabled={saving} onclick={deleteBuild}>{confirmDelete ? (assigned.length ? T.deleteSureCards : T.deleteSure) : T.del}</button>
        {/if}
      {/if}
    </span>
  </div>

  {#if isCustom}
    <div class="flex flex-wrap items-center gap-2 border border-[#d8c6b1] px-3 py-2 text-xs">
      <span class="text-[11px] uppercase tracking-widest text-[#6f3b24]">{T.shootsWith}</span>
      {#each assigned as c (c.id)}
        <span class="flex items-center gap-1 border border-[#34251c] px-2 py-1">{cardTitle(c)}<button type="button" class="px-1" title={T.unassign} onclick={() => unassign(c.slug)}>×</button></span>
      {:else}
        <span class="text-[#6f3b24]">{T.noCards}</span>
      {/each}
      <select class="border border-[#d8c6b1] bg-white px-2 py-1" bind:value={adding} onchange={() => assign(adding)}>
        <option value="">{T.addCard}</option>
        {#each cards.filter((c) => cardShot[c.slug] !== picked) as c (c.id)}
          <option value={c.slug}>{cardTitle(c)}{cardShot[c.slug] ? ` — ${T.nowHas} ${builds.find((b) => b.id === cardShot[c.slug])?.name ?? ''}` : ''}</option>
        {/each}
      </select>
      {#if dirty && assigned.length}<span class="text-[#c65f3c]">{T.dirtyAssigned}</span>{/if}
    </div>
  {:else if picked}
    <p class="text-xs text-[#6f3b24]">{T.builtinNote}</p>
  {/if}

  <div class="grid gap-4 lg:grid-cols-[minmax(0,1.5fr)_minmax(0,1fr)]">
    <div class="space-y-2 self-start lg:sticky lg:top-2">
      <div bind:this={box} class="box">
        <canvas
          bind:this={canvas}
          class:grab={mode === 'move'}
          class:grabbing={!!drag}
          onpointermove={(e) => onMove(e)}
          onpointerdown={(e) => onDown(e)}
          onpointerup={() => onUp()}
          onpointercancel={() => onUp()}
          ondblclick={(e) => onDouble(e)}
          onpointerleave={() => {
            if (drag) return;
            held = false;
            manual = false;
            hovered = '';
          }}
        ></canvas>
      </div>
      <div class="flex flex-wrap items-center gap-x-4 gap-y-2 text-xs">
        <label class="flex items-center gap-2"><input type="checkbox" bind:checked={auto} /> {T.auto}</label>
        <button type="button" class="border border-[#34251c] bg-[#c65f3c] px-4 py-1 font-semibold uppercase tracking-widest text-white" disabled={!ready} onclick={fireNow}>{T.once}</button>
        <label class="flex items-center gap-2"><input type="checkbox" bind:checked={slow} /> {T.slow}</label>
        <span class="flex items-center border border-[#d8c6b1]" role="group" aria-label={T.mouse}>
          <button type="button" class="px-3 py-1 {mode === 'aim' ? 'bg-[#34251c] text-[#f8f1e7]' : ''}" aria-pressed={mode === 'aim'} onclick={() => (mode = 'aim')}>{T.modeAim}</button>
          <button type="button" class="px-3 py-1 {mode === 'move' ? 'bg-[#34251c] text-[#f8f1e7]' : ''}" aria-pressed={mode === 'move'} onclick={() => (mode = 'move')}>{T.modeMove}</button>
        </span>
        {#if mode === 'move'}
          <button type="button" class="border border-[#d8c6b1] px-3 py-1" disabled={homes.length >= 12} onclick={addEnemy}>{T.addEnemy}</button>
        {/if}
        <label class="flex items-center gap-2">
          {T.scene}
          <select bind:value={scene} onchange={restart} class="border border-[#d8c6b1] bg-white px-2 py-1">
            {#each ['row', 'cluster', 'ring', 'free'] as s (s)}<option value={s}>{T.scenes[s as 'row']}</option>{/each}
          </select>
        </label>
        <label class="flex items-center gap-2">
          {T.kind}
          <select bind:value={kind} onchange={() => (tint = null)} class="border border-[#d8c6b1] bg-white px-2 py-1">
            {#each PROJECTILE_KINDS as k (k)}<option value={k}>{KIND_NAMES[k][L]}</option>{/each}
          </select>
        </label>
        <button type="button" class="ml-auto border border-[#34251c] bg-[#34251c] px-4 py-2 uppercase tracking-widest text-[#f8f1e7]" disabled={busy || !view} onclick={applyToGame}>{T.apply}</button>
      </div>
      <p class="text-[11px] text-[#6f3b24]">{mode === 'move' ? T.moveHint : T.live} {T.hint}</p>
    </div>

    <div>
      <div class="mb-3 flex flex-wrap gap-1" role="tablist">
        {#each TABS as t (t.id)}
          {@const n = tabChanged(t)}
          <button type="button" role="tab" aria-selected={tab === t.id} class="border border-[#d8c6b1] px-3 py-1 text-xs {tab === t.id ? 'bg-[#34251c] text-[#f8f1e7]' : 'hover:bg-[#efe3d1]'}" onclick={() => (tab = t.id)}>
            {t.name[L]}{#if n}<span class="ml-1 text-[#c65f3c]" class:!text-[#f2b08f]={tab === t.id} title={T.changed}>●{n}</span>{/if}
          </button>
        {/each}
      </div>
      <p class="mb-2 text-[11px] uppercase tracking-widest text-[#6f3b24]">{activeTab.paths ? T.engine : T.look}</p>
      <div class="space-y-3">
        {#each activeTab.paths ?? [] as path (path)}
          {@const f = field(path)}
          {#if f}
            {@const v = values[path] ?? f.default}
            {@const changed = values[path] !== base[path]}
            {@const off = isOff(path)}
            <div class="text-xs" class:opacity-40={off} title={off ? `${T.needs} ${label(NEEDS[path])}` : undefined}>
              <div class="flex items-center justify-between gap-2">
                <span class={changed ? 'text-[#c65f3c]' : ''}>{label(path)}</span>
                <span class="flex items-center gap-1">
                  <b>{toShown(f, v)}</b>
                  <button type="button" class="px-1 disabled:opacity-20" disabled={!changed} title={T.back} onclick={() => setNumber(path, base[path])}>↺</button>
                </span>
              </div>
              <input class="w-full" type="range" min={f.soft[0]} max={f.soft[1]} step={step(f)} value={v} oninput={(e) => setNumber(path, Number(e.currentTarget.value))} />
            </div>
          {/if}
        {/each}
        {#each DYN_SLIDERS.filter(([key]) => activeTab.dyn?.includes(key)) as [key, name, lo, hi, st] (key)}
          {@const changed = dynRec[key] !== dynBase[key]}
          <div class="text-xs">
            <div class="flex items-center justify-between gap-2">
              <span class={changed ? 'text-[#c65f3c]' : ''}>{name[L]}</span>
              <span class="flex items-center gap-1">
                <b>{dynRec[key]}</b>
                <button type="button" class="px-1 disabled:opacity-20" disabled={!changed} title={T.back} onclick={() => setDyn(key, dynBase[key])}>↺</button>
              </span>
            </div>
            <input class="w-full" type="range" min={lo} max={hi} step={st} value={dynRec[key]} oninput={(e) => setDyn(key, Number(e.currentTarget.value))} />
          </div>
        {/each}
      </div>
    </div>
  </div>
</div>

<style>
  canvas.grab {
    cursor: grab;
  }
  canvas.grabbing {
    cursor: grabbing;
  }
  .box {
    width: 100%;
    border: 1px solid #d8c6b1;
    background: #e9dcc4;
    overflow: hidden;
    touch-action: none;
  }
  canvas {
    display: block;
    width: 100%;
    cursor: crosshair;
  }
</style>
