<script lang="ts">
  /** Вкладка «Дерево улучшений» экрана «Подготовка» для карт версии 3 (`upgrades.rs`).
   *  Вверху — карта, её очки и способности, затем выбор после волны (три улучшения).
   *  Ниже граф: пять тем цепочками (каждое следующее улучшение темы открывается после
   *  предыдущего), общие улучшения и три сочетания на связях между темами; справа —
   *  описание выбранного узла и сборка карты. На телефоне граф заменён списком по
   *  темам. Правил здесь нет: что можно взять сейчас, решает движок (`open`, `f.menu`,
   *  `catalog.upgrades[].requires`), а страница показывает и отправляет выбор. */
  import { t, lang, type TranslationKey } from '$lib/i18n';
  import type { BattleCard } from '$lib/types/api';
  import type { Action, Catalog, DefenceState, Theme, Up, UpgradeInfo } from '$lib/defence/engine';
  import { cardTitle } from './view';

  let {
    game,
    squadCards,
    catalog,
    busy,
    slot = $bindable(0),
    open,
    onpick,
    onfree,
    ontake,
    onmore,
    onremove,
    removeLeft,
    onretake,
  }: {
    game: DefenceState;
    squadCards: BattleCard[];
    catalog: Catalog | null;
    busy: boolean;
    slot: number;
    /** Что карта может взять сейчас (у движка). */
    open: (slot: number) => Up[];
    onpick: (slot: number, index: number) => Promise<void>;
    onfree: (slot: number, up: Up) => Promise<void>;
    /** Очко карты на любое открытое улучшение (когда `catalog.pickAny`). */
    ontake: (slot: number, up: Up) => Promise<void>;
    onmore: (slot: number) => Promise<void>;
    /** Убрать предложенное улучшение до конца партии (номер в предложении карты). */
    onremove: (slot: number, index: number) => Promise<void>;
    /** Сколько вариантов ещё можно убрать за партию. */
    removeLeft: number;
    onretake: (slot: number) => Promise<void>;
  } = $props();

  type Take = 'offer' | 'free' | 'point' | null;
  type Pt = { x: number; y: number };
  type Edge = { a: Pt; b: Pt; theme: Theme | null; ends: string[]; up: Up };
  type Status = { rank: number; take: Take; why: string; blocked: boolean };

  const cap = (s: string) => s[0].toUpperCase() + s.slice(1);
  const nameKey = (u: Up) => `defenceUp3${cap(u)}` as TranslationKey;
  const textKey = (u: Up) => `defenceUp3${cap(u)}Text` as TranslationKey;
  const themeKey = (th: Theme) => `defenceTheme${cap(th)}` as TranslationKey;
  const actionKey = (a: Action) => `defenceAction${cap(a)}` as TranslationKey;

  /** Сколько ступеней темы открывают сочетание (`upgrades.comboNeed`). */
  const THEME_NEED = 2;

  /** Расположение тем в обзоре, условные единицы (пиксели при масштабе 1). */
  const HUBS: Record<Theme, Pt> = {
    slow: { x: 850, y: 495 },
    area: { x: 500, y: 190 },
    move: { x: 1200, y: 190 },
    range: { x: 1200, y: 800 },
    guard: { x: 500, y: 800 },
    heal: { x: 1500, y: 495 },
  };
  const BASE: Pt = { x: 850, y: 60 };
  /** Расстояние от темы до её улучшений; у центральной темы больше: под ней подпись. */
  const RING = 190;
  const RING_CENTER = 215;

  /** Знак узла: символ из набора ниже. Названия и описания — в переводах. */
  const GLYPH: Record<Up, string> = {
    hit: 'hit',
    health: 'heart',
    armor: 'armor',
    reach: 'reach',
    speed: 'run',
    stand: 'stand',
    shotPierce: 'pierce',
    shotRange: 'shot',
    areaWide: 'area',
    areaKnock: 'knock',
    dashLong: 'dash',
    dashTwice: 'dash2',
    slowWide: 'slowwide',
    slowLong: 'glass',
    shieldStrong: 'shieldplus',
    stickyWave: 'wave',
    stickyTrail: 'trail',
    slowingShot: 'snowshot',
    shotStrong: 'boom',
    shotQuick: 'bolt',
    shotVolley: 'volley',
    areaStrong: 'boom',
    areaQuick: 'bolt',
    areaPull: 'pull',
    dashStrong: 'boom',
    dashQuick: 'bolt',
    dashWide: 'blast',
    slowQuick: 'bolt',
    slowHit: 'hit',
    slowDeep: 'down',
    shieldWide: 'shieldwide',
    shieldLong: 'glass',
    shieldQuick: 'bolt',
    shieldReflect: 'mirror',
    dashShield: 'shield',
    shieldHeals: 'cross',
    areaFar: 'far',
    dashSweep: 'blast',
    dashHeals: 'heart',
    shieldKnock: 'knock',
    throwWide: 'blast',
    throwStrong: 'boom',
    throwSlow: 'throwslow',
    throwFar: 'far',
    throwQuick: 'bolt',
    healStrong: 'cross',
    healWide: 'crosswide',
    healLow: 'heartpulse',
    healWork: 'house',
    healQuick: 'bolt',
  };
  const HUB_GLYPH: Record<Theme, string> = { slow: 'slow', area: 'area', guard: 'shield', move: 'dash', range: 'reach', heal: 'cross' };

  const f = $derived(game.squad[slot]);
  const ups = $derived(f?.ups ?? []);
  const all = $derived(catalog?.upgrades ?? []);
  const info = $derived(new Map<Up, UpgradeInfo>(all.map((i) => [i.id, i])));
  const rankOf = (u: Up) => ups.filter((x) => x === u).length;
  const themeLevel = (th: Theme) => ups.filter((u) => info.get(u)?.themes.includes(th)).length;
  const themeDone = (th: Theme) => themeLevel(th) >= THEME_NEED;
  const THEMES = Object.keys(HUBS) as Theme[];
  /** Есть ли у темы сочетание: без него шкала «до сочетания» не нужна. */
  const hasCombo = (th: Theme) => all.some((i) => i.combo?.includes(th));

  const morePrice = $derived((catalog?.more ?? 12) + (catalog?.moreStep ?? 8) * (game.moreUsed ?? 0));
  const retakePrice = $derived((catalog?.retake ?? 10) + (catalog?.retakeStep ?? 5) * (game.retakes ?? 0));

  /** Очко карты тратится на любое открытое улучшение (иначе — одно из трёх предложенных). */
  const pickAny = $derived(!!catalog?.pickAny);
  /** Список даёт движок, а он не реактивен: пересчитывать при смене карты, взятых улучшений, очков и уровня. */
  const openNow = $derived.by(() => {
    void ups.length;
    void f?.points;
    void f?.card.level;
    void game.freePoints;
    return open(slot);
  });
  const freeOpen = $derived(game.freePoints ? openNow : []);
  const pointOpen = $derived(pickAny && f && f.points > 0 ? openNow : []);
  const offer = $derived(f && f.points > 0 && !pickAny ? (f.menu ?? []) : []);

  /** Есть ли у карты способность, к которой относится улучшение. */
  const hasAbility = (i: UpgradeInfo) => !i.ability || (f?.actions ?? []).includes(i.ability);

  /** Может ли эта карта вообще взять улучшение: есть способность, достижимо предыдущее, у сочетания у каждой темы есть что брать. */
  function reachable(i: UpgradeInfo): boolean {
    if (!hasAbility(i)) return false;
    if (i.requires) {
      const r = info.get(i.requires);
      if (r && !reachable(r)) return false;
    }
    return i.combo ? i.combo.every(themeCan) : true;
  }
  const themeCan = (th: Theme): boolean => all.some((x) => !x.combo && x.themes.includes(th) && reachable(x));
  const abilityWhy = (a: Action) => $t('defenceTreeAbilityMissing').replace('{name}', $t(actionKey(a)));
  /** Почему улучшение недоступно этой карте (способность, которой нет). */
  function unreachableWhy(i: UpgradeInfo): string {
    if (!hasAbility(i)) return abilityWhy(i.ability!);
    const r = i.requires ? info.get(i.requires) : null;
    if (r && !reachable(r)) return unreachableWhy(r);
    for (const th of i.combo ?? []) {
      const a = !themeCan(th) ? missingAbility(th) : null;
      if (a) return abilityWhy(a);
    }
    return $t('defenceTreeUnavailable');
  }
  const unavailable = (i: UpgradeInfo) => rankOf(i.id) === 0 && !reachable(i);

  /** Можно ли взять улучшение сейчас; если нет — почему и закрыто ли оно условиями. */
  function status(i: UpgradeInfo): Status {
    const rank = rankOf(i.id);
    if (pointOpen.includes(i.id)) return { rank, take: 'point', why: '', blocked: false };
    if (offer.includes(i.id)) return { rank, take: 'offer', why: '', blocked: false };
    if (freeOpen.includes(i.id)) return { rank, take: 'free', why: '', blocked: false };
    if (rank >= i.maxRank) return { rank, take: null, why: $t('defenceGuideMaxed'), blocked: false };
    if (!reachable(i)) return { rank, take: null, why: unreachableWhy(i), blocked: true };
    if (f && f.card.level < i.unlock) {
      return { rank, take: null, why: $t('defenceGuideFromLevel').replace('{n}', String(i.unlock)), blocked: true };
    }
    if (i.requires && rankOf(i.requires) === 0) {
      return { rank, take: null, why: $t('defenceTreeNeedFirst').replace('{name}', $t(nameKey(i.requires))), blocked: true };
    }
    if (i.combo) {
      const missing = i.combo.filter((th) => !themeDone(th));
      if (missing.length) {
        return { rank, take: null, why: $t('defenceUpgradesNeed').replace('{themes}', missing.map((th) => $t(themeKey(th))).join(' + ')), blocked: true };
      }
    }
    if (!f?.points && !game.freePoints) return { rank, take: null, why: $t('defenceTreeNoPoints'), blocked: false };
    return { rank, take: null, why: $t('defenceGuideLater'), blocked: false };
  }

  /** Прибавка за `rank` рангов в единицах улучшения: «+30 %», «+1», «+1,8 кл.», «+10 с». */
  function gain(i: UpgradeInfo, rank: number): string {
    const v = i.step * rank;
    const num = (x: number) => String(Math.round(x * 10) / 10).replace('.', ',');
    switch (i.unit) {
      case 'percent':
        return `+${num(v)} %`;
      case 'cells':
        return '+' + $t('defenceTreeUnitCells').replace('{n}', num(v / 1000));
      case 'seconds':
        return '+' + $t('defenceTreeUnitSeconds').replace('{n}', num(v / 30));
      default:
        return `+${num(v)}`;
    }
  }
  /** «Сейчас +30 %, станет +60 %» для улучшения с рангом `rank`; пусто, когда число не задано. */
  function effectText(i: UpgradeInfo, rank: number): string {
    if (!i.step) return '';
    return $t('defenceTreeEffect').replace('{from}', gain(i, rank)).replace('{to}', gain(i, rank + 1));
  }

  /** Что нужно для улучшения и что из этого уже есть: список «галочек» в описании. */
  function reqs(i: UpgradeInfo): { ok: boolean; text: string; go?: Up }[] {
    const out: { ok: boolean; text: string; go?: Up }[] = [];
    if (i.ability) out.push({ ok: hasAbility(i), text: $t('defenceTreeReqAbility').replace('{name}', $t(actionKey(i.ability))) });
    if (i.requires) out.push({ ok: rankOf(i.requires) > 0, go: i.requires, text: $t('defenceTreeNeedFirst').replace('{name}', $t(nameKey(i.requires))) });
    if (i.unlock > 1) out.push({ ok: !!f && f.card.level >= i.unlock, text: $t('defenceLevel').replace('{n}', String(i.unlock)) });
    for (const th of i.combo ?? []) {
      out.push({
        ok: themeDone(th),
        text: $t('defenceTreeReqTheme').replace('{name}', $t(themeKey(th))).replace('{n}', String(Math.min(themeLevel(th), THEME_NEED))).replace('{need}', String(THEME_NEED)),
      });
    }
    out.push({ ok: !!f?.points || !!game.freePoints, text: $t('defenceTreeReqPoint') });
    if (f?.points && !game.freePoints && !pickAny) out.push({ ok: offer.includes(i.id), text: $t('defenceTreeReqOffer') });
    return out;
  }

  /** Состояние узла: можно взять / взято не полностью / взято полностью / будет открыто / закрыто. */
  function nodeState(i: UpgradeInfo): 'ready' | 'maxed' | 'taken' | 'open' | 'blocked' | 'unavailable' {
    const st = status(i);
    if (unavailable(i)) return 'unavailable';
    if (st.take) return 'ready';
    if (st.rank >= i.maxRank) return 'maxed';
    if (st.rank > 0) return 'taken';
    return st.blocked ? 'blocked' : 'open';
  }

  /** Глубина в цепочке темы: сколько улучшений надо взять раньше. */
  function depth(u: Up): number {
    let d = 0;
    for (let r = info.get(u)?.requires; r && d < 8; r = info.get(r)?.requires) d += 1;
    return d;
  }

  /** Что показано: обзор (темы и сочетания), одна тема с её цепочками или общие улучшения. */
  type Focus = Theme | 'base' | null;
  let focus = $state<Focus>(null);
  const ROWH = 135;
  const COLW = 250;
  /** Минимальные расстояния в обзоре: сочетание не ложится на тему (с подписью) и на другое сочетание. */
  const HUB_GAP = 165;
  const PLATE_GAP = 210;
  const COMBO_GAP = 200;
  /** Сочетание лежит рядом с прямой между своими двумя темами: не дальше этого от неё. */
  const COMBO_BAND = 270;

  const base = $derived(all.filter((i) => !i.combo && !i.themes.length));
  /** Узлы, показанные при текущем фокусе. */
  const shown = $derived.by(() => {
    if (focus === null) return all.filter((i) => i.combo);
    if (focus === 'base') return base;
    const th = focus;
    return all.filter((i) => (!i.combo && i.themes.includes(th)) || i.combo?.includes(th));
  });
  const shownHubs = $derived<(Theme | 'base')[]>(focus === null ? [...THEMES, 'base'] : [focus]);

  /** Раскладка. Обзор: темы на местах, сочетания между ними, разведённые друг от друга.
   *  Тема: слева она сама, вправо идут цепочки улучшений (каждое следующее правее
   *  предыдущего, ветки в своих строках), в конце — сочетания с её участием. Связь идёт
   *  от того, что нужно взять раньше (или от самой темы). Все точки сдвигаются так, чтобы
   *  поле начиналось у нуля и вмещало подписи. */
  const layout = $derived.by(() => {
    const raw = new Map<string, Pt>();
    const hubs = new Map<string, Pt>();
    const edges: Edge[] = [];
    let colHead: Pt | null = null;
    let colRule: { x: number; y1: number; y2: number } | null = null;
    if (focus === null) {
      for (const th of THEMES) hubs.set(th, HUBS[th]);
      hubs.set('base', BASE);
      const combos = all.filter((i) => i.combo);
      const pts = combos.map((i) => {
        const [x, y] = i.combo!;
        return { x: (HUBS[x].x + HUBS[y].x) / 2, y: (HUBS[x].y + HUBS[y].y) / 2 };
      });
      // Подпись темы висит рядом с кругом (у нижних тем над ним): от неё сочетания тоже отодвигаются.
      const hubPts = [
        ...[...hubs.values()].map((h) => ({ ...h, gap: HUB_GAP })),
        ...THEMES.map((th) => ({ x: HUBS[th].x, y: HUBS[th].y + (HUBS[th].y > HUBS.slow.y ? -150 : 150), gap: PLATE_GAP })),
      ];
      const toLink = (pt: Pt, A: Pt, B: Pt) => {
        const dx = B.x - A.x;
        const dy = B.y - A.y;
        const t = Math.min(0.78, Math.max(0.22, ((pt.x - A.x) * dx + (pt.y - A.y) * dy) / (dx * dx + dy * dy)));
        const cx = A.x + dx * t;
        const cy = A.y + dy * t;
        const d = Math.hypot(pt.x - cx, pt.y - cy);
        const k = d > COMBO_BAND ? COMBO_BAND / d : 1;
        pt.x = cx + (pt.x - cx) * k;
        pt.y = cy + (pt.y - cy) * k;
      };
      for (let it = 0; it < 160; it++) {
        for (let a = 0; a < pts.length; a++) {
          for (const h of hubPts) {
            const d = Math.hypot(pts[a].x - h.x, pts[a].y - h.y);
            if (d < h.gap) {
              const [ux, uy] = d > 1 ? [(pts[a].x - h.x) / d, (pts[a].y - h.y) / d] : [0, -1];
              pts[a].x += ux * (h.gap - d);
              pts[a].y += uy * (h.gap - d);
            }
          }
          for (let b = a + 1; b < pts.length; b++) {
            const d = Math.hypot(pts[a].x - pts[b].x, pts[a].y - pts[b].y);
            if (d < COMBO_GAP) {
              const [ux, uy] = d > 1 ? [(pts[a].x - pts[b].x) / d, (pts[a].y - pts[b].y) / d] : [1, 0];
              const m = (COMBO_GAP - d) / 2;
              pts[a].x += ux * m;
              pts[a].y += uy * m;
              pts[b].x -= ux * m;
              pts[b].y -= uy * m;
            }
          }
        }
        pts.forEach((pt, n) => toLink(pt, HUBS[combos[n].combo![0]], HUBS[combos[n].combo![1]]));
      }
      combos.forEach((i, n) => {
        const [x, y] = i.combo!;
        raw.set(i.id, pts[n]);
        edges.push({ a: HUBS[x], b: pts[n], theme: x, ends: [`hub:${x}`, i.id], up: i.id });
        edges.push({ a: pts[n], b: HUBS[y], theme: y, ends: [`hub:${y}`, i.id], up: i.id });
      });
    } else if (focus === 'base') {
      const hub = { x: 0, y: 0 };
      hubs.set('base', hub);
      base.forEach((i, n) => {
        const p = { x: (n - (base.length - 1) / 2) * 230, y: 230 };
        raw.set(i.id, p);
        edges.push({ a: hub, b: p, theme: null, ends: ['hub:base', i.id], up: i.id });
      });
    } else {
      const th = focus;
      const set = all.filter((i) => !i.combo && i.themes.includes(th));
      const ids = new Set(set.map((i) => i.id));
      const kids = new Map<string, UpgradeInfo[]>();
      const roots: UpgradeInfo[] = [];
      for (const i of set) {
        if (i.requires && ids.has(i.requires)) kids.set(i.requires, [...(kids.get(i.requires) ?? []), i]);
        else roots.push(i);
      }
      let row = 0;
      let maxCol = 1;
      const rows = new Map<string, number>();
      const walk = (i: UpgradeInfo, col: number) => {
        maxCol = Math.max(maxCol, col);
        const ks = kids.get(i.id) ?? [];
        if (!ks.length) rows.set(i.id, row++);
        else {
          ks.forEach((c) => walk(c, col + 1));
          rows.set(i.id, (rows.get(ks[0].id)! + rows.get(ks[ks.length - 1].id)!) / 2);
        }
        raw.set(i.id, { x: col * COLW, y: 0 });
      };
      roots.forEach((r) => walk(r, 1));
      for (const [id, r] of rows) raw.get(id)!.y = r * ROWH;
      const hub = { x: 0, y: (Math.max(row, 1) - 1) * ROWH * 0.5 };
      hubs.set(th, hub);
      for (const i of set) {
        const from = i.requires && raw.has(i.requires) ? raw.get(i.requires)! : hub;
        edges.push({ a: from, b: raw.get(i.id)!, theme: th, ends: [i.requires ?? `hub:${th}`, i.id], up: i.id });
      }
      const cs = all.filter((i) => i.combo?.includes(th));
      cs.forEach((i, n) => raw.set(i.id, { x: (maxCol + 1) * COLW, y: hub.y + (n - (cs.length - 1) / 2) * (ROWH + 80) }));
      if (cs.length) {
        const ys = cs.map((i) => raw.get(i.id)!.y);
        const cx = (maxCol + 1) * COLW;
        colHead = { x: cx, y: Math.min(...ys) - 110 };
        colRule = { x: cx - COLW / 2 - 10, y1: Math.min(...ys, hub.y) - 90, y2: Math.max(...ys, hub.y) + 110 };
      }
    }
    const pts = [...raw.values(), ...hubs.values(), ...(colHead ? [colHead] : []), ...(colRule ? [{ x: colRule.x, y: colRule.y1 }, { x: colRule.x, y: colRule.y2 }] : [])];
    const minX = Math.min(...pts.map((p) => p.x));
    const minY = Math.min(...pts.map((p) => p.y));
    const maxX = Math.max(...pts.map((p) => p.x));
    const maxY = Math.max(...pts.map((p) => p.y));
    const ML = 150;
    const MT = 130;
    const sh = (p: Pt): Pt => ({ x: p.x - minX + ML, y: p.y - minY + MT });
    const pos = new Map<string, Pt>([...raw].map(([id, p]) => [id, sh(p)]));
    const hubAt = new Map<string, Pt>([...hubs].map(([id, p]) => [id, sh(p)]));
    return {
      pos,
      hubs: hubAt,
      colHead: colHead ? sh(colHead) : null,
      colRule: colRule ? { x: sh({ x: colRule.x, y: 0 }).x, y1: sh({ x: 0, y: colRule.y1 }).y, y2: sh({ x: 0, y: colRule.y2 }).y } : null,
      edges: edges.map((e) => ({ ...e, a: sh(e.a), b: sh(e.b) })),
      w: maxX - minX + ML * 2,
      h: maxY - minY + MT + 190,
    };
  });

  /** Сколько в теме взято рангов, сколько всего и сколько улучшений можно взять сейчас. */
  const stats = $derived.by(() => {
    const m = new Map<string, { taken: number; max: number; ready: number }>();
    const row = (k: string) => {
      let s = m.get(k);
      if (!s) m.set(k, (s = { taken: 0, max: 0, ready: 0 }));
      return s;
    };
    for (const i of all) {
      const ready = status(i).take ? 1 : 0;
      if (i.combo) {
        for (const th of i.combo) row(th).ready += ready;
        continue;
      }
      for (const k of i.themes.length ? i.themes : ['base']) {
        const s = row(k);
        if (hasAbility(i)) s.max += i.maxRank;
        s.taken += rankOf(i.id);
        s.ready += ready;
      }
    }
    return m;
  });
  const readyAll = $derived(all.filter((i) => status(i).take).length);

  /** Способность, которой не хватает карте для улучшений темы (пока у темы нечего брать). */
  const missingAbility = (th: Theme): Action | null => all.find((x) => !x.combo && x.themes.includes(th) && x.ability && !hasAbility(x))?.ability ?? null;

  function setFocus(next: Focus) {
    focus = next;
    popFor = null;
    touched = false;
  }
  /** Показать ветку, где лежит улучшение (когда на него указал список взятого). */
  function focusFor(i: UpgradeInfo) {
    if (shown.some((x) => x.id === i.id)) return;
    setFocus(i.combo ? null : (i.themes[0] ?? 'base'));
  }

  /** Выбран узел (рамка и клавиатура); панель справа показывает его или тот, на который наведён курсор. */
  let picked = $state<Up | null>(null);
  let hoverId = $state<Up | null>(null);
  /** Показать только то, что можно взять сейчас: остальные узлы тускнеют. */
  let onlyReady = $state(false);
  let legendOpen = $state(true);
  let hoverAbility = $state<Action | null>(null);
  const selected = $derived(picked && info.has(picked) ? (info.get(picked) ?? null) : null);
  const selStatus = $derived(selected ? status(selected) : null);
  const detail = $derived(info.get(hoverId ?? picked ?? ('' as Up)) ?? null);
  const detailStatus = $derived(detail ? status(detail) : null);
  const detailNa = $derived(!!detail && unavailable(detail));
  /** Окно рядом с узлом: открывается кликом, в нём описание и кнопка «Взять». */
  let popFor = $state<Up | null>(null);
  const popInfo = $derived(popFor ? (info.get(popFor) ?? null) : null);
  const popSt = $derived(popInfo ? status(popInfo) : null);
  /** Подсвеченный узел: под курсором или выбранный. У сочетания подсвечиваются две его темы. */
  const emph = $derived(hoverId ? (info.get(hoverId) ?? null) : selected);
  const emphThemes = $derived(emph?.combo ?? null);
  /** С какими темами у темы есть сочетания. */
  const partnersOf = (th: Theme): Theme[] => [...new Set(all.filter((i) => i.combo?.includes(th)).map((i) => i.combo!.find((x) => x !== th)!))];

  /** Эффект «взято»: узел вспыхивает, линия к нему прорисовывается заново. */
  let fresh = $state<Up | null>(null);

  /** Есть ли чем платить за улучшение: очки карты или свободные очки отряда. */
  const canSpend = $derived(!!f?.points || !!game.freePoints);

  /** Линия с лёгким изгибом: пучок линий из одной темы расходится веером, а не лежит одной прямой поверх узлов. */
  function curve(e: Edge): string {
    const dx = e.b.x - e.a.x;
    const dy = e.b.y - e.a.y;
    const len = Math.hypot(dx, dy) || 1;
    const s = (e.a.x < e.b.x ? 1 : -1) * 0.1 * len;
    const cx = (e.a.x + e.b.x) / 2 - (dy / len) * s;
    const cy = (e.a.y + e.b.y) / 2 + (dx / len) * s;
    return `M${e.a.x} ${e.a.y}Q${cx} ${cy} ${e.b.x} ${e.b.y}`;
  }

  /** Линия светится, если улучшение на её конце взято или его можно взять сейчас. */
  function edgeClass(e: Edge) {
    const i = info.get(e.up);
    if (!i) return '';
    const st = status(i);
    const open = i.combo?.every(themeDone) ? 'open' : '';
    const lit = st.rank > 0 ? 'taken' : st.take ? 'ready' : open || (nodeState(i) === 'open' ? 'reach' : '');
    const onEmph = !!emph && e.ends.includes(emph.id);
    const quiet = focus === null && !lit && !onEmph ? 'quiet' : '';
    return `${lit} ${onEmph ? 'sel' : ''} ${fresh === e.up ? 'fresh' : ''} ${quiet}`;
  }

  /** Сборка: что уже взято по порядку первого взятия, и сколько всего можно собрать. */
  const taken = $derived([...new Set(ups)].map((u) => ({ u, rank: rankOf(u) })));
  const totalRanks = $derived(all.filter(reachable).reduce((n, i) => n + i.maxRank, 0));

  let prevRanks: Record<string, number> | null = null;
  let prevSlot = -1;
  let freshTimer: ReturnType<typeof setTimeout> | undefined;
  $effect(() => {
    const cur: Record<string, number> = {};
    for (const i of all) cur[i.id] = rankOf(i.id);
    const sl = slot;
    if (prevRanks && prevSlot === sl) {
      for (const i of all) {
        if (cur[i.id] > (prevRanks[i.id] ?? 0)) {
          fresh = i.id;
          clearTimeout(freshTimer);
          freshTimer = setTimeout(() => (fresh = null), 1500);
        }
      }
    }
    prevRanks = cur;
    prevSlot = sl;
    return () => clearTimeout(freshTimer);
  });

  // ── Масштаб и сдвиг поля ──
  let vw = $state(0);
  let vh = $state(0);
  let k = $state(1);
  let tx = $state(0);
  let ty = $state(0);
  let touched = $state(false);
  let viewport = $state<HTMLElement | null>(null);
  const fitK = $derived(vw && vh ? Math.min(vw / layout.w, vh / layout.h, 1.15) : 1);
  const K_MAX = 2.4;

  $effect(() => {
    if (!touched && vw && vh) {
      k = fitK;
      tx = (vw - layout.w * k) / 2;
      ty = (vh - layout.h * k) / 2;
    }
  });

  function zoomAt(cx: number, cy: number, factor: number) {
    const nk = Math.min(K_MAX, Math.max(fitK * 0.7, k * factor));
    const r = nk / k;
    tx = cx - (cx - tx) * r;
    ty = cy - (cy - ty) * r;
    k = nk;
    touched = true;
  }
  const zoomBy = (factor: number) => zoomAt(vw / 2, vh / 2, factor);
  function refit() {
    touched = false;
  }

  /** Колесо с Ctrl (и щипок на трекпаде) — масштаб; обычное колесо листает страницу. */
  function wheelzoom(node: HTMLElement) {
    const on = (e: WheelEvent) => {
      if (!e.ctrlKey && !e.metaKey) return;
      e.preventDefault();
      const r = node.getBoundingClientRect();
      zoomAt(e.clientX - r.left, e.clientY - r.top, Math.exp(-e.deltaY * 0.0025));
    };
    node.addEventListener('wheel', on, { passive: false });
    return { destroy: () => node.removeEventListener('wheel', on) };
  }

  let moved = false;
  const pointers = new Map<number, Pt>();
  let dragFrom: { x: number; y: number; tx: number; ty: number } | null = null;

  function pdown(e: PointerEvent) {
    if ((e.target as HTMLElement).closest('.gn,.hub,.zoombar,.backbtn,.pop')) return;
    moved = false;
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    pointers.set(e.pointerId, { x: e.clientX, y: e.clientY });
    dragFrom = pointers.size === 1 ? { x: e.clientX, y: e.clientY, tx, ty } : null;
  }
  function pmove(e: PointerEvent) {
    const was = pointers.get(e.pointerId);
    if (!was) return;
    const now = { x: e.clientX, y: e.clientY };
    if (pointers.size === 2) {
      const other = [...pointers.entries()].find(([id]) => id !== e.pointerId)![1];
      const d0 = Math.hypot(was.x - other.x, was.y - other.y);
      const d1 = Math.hypot(now.x - other.x, now.y - other.y);
      const r = viewport!.getBoundingClientRect();
      if (d0 > 0) zoomAt((now.x + other.x) / 2 - r.left, (now.y + other.y) / 2 - r.top, d1 / d0);
    } else if (dragFrom) {
      if (Math.hypot(now.x - dragFrom.x, now.y - dragFrom.y) > 4) moved = true;
      tx = dragFrom.tx + (now.x - dragFrom.x);
      ty = dragFrom.ty + (now.y - dragFrom.y);
      touched = true;
    }
    pointers.set(e.pointerId, now);
  }
  function pup(e: PointerEvent) {
    const wasDrag = dragFrom !== null;
    pointers.delete(e.pointerId);
    dragFrom = null;
    // Касание пустого места закрывает карточку; перетаскивание — нет.
    if (wasDrag && !moved && !(e.target as HTMLElement).closest('.gn,.hub,.zoombar,.backbtn,.pop')) (picked = null), (popFor = null);
  }

  // ── Клавиатура ──
  const els = new Map<string, HTMLElement>();
  function reg(node: HTMLElement, id: string) {
    els.set(id, node);
    return { destroy: () => els.delete(id) };
  }

  /** Сдвинуть поле так, чтобы точка была на виду. */
  function reveal(p: Pt) {
    const m = 70;
    const sx = tx + p.x * k;
    const sy = ty + p.y * k;
    if (sx < m) tx += m - sx;
    if (sx > vw - m) tx -= sx - (vw - m);
    if (sy < m) ty += m - sy;
    if (sy > vh - m) ty -= sy - (vh - m);
  }

  const ARROWS: Record<string, [number, number]> = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] };

  function onkey(e: KeyboardEvent) {
    if (e.key === 'Escape' && popFor) return void (e.preventDefault(), (popFor = null));
    if (e.key === 'Escape' && picked) return void (e.preventDefault(), (picked = null));
    if (e.key === 'Escape' && focus !== null) return void (e.preventDefault(), setFocus(null));
    if (e.key === '+' || e.key === '=') return void (e.preventDefault(), zoomBy(1.2));
    if (e.key === '-') return void (e.preventDefault(), zoomBy(1 / 1.2));
    if (e.key === '0') return void (e.preventDefault(), refit());
    if (e.key === 'n' || e.key === 'N') return void (e.preventDefault(), nextReady());
    const id = (document.activeElement as HTMLElement | null)?.dataset?.id as Up | undefined;
    if (!id) return;
    if (e.key === 'Enter' && selected?.id === id && selStatus?.take) {
      e.preventDefault();
      take(id, selStatus.take);
      return;
    }
    const dir = ARROWS[e.key];
    const cur = layout.pos.get(id);
    if (!dir || !cur) return;
    e.preventDefault();
    let best: string | null = null;
    let bestScore = Infinity;
    for (const [uid, p] of layout.pos) {
      if (uid === id || (info.get(uid as Up) && unavailable(info.get(uid as Up)!))) continue;
      const dx = p.x - cur.x;
      const dy = p.y - cur.y;
      const along = dx * dir[0] + dy * dir[1];
      if (along <= 0) continue;
      const score = Math.hypot(dx, dy) + Math.abs(dx * dir[1] - dy * dir[0]) * 1.5;
      if (score < bestScore) (bestScore = score), (best = uid);
    }
    if (!best) return;
    reveal(layout.pos.get(best)!);
    els.get(best)?.focus({ preventScroll: true });
    picked = best as Up;
  }

  function take(u: Up, how: 'offer' | 'free' | 'point') {
    popFor = null;
    if (how === 'point') void ontake(slot, u);
    else if (how === 'free') void onfree(slot, u);
    else void onpick(slot, (f?.menu ?? []).indexOf(u));
  }

  const pct = (p: Pt) => `left:${p.x}px;top:${p.y}px`;

  /** Выбрать улучшение; если его нет на показанном поле, открыть нужную ветку. */
  const POP_W = 300;
  let popH = $state(0);
  /** Положение окна: справа от узла, а у правого края — слева; стрелка к кругу. */
  const popBox = $derived.by(() => {
    const pt = popFor ? layout.pos.get(popFor) : null;
    if (!pt || !vw) return null;
    const sx = tx + pt.x * k;
    const sy = ty + pt.y * k;
    const r = 31 * k + 16;
    const right = sx + r + POP_W + 12 < vw || sx < vw / 2;
    const x = right ? sx + r : sx - r - POP_W;
    const h = popH || 300;
    const y = Math.min(Math.max(sy - 56, 8), Math.max(8, vh - h - 8));
    return { x, y, right, ay: Math.min(Math.max(sy - y, 24), h - 24) };
  });

  /** Выбрать улучшение и открыть окно у него (повторный клик по тому же закрывает). */
  function openPop(u: Up, toggle = false) {
    const i = info.get(u);
    if (i) focusFor(i);
    picked = u;
    popFor = toggle && popFor === u ? null : u;
  }

  /** Перейти к указанному улучшению (ссылка в условиях) и открыть окно у него. */
  function goTo(u: Up) {
    const i = info.get(u);
    if (!i) return;
    const sameView = shown.some((x) => x.id === u);
    openPop(u);
    if (sameView) {
      const pt = layout.pos.get(u);
      if (pt) reveal(pt);
    }
  }

  /** Перейти к следующему улучшению, которое можно взять сейчас (по кругу). */
  function nextReady() {
    const list = all.filter((i) => status(i).take);
    if (!list.length) return;
    const at = list.findIndex((i) => i.id === picked);
    const i = list[(at + 1) % list.length];
    const sameView = shown.some((x) => x.id === i.id);
    openPop(i.id);
    if (sameView) {
      const pt = layout.pos.get(i.id);
      if (pt) reveal(pt);
    }
  }
</script>

<svg width="0" height="0" class="sprite" aria-hidden="true" focusable="false">
  <defs>
    <symbol id="up-shot" viewBox="0 0 24 24"><path d="M3 12h15M13 6l6 6-6 6" /></symbol>
    <symbol id="up-area" viewBox="0 0 24 24"><circle cx="12" cy="12" r="3" /><path d="M12 3v4M12 17v4M3 12h4M17 12h4M5.6 5.6l2.8 2.8M15.6 15.6l2.8 2.8M18.4 5.6l-2.8 2.8M8.4 15.6l-2.8 2.8" /></symbol>
    <symbol id="up-dash" viewBox="0 0 24 24"><path d="M4 6l6 6-6 6M12 6l6 6-6 6" /></symbol>
    <symbol id="up-dash2" viewBox="0 0 24 24"><path d="M3 5l5 5-5 5M10 5l5 5-5 5M3 14l5 5M10 14l5 5M17 9l4 3-4 3" /></symbol>
    <symbol id="up-run" viewBox="0 0 24 24"><path d="M2 8h9M4 12h8M2 16h9M15 5l6 7-6 7" /></symbol>
    <symbol id="up-slow" viewBox="0 0 24 24"><path d="M12 3v18M4.2 7.5l15.6 9M4.2 16.5l15.6-9M9 4l3 2 3-2M9 20l3-2 3 2" /></symbol>
    <symbol id="up-slowwide" viewBox="0 0 24 24"><path d="M12 6v12M6.8 9l10.4 6M6.8 15l10.4-6" /><circle cx="12" cy="12" r="10" stroke-dasharray="2 3" /></symbol>
    <symbol id="up-throwslow" viewBox="0 0 24 24"><path d="M3 20c2-9 8-14 15-14M15 3l3 3-3 3M19 11v9M15.5 13l7 5M15.5 18l7-5" /></symbol>
    <symbol id="up-glass" viewBox="0 0 24 24"><path d="M6 3h12M6 21h12M7 3c0 6 10 6 10 9s-10 3-10 9M17 3c0 6-10 6-10 9s10 3 10 9" /></symbol>
    <symbol id="up-shield" viewBox="0 0 24 24"><path d="M12 3l7 3v6c0 4.5-3 7.5-7 9-4-1.5-7-4.5-7-9V6z" /></symbol>
    <symbol id="up-shieldplus" viewBox="0 0 24 24"><path d="M12 3l7 3v6c0 4.5-3 7.5-7 9-4-1.5-7-4.5-7-9V6zM12 8.5v7M8.5 12h7" /></symbol>
    <symbol id="up-armor" viewBox="0 0 24 24"><path d="M8 4L3 8l2 4 2-1v9h10v-9l2 1 2-4-5-4c-1 2-2 2.5-4 2.5S9 6 8 4z" /></symbol>
    <symbol id="up-stand" viewBox="0 0 24 24"><path d="M5 20h14M8 20v-8l4-6 4 6v8M10 14h4" /></symbol>
    <symbol id="up-hit" viewBox="0 0 24 24"><path d="M5 19L17 7M14 5h5v5M5 19l2-4M5 19l4-2" /></symbol>
    <symbol id="up-heart" viewBox="0 0 24 24"><path d="M12 20s-8-5-8-11a4.5 4.5 0 018-2.5A4.5 4.5 0 0120 9c0 6-8 11-8 11z" /></symbol>
    <symbol id="up-reach" viewBox="0 0 24 24"><circle cx="12" cy="12" r="2" /><circle cx="12" cy="12" r="6" /><circle cx="12" cy="12" r="10" stroke-dasharray="2 3" /></symbol>
    <symbol id="up-pierce" viewBox="0 0 24 24"><path d="M2 12h20M7 6v12M13 6v12" /></symbol>
    <symbol id="up-knock" viewBox="0 0 24 24"><path d="M4 12h9M9 7l-5 5 5 5M16 8l4 4-4 4" /></symbol>
    <symbol id="up-wave" viewBox="0 0 24 24"><path d="M2 9c3-4 5 4 8 0s5 4 8 0M2 15c3-4 5 4 8 0s5 4 8 0M20 4v3M22 6h-4" /></symbol>
    <symbol id="up-trail" viewBox="0 0 24 24"><path d="M4 20l4-4M10 14l3-3M15 9l5-5M15 4h5v5M3 8v3M1.5 9.5h3" /></symbol>
    <symbol id="up-snowshot" viewBox="0 0 24 24"><path d="M2 12h11M9 8l4 4-4 4M19 5v14M15.5 7.5l7 9M15.5 16.5l7-9" /></symbol>
    <symbol id="up-blast" viewBox="0 0 24 24"><circle cx="12" cy="13" r="5" /><path d="M12 3v3M4 5l2 2M20 5l-2 2M3 13h2M19 13h2" /></symbol>
    <symbol id="up-boom" viewBox="0 0 24 24"><path d="M12 2l2 6 6-2-4 5 5 4h-6v6l-3-5-3 5v-6H3l5-4-4-5 6 2z" /></symbol>
    <symbol id="up-far" viewBox="0 0 24 24"><path d="M3 20L20 4M20 4h-6M20 4v6M3 20h4" /></symbol>
    <symbol id="up-bolt" viewBox="0 0 24 24"><path d="M13 2L5 14h6l-1 8 8-12h-6z" /></symbol>
    <symbol id="up-cross" viewBox="0 0 24 24"><path d="M9 3h6v6h6v6h-6v6H9v-6H3V9h6z" /></symbol>
    <symbol id="up-crosswide" viewBox="0 0 24 24"><path d="M12 8v8M8 12h8" /><circle cx="12" cy="12" r="10" stroke-dasharray="2 3" /></symbol>
    <symbol id="up-heartpulse" viewBox="0 0 24 24"><path d="M12 20s-8-5-8-11a4.5 4.5 0 018-2.5A4.5 4.5 0 0120 9c0 6-8 11-8 11zM8 12h2l1-2 2 4 1-2h2" /></symbol>
    <symbol id="up-house" viewBox="0 0 24 24"><path d="M4 11l8-7 8 7M6 10v9h12v-9M12 12v5M9.5 14.5h5" /></symbol>
    <symbol id="up-volley" viewBox="0 0 24 24"><path d="M2 6h12M2 12h14M2 18h12M12 3l4 3-4 3M14 9l4 3-4 3M12 15l4 3-4 3" /></symbol>
    <symbol id="up-pull" viewBox="0 0 24 24"><path d="M21 12h-9M16 7l-5 5 5 5M5 6l3 6-3 6" /></symbol>
    <symbol id="up-down" viewBox="0 0 24 24"><path d="M12 4v13M6 11l6 6 6-6M5 21h14" /></symbol>
    <symbol id="up-shieldwide" viewBox="0 0 24 24"><path d="M12 7l4 1.5V12c0 2.5-1.8 4.2-4 5-2.2-.8-4-2.5-4-5V8.5z" /><circle cx="12" cy="12" r="10" stroke-dasharray="2 3" /></symbol>
    <symbol id="up-mirror" viewBox="0 0 24 24"><path d="M20 12H8M13 7l-5 5 5 5M4 5v14" /></symbol>
    <symbol id="up-ban" viewBox="0 0 24 24"><circle cx="12" cy="12" r="8" /><path d="M6.3 6.3l11.4 11.4" /></symbol>
    <symbol id="up-lock" viewBox="0 0 24 24"><rect x="5" y="11" width="14" height="9" rx="2" /><path d="M8 11V8a4 4 0 018 0v3" /></symbol>
  </defs>
</svg>

{#snippet pips(rank: number, max: number)}
  <span class="pips" aria-label={`${rank}/${max}`}>
    {#each Array.from({ length: max }, (_, n) => n) as n (n)}<i class:full={n < rank}></i>{/each}
  </span>
{/snippet}

{#snippet glyph(id: string)}
  <svg class="gl" aria-hidden="true"><use href="#up-{id}" /></svg>
{/snippet}

{#snippet node(i: UpgradeInfo)}
  {@const st = nodeState(i)}
  {@const p = layout.pos.get(i.id)}
  {@const th = i.combo ? null : (i.themes[0] ?? null)}
  {#if p}
    <button
      type="button"
      use:reg={i.id}
      data-id={i.id}
      class="gn {st} {th ? `t-${th}` : ''}"
      class:off={st === 'open' || st === 'blocked' || st === 'unavailable'}
      aria-disabled={st === 'open' || st === 'blocked' || st === 'unavailable'}
      class:combo={!!i.combo}
      class:base={!i.combo && !th}
      class:sel={selected?.id === i.id}
      class:na={st === 'unavailable'}
      tabindex={st === 'unavailable' ? -1 : undefined}
      class:dim={hoverAbility !== null && i.ability !== hoverAbility}
      class:faded={onlyReady && st !== 'ready' && selected?.id !== i.id}
      class:fresh={fresh === i.id}
      style={pct(p) + (i.combo ? `;--c1:var(--tc-${i.combo[0]});--c2:var(--tc-${i.combo[1]})` : '')}
      aria-pressed={selected?.id === i.id}
      aria-label={$t(nameKey(i.id))}
      title={st === 'open' || st === 'blocked' || st === 'unavailable' ? status(i).why : $t(textKey(i.id))}
      onfocus={() => st !== 'unavailable' && (picked = i.id)}
      onmousedown={(e) => st === 'unavailable' && e.preventDefault()}
      onclick={() => st !== 'unavailable' && openPop(i.id, true)}
      onmouseenter={() => (hoverId = i.id)}
      onmouseleave={() => (hoverId = null)}
    >
      <span class="orb">{@render glyph(GLYPH[i.id])}{#if st === 'blocked'}<span class="lockmark">{@render glyph('lock')}</span>{:else if st === 'unavailable'}<span class="lockmark na">{@render glyph('ban')}</span>{/if}</span>
      <span class="cap">
        <span class="nm">{$t(nameKey(i.id))}</span>
        {#if i.combo && focus && focus !== 'base'}<small class="partner">+ {$t(themeKey(i.combo.find((x) => x !== focus) ?? focus))}</small>{/if}
        {@render pips(rankOf(i.id), i.maxRank)}
      </span>
    </button>
  {/if}
{/snippet}

{#snippet listrow(i: UpgradeInfo)}
  {@const st = nodeState(i)}
  {@const s2 = status(i)}
  <li class="lrow {st}" class:absent={st === 'unavailable'}>
    <span class="orb">{@render glyph(GLYPH[i.id])}</span>
    <span class="ltext">
      <b>{$t(nameKey(i.id))}</b>
      <small>{s2.take ? $t(textKey(i.id)) : s2.why}</small>
    </span>
    {#if s2.take}
      <button type="button" class="take" disabled={busy} onclick={() => take(i.id, s2.take!)}>{$t('defenceUpgradesTake')}</button>
    {:else if s2.rank < i.maxRank}
      <button type="button" class="take" disabled title={s2.why}>{$t('defenceUpgradesTake')}</button>
    {:else}
      {@render pips(s2.rank, i.maxRank)}
    {/if}
  </li>
{/snippet}

{#snippet detailbody(d: UpgradeInfo, ds: Status, na: boolean)}
    <header>
      <span class="orb" class:combo={!!d.combo}>{@render glyph(GLYPH[d.id])}</span>
      <div>
        <h4>{$t(nameKey(d.id))}</h4>
        <p class="rankline">{$t('defenceTreeRank').replace('{n}', String(ds.rank)).replace('{max}', String(d.maxRank))} {@render pips(ds.rank, d.maxRank)}</p>
      </div>
    </header>
    <p class="text">{$t(textKey(d.id))}</p>
    {#if ds.rank < d.maxRank && effectText(d, ds.rank)}
      <p class="effect">{effectText(d, ds.rank)}</p>
    {/if}
    <p class="chips">
      {#if d.ability}<span class="chip ab">{$t('defenceTreeAbility').replace('{name}', $t(actionKey(d.ability)))}</span>{/if}
      {#each d.combo ?? d.themes as th (th)}
        <span class="chip t-{th}">{$t(themeKey(th))} · {Math.min(themeLevel(th), THEME_NEED)}/{THEME_NEED}</span>
      {/each}
    </p>
    {#if f && (f.menu ?? []).includes(d.id)}
      <button type="button" class="link" disabled={busy || removeLeft === 0} onclick={() => onremove(slot, (f.menu ?? []).indexOf(d.id))}>
        {$t('defenceRemove')} · {$t('defenceRemoveLeft').replace('{n}', String(removeLeft))}
      </button>
    {/if}
    {#if !na}
    <button
      type="button"
      class="take wide"
      disabled={busy || !ds.take}
      title={ds.take ? '' : ds.why}
      onclick={() => ds.take && take(d.id, ds.take)}
    >
      {ds.take === 'free' ? $t('defenceGuideFreeTake') : $t('defenceUpgradesTake')}
    </button>
    {/if}
    {#if na}
      <p class="why na"><b>{$t('defenceTreeUnavailable')}.</b> {ds.why}</p>
    {:else if !ds.take}
      {#if ds.rank >= d.maxRank}
        <p class="why">{ds.why}</p>
      {:else}
        <ul class="reqs">
          {#each reqs(d) as r, n (n)}
            <li class:ok={r.ok}><i aria-hidden="true">{r.ok ? '✓' : '○'}</i>{#if r.go && !r.ok}<button type="button" class="reqgo" onclick={() => goTo(r.go!)}>{r.text}</button>{:else}{r.text}{/if}</li>
          {/each}
        </ul>
      {/if}
    {/if}
{/snippet}

{#if f}
  <section class="head">
    {#if game.squad.length > 1}
      <div class="squadtabs" role="tablist" style="grid-template-columns: repeat({game.squad.length}, minmax(0, 1fr))">
        {#each game.squad as c, s (s)}
          <button type="button" role="tab" class="squadtab" class:on={slot === s} aria-selected={slot === s} onclick={() => ((slot = s), (picked = null))}>
            {#if squadCards[s]?.artUrl}<img src={squadCards[s].artUrl} alt="" />{/if}
            <span><b>{cardTitle(squadCards[s], $lang)}</b><small>{$t('defenceLevel').replace('{n}', String(c.card.level))}</small></span>
            {#if c.points > 0}<em class="pts">{c.points}</em>{/if}
          </button>
        {/each}
      </div>
    {:else}
      <div class="who">
        {#if squadCards[slot]?.artUrl}<img src={squadCards[slot].artUrl} alt="" />{/if}
        <div>
          <h3>{cardTitle(squadCards[slot], $lang)}</h3>
          <small>{$t('defenceLevel').replace('{n}', String(f.card.level))}</small>
        </div>
      </div>
    {/if}
    <div class="badges">
      <span class="badge" class:lit={f.points > 0}>{$t('defenceTreePoints').replace('{n}', String(f.points))}</span>
      {#if game.freePoints}<span class="badge free">{$t('defenceTreeFreeBadge')}: {game.freePoints}</span>{/if}
      <span class="badge">{$t('defenceTreeProgress').replace('{n}', String(ups.length)).replace('{max}', String(totalRanks))}</span>
    </div>
  </section>

  <div class="abilities">
    {#each f.actions as a, n (n)}
      <span
        class="ability"
        class:on={selected?.ability === a}
        role="presentation"
        onmouseenter={() => (hoverAbility = a)}
        onmouseleave={() => (hoverAbility = null)}
      ><kbd>{n + 1}</kbd>{$t(actionKey(a))}</span>
    {/each}
  </div>

  {#if offer.length}
    <section class="choice">
      <header>
        <h4>{$t('defenceUpgradesPick')}</h4>
        <button
          type="button"
          class="link"
          disabled={busy || game.dust < morePrice}
          title={game.dust < morePrice ? $t('defenceTreeNeedDust').replace('{n}', String(morePrice)) : ''}
          onclick={() => onmore(slot)}
        >
          {$t('defenceMore').replace('{n}', String(morePrice))}
        </button>
      </header>
      <div class="offers">
        {#each offer as u, idx (u)}
          {@const i = info.get(u)}
          {#if i}
            {@const r = rankOf(u)}
            <article
              class="offercard {!i.combo && i.themes[0] ? `t-${i.themes[0]}` : ''}"
              class:combo={!!i.combo}
              onmouseenter={() => (picked = u)}
              onfocusin={() => (picked = u)}
            >
              <span class="tag">{i.combo ? $t('defenceUpgradesCombo') : r ? $t('defenceUpgradesRank').replace('{from}', String(r)).replace('{to}', String(r + 1)) : $t('defenceUpgradesRankNew')}</span>
              <div class="orb big">{@render glyph(GLYPH[u])}</div>
              <h5>{$t(nameKey(u))}</h5>
              <p>{$t(textKey(u))}</p>
              {#if effectText(i, r)}<p class="effect">{effectText(i, r)}</p>{/if}
              {@render pips(r, i.maxRank)}
              <button type="button" class="take" disabled={busy} onclick={() => onpick(slot, idx)}>{$t('defenceUpgradesTake')}</button>
              <button type="button" class="link" disabled={busy || removeLeft === 0} onclick={() => onremove(slot, idx)}>{$t('defenceRemove')}</button>
            </article>
          {/if}
        {/each}
      </div>
      {#if game.freePoints}<p class="hint">{$t('defenceUpgradesFree').replace('{n}', String(game.freePoints))}</p>{/if}
    </section>
  {:else}
    <p class="quiet nooffer" class:hot={pickAny && f.points > 0}>
      {#if pickAny && f.points > 0}
        {$t('defenceTreePickHint').replace('{n}', String(f.points))}
      {:else if game.freePoints}
        {$t('defenceUpgradesFree').replace('{n}', String(game.freePoints))}
      {:else}
        {pickAny ? $t('defenceTreeNoPointsHint') : $t('defenceUpgradesNone')}
      {/if}
    </p>
  {/if}

  {#if !all.length}
    <p class="quiet">{$t('defenceTreeNoData')}</p>
  {/if}

  <div class="board">
    <div class="mapwrap">
      <div class="tabs" role="tablist">
        <button type="button" role="tab" class="tab" class:on={focus === null} aria-selected={focus === null} onclick={() => setFocus(null)}>
          {$t('defenceTreeOverview')}{#if readyAll}<em title={$t('defenceTreeReadyCount').replace('{n}', String(readyAll))}>{readyAll}</em>{/if}
        </button>
        {#each THEMES as th (th)}
          {@const r = stats.get(th)?.ready ?? 0}
          <button type="button" role="tab" class="tab t-{th}" class:on={focus === th} aria-selected={focus === th} onclick={() => setFocus(th)}>
            <i class="dot"></i>{$t(themeKey(th))}{#if r}<em title={$t('defenceTreeReadyCount').replace('{n}', String(r))}>{r}</em>{/if}
          </button>
        {/each}
        {#each [stats.get('base')?.ready ?? 0] as r (r)}
          <button type="button" role="tab" class="tab base" class:on={focus === 'base'} aria-selected={focus === 'base'} onclick={() => setFocus('base')}>
            <i class="dot"></i>{$t('defenceGuideGeneral')}{#if r}<em title={$t('defenceTreeReadyCount').replace('{n}', String(r))}>{r}</em>{/if}
          </button>
        {/each}
        <span class="tabtools">
          <label class="onlyready"><input type="checkbox" bind:checked={onlyReady} />{$t('defenceTreeOnlyReady')}</label>
          <button type="button" class="nextready" disabled={!readyAll} onclick={nextReady}>{$t('defenceTreeNextReady')} <kbd>N</kbd></button>
        </span>
      </div>
      <div
        class="viewport"
        role="group"
        aria-label={$t('defenceTreeHelp')}
        bind:this={viewport}
        bind:clientWidth={vw}
        bind:clientHeight={vh}
        use:wheelzoom
        onpointerdown={pdown}
        onpointermove={pmove}
        onpointerup={pup}
        onpointercancel={pup}
        onkeydown={onkey}
      >
        <div class="world" style="width:{layout.w}px;height:{layout.h}px;transform:translate({tx}px,{ty}px) scale({k})">
          <svg class="wires" viewBox="0 0 {layout.w} {layout.h}" aria-hidden="true">
            {#if focus === null && layout.hubs.get('slow')}
              {@const o = layout.hubs.get('slow')!}
              {#each [210, 420, 630] as r (r)}
                <circle class="ring" cx={o.x} cy={o.y} {r} />
              {/each}
            {/if}
            <defs>
              {#each THEMES as th (th)}
                <radialGradient id="zone-{th}">
                  <stop offset="0" style="stop-color:var(--tc-{th});stop-opacity:0.3" />
                  <stop offset="1" style="stop-color:var(--tc-{th});stop-opacity:0" />
                </radialGradient>
              {/each}
            </defs>
            {#if focus === null}
              {#each shownHubs as h (h)}
                {@const zp = h === 'base' ? null : layout.hubs.get(h)}
                {#if zp}<circle cx={zp.x} cy={zp.y} r="270" fill="url(#zone-{h})" />{/if}
              {/each}
            {/if}
            {#if layout.colRule}
              <line class="colrule" x1={layout.colRule.x} x2={layout.colRule.x} y1={layout.colRule.y1} y2={layout.colRule.y2} />
            {/if}
            {#each layout.edges as e, n (n)}
              <path class="wire t-{e.theme ?? 'base'} {edgeClass(e)}" pathLength="1" d={curve(e)} />
            {/each}
          </svg>

          {#each shownHubs as h (h)}
            {@const th = h === 'base' ? null : h}
            {@const hp = layout.hubs.get(h)}
            {@const hs = stats.get(h)}
            {#if hp}
              <button
                type="button"
                class="hub {th ? `t-${th}` : 'base'}"
                class:done={th && themeDone(th)}
                class:empty={hs && hs.max === 0}
                class:lit={th && focus === null && emphThemes?.includes(th)}
                class:mute={th && focus === null && emphThemes && !emphThemes.includes(th)}
                class:above={th && focus === null && HUBS[th].y > HUBS.slow.y}
                title={focus !== null ? $t('defenceTreeBack') : undefined}
                style={pct(hp)}
                aria-label={h === 'base' ? $t('defenceGuideGeneral') : $t(themeKey(h))}
                onclick={() => setFocus(focus === null ? h : null)}
              >
                {#if th}<span class="orb hubo">{@render glyph(HUB_GLYPH[th])}</span>{/if}
                <span class="plate">
                  <strong>{th ? $t(themeKey(th)) : $t('defenceGuideGeneral')}</strong>
                  {#if th && hasCombo(th)}
                    <span class="meter" title={$t('defenceTreeGoal').replace('{n}', String(Math.min(themeLevel(th), THEME_NEED))).replace('{need}', String(THEME_NEED))}>
                      {#each Array.from({ length: THEME_NEED }, (_, n) => n) as n (n)}<i class:full={n < Math.min(themeLevel(th), THEME_NEED)}></i>{/each}
                    </span>
                    <small>{themeDone(th) ? $t('defenceTreeThemeDone') : $t('defenceTreeGoal').replace('{n}', String(Math.min(themeLevel(th), THEME_NEED))).replace('{need}', String(THEME_NEED))}</small>
                    <span class="partners"><b>+</b>{#each partnersOf(th) as q (q)}<i class="pt t-{q}" class:done={themeDone(q)} title="{$t(themeKey(q))} · {Math.min(themeLevel(q), THEME_NEED)}/{THEME_NEED}">{@render glyph(HUB_GLYPH[q])}</i>{/each}</span>
                  {/if}
                  {#if hs}
                    {#if hs.max === 0 && th && missingAbility(th)}
                      <small class="warn">{$t('defenceTreeAbilityMissing').replace('{name}', $t(actionKey(missingAbility(th)!)))}</small>
                    {:else}
                      <small class="stat">{$t('defenceTreeProgress').replace('{n}', String(hs.taken)).replace('{max}', String(hs.max))}</small>
                      {#if hs.max > 0}<span class="bar" aria-hidden="true"><b style="width:{Math.min(100, (hs.taken / hs.max) * 100)}%"></b></span>{/if}
                    {/if}
                    {#if hs.ready}<small class="rdy" class:idle={!canSpend}>{$t(canSpend ? 'defenceTreeReadyCount' : 'defenceTreeNeedPoints').replace('{n}', String(hs.ready))}</small>{/if}
                  {/if}
                </span>
              </button>
            {/if}
          {/each}

          {#if layout.colHead}<div class="colhead" style={pct(layout.colHead)}>{$t('defenceGuideCombos')}</div>{/if}
          {#each shown as i (i.id)}{@render node(i)}{/each}
        </div>

        {#if focus !== null}
          <button type="button" class="backbtn" onclick={() => setFocus(null)}><span aria-hidden="true">←</span> {$t('defenceTreeBack')}</button>
        {/if}
        {#if popInfo && popSt && popBox}
          <div
            class="pop t-{popInfo.combo ? 'combo' : (popInfo.themes[0] ?? 'base')}"
            class:left={!popBox.right}
            role="dialog"
            aria-label={$t(nameKey(popInfo.id))}
            style="left:{popBox.x}px;top:{popBox.y}px;width:{POP_W}px;--ay:{popBox.ay}px"
            bind:clientHeight={popH}
          >
            <button type="button" class="popx" aria-label="×" onclick={() => (popFor = null)}>×</button>
            {@render detailbody(popInfo, popSt, unavailable(popInfo))}
          </div>
        {/if}
        <div class="zoombar">
          <button type="button" aria-label={$t('defenceTreeZoomIn')} title={$t('defenceTreeZoomIn')} onclick={() => zoomBy(1.25)}>+</button>
          <button type="button" aria-label={$t('defenceTreeZoomOut')} title={$t('defenceTreeZoomOut')} onclick={() => zoomBy(0.8)}>−</button>
          <button type="button" aria-label={$t('defenceTreeZoomFit')} title={$t('defenceTreeZoomFit')} onclick={refit}>⌂</button>
        </div>
      </div>
    <div class="legendbox">
      <button type="button" class="legendtoggle" aria-expanded={legendOpen} onclick={() => (legendOpen = !legendOpen)}>{$t('defenceTreeLegendTitle')} {legendOpen ? '−' : '+'}</button>
      {#if legendOpen}
        <ul class="legend" aria-hidden="true">
          <li><i class="sw ready"></i>{$t('defenceTreeLegendReady')}</li>
          <li><i class="sw taken"></i>{$t('defenceTreeLegendTaken')}</li>
          <li><i class="sw maxed"></i>{$t('defenceTreeLegendMaxed')}</li>
          <li><i class="sw blocked"></i>{$t('defenceTreeLegendLocked')}</li>
          <li><i class="sw combo"></i>{$t('defenceTreeLegendCombo')}</li>
          <li><span class="pips"><i class="full"></i><i></i><i></i></span>{$t('defenceTreeLegendRanks')}</li>
          <li><i class="sw line"></i>{$t('defenceTreeLegendPath')}</li>
        </ul>
      {/if}
    </div>
      <p class="help">{$t('defenceTreeHelp')}</p>
    </div>

    <aside class="detail t-{detail ? (detail.combo ? 'combo' : (detail.themes[0] ?? 'base')) : 'base'}" aria-live="polite">
      {#if detail && detailStatus}
        {@render detailbody(detail, detailStatus, detailNa)}
      {:else}
        <p class="quiet">{$t('defenceTreeDetailEmpty')}</p>
      {/if}
    </aside>

    <div class="lists">
      {#each THEMES as th (th)}
        <section class="lsec t-{th}">
          <h4>
            <span>{$t(themeKey(th))}</span>
            {#if hasCombo(th)}<small>{themeDone(th) ? $t('defenceTreeThemeDone') : $t('defenceTreeGoal').replace('{n}', String(themeLevel(th))).replace('{need}', String(THEME_NEED))}</small>{/if}
          </h4>
          <ul>
            {#each all.filter((i) => !i.combo && i.themes.includes(th)).sort((x, y) => depth(x.id) - depth(y.id)) as i (i.id)}{@render listrow(i)}{/each}
          </ul>
        </section>
      {/each}
      <section class="lsec">
        <h4><span>{$t('defenceGuideGeneral')}</span></h4>
        <ul>{#each all.filter((i) => !i.combo && !i.themes.length) as i (i.id)}{@render listrow(i)}{/each}</ul>
      </section>
      <section class="lsec">
        <h4><span>{$t('defenceGuideCombos')}</span></h4>
        <ul>{#each all.filter((i) => i.combo) as i (i.id)}{@render listrow(i)}{/each}</ul>
      </section>
    </div>


  </div>

  <section class="buildbar">
    <h5>{$t('defenceTreeBuild')}</h5>
    <div class="bar" role="img" aria-label={$t('defenceTreeProgress').replace('{n}', String(ups.length)).replace('{max}', String(totalRanks))}>
      <i style="width:{totalRanks ? Math.min(100, (ups.length / totalRanks) * 100) : 0}%"></i>
    </div>
    {#if taken.length}
      <ul class="takenlist">
        {#each taken as x (x.u)}
          <li><button type="button" onclick={() => openPop(x.u)}>{$t(nameKey(x.u))}{#if x.rank > 1} ×{x.rank}{/if}</button></li>
        {/each}
      </ul>
      <div class="undo">
        <button type="button" class="link" disabled={busy || f.retaken || game.dust < retakePrice} onclick={() => onretake(slot)}>
          {$t('defenceUpgradesTakeBack').replace('{n}', String(retakePrice))}
        </button>
        {#if f.retaken}
          <small>{$t('defenceRetakeUsed')}</small>
        {:else if game.dust < retakePrice}
          <small>{$t('defenceTreeNeedDust').replace('{n}', String(retakePrice))}</small>
        {/if}
      </div>
    {:else}
      <p class="quiet">{$t('defenceUpgradesNothing')}</p>
    {/if}
  </section>
{/if}

<style>
  .sprite {
    position: absolute;
  }
  .gl {
    width: 1em;
    height: 1em;
    fill: none;
    stroke: currentColor;
    stroke-width: 2;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  /* Шапка: карта (или вкладки отряда) и числа */
  .head {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 0.8rem;
    margin: 0.4rem 0 0.7rem;
  }
  .squadtabs {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    flex: 1 1 22rem;
    max-width: 44rem;
    border: 1px solid #d8c6b1;
    border-radius: 0.8rem;
    background: rgba(255, 252, 246, 0.75);
  }
  .squadtab {
    position: relative;
    display: flex;
    align-items: center;
    gap: 0.5rem;
    min-width: 0;
    padding: 0.5rem 0.7rem;
    border: 0;
    background: none;
    color: #34251c;
    text-align: left;
    cursor: pointer;
  }
  .squadtab + .squadtab {
    border-left: 1px solid #d8c6b1;
  }
  .squadtab.on {
    box-shadow: inset 0 -3px 0 #c65f3c;
    background: #fff3e4;
  }
  .squadtab img {
    width: 2.2rem;
    height: 2.2rem;
    flex: none;
    object-fit: cover;
    border-radius: 4px;
    border: 1px solid #d8c6b1;
  }
  .squadtab span {
    display: grid;
    min-width: 0;
  }
  .squadtab small {
    color: #8a6a55;
  }
  .pts {
    position: absolute;
    top: 0.3rem;
    right: 0.4rem;
    min-width: 1.2rem;
    padding: 0 0.3rem;
    border-radius: 999px;
    background: #c65f3c;
    color: #fff8ee;
    font-style: normal;
    font-size: 0.75rem;
    text-align: center;
  }
  .who {
    display: flex;
    align-items: center;
    gap: 0.8rem;
  }
  .who img {
    width: 3.2rem;
    height: 3.2rem;
    object-fit: cover;
    border-radius: 0.5rem;
    border: 2px solid #b8892f;
  }
  .who h3 {
    margin: 0;
    font-family: 'Cormorant Garamond', Georgia, serif;
    font-size: 1.5rem;
    font-weight: 600;
  }
  .who small {
    color: #8a6a55;
  }
  .badges {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
  }
  .badge {
    padding: 0.3rem 0.85rem;
    border: 1px solid #d8c6b1;
    border-radius: 999px;
    background: rgba(255, 252, 246, 0.9);
    color: #6f5546;
    font-size: 0.85rem;
  }
  .badge.lit {
    border-color: #c65f3c;
    background: #c65f3c;
    color: #fff8ee;
    box-shadow: 0 0 0.9rem rgba(198, 95, 60, 0.45);
  }
  .badge.free {
    border-color: #b8892f;
    background: #fbf0d5;
    color: #6f4f12;
  }

  /* Способности карты */
  .abilities {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
    margin-bottom: 0.7rem;
  }
  .ability {
    display: inline-flex;
    align-items: center;
    gap: 0.45rem;
    padding: 0.25rem 0.8rem 0.25rem 0.35rem;
    border: 1px solid #d8c6b1;
    border-radius: 999px;
    background: rgba(255, 252, 246, 0.9);
    font-size: 0.85rem;
    cursor: default;
  }
  .ability kbd {
    display: grid;
    place-items: center;
    width: 1.35rem;
    height: 1.35rem;
    border: 1px solid #8a6a55;
    border-radius: 0.3rem;
    color: #6f5546;
    font: 600 0.7rem Inter, sans-serif;
  }
  .ability.on,
  .ability:hover {
    border-color: #c65f3c;
    background: #fff3e4;
  }

  /* Выбор после волны */
  .choice {
    margin-bottom: 1rem;
    padding: 0.9rem 1rem 1rem;
    border: 1px solid #c65f3c;
    border-radius: 0.9rem;
    background: linear-gradient(180deg, #fff3e4, rgba(255, 252, 246, 0.9));
    box-shadow: 0 0 1.4rem rgba(198, 95, 60, 0.18);
  }
  .choice header {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    margin-bottom: 0.6rem;
  }
  .choice h4 {
    margin: 0;
    font-family: 'Cormorant Garamond', Georgia, serif;
    font-size: 1.25rem;
    font-weight: 600;
  }
  .nooffer {
    margin: 0 0 0.8rem;
  }
  .nooffer.hot {
    padding: 0.55rem 0.9rem;
    border: 1px solid #c65f3c;
    border-radius: 0.7rem;
    background: #fff3e4;
    color: #6f3b24;
    font-size: 0.95rem;
  }
  .offers {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(13rem, 1fr));
    gap: 0.8rem;
  }
  .offercard {
    position: relative;
    display: grid;
    justify-items: center;
    gap: 0.35rem;
    padding: 1.1rem 0.9rem 0.9rem;
    border: 2px solid var(--c, #c65f3c);
    border-radius: 0.8rem;
    background: linear-gradient(#fffdf8, color-mix(in srgb, var(--c, #c65f3c) 9%, #fffdf8));
    text-align: center;
    transition: transform 0.15s ease, box-shadow 0.15s ease;
  }
  .offercard:hover {
    transform: translateY(-3px);
    box-shadow: 0 0.5rem 1.2rem rgba(111, 59, 36, 0.2);
  }
  .offercard.combo {
    --c: #b8892f;
  }
  .offercard h5 {
    margin: 0;
    font-family: 'Cormorant Garamond', Georgia, serif;
    font-size: 1.2rem;
    font-weight: 600;
  }
  .offercard p {
    margin: 0;
    font-size: 0.85rem;
    color: #34251c;
  }
  .tag {
    position: absolute;
    top: -0.65rem;
    padding: 0.05rem 0.7rem;
    border-radius: 999px;
    background: #6f3b24;
    color: #fff8ee;
    font-size: 0.72rem;
    letter-spacing: 0.06em;
    text-transform: uppercase;
  }
  .offercard.combo .tag {
    background: #b8892f;
  }

  /* Круглый знак и ранги */
  .orb {
    display: grid;
    place-items: center;
    width: var(--sz, 3.2rem);
    height: var(--sz, 3.2rem);
    border: 2px solid color-mix(in srgb, var(--c, #8a6a55) 55%, #d8c6b1);
    border-radius: 50%;
    background: #fffdf8;
    color: var(--c, #8a6a55);
    font-size: calc(var(--sz, 3.2rem) * 0.48);
    line-height: 1;
    transition: transform 0.12s ease, box-shadow 0.2s ease;
  }
  .orb.big {
    --sz: 4rem;
    color: #6f3b24;
    border-color: #c65f3c;
    background: #fff3e4;
  }
  .orb.combo,
  .offercard.combo .orb.big {
    color: #6f4f12;
    border-color: #b8892f;
    background: #fbf0d5;
  }
  .offercard .orb.big {
    color: var(--c, #c65f3c);
    border-color: var(--c, #c65f3c);
    background: color-mix(in srgb, var(--c, #c65f3c) 10%, #fffdf8);
  }
  .pips {
    display: inline-flex;
    gap: 0.25rem;
    vertical-align: middle;
  }
  .pips i {
    display: block;
    width: 0.6rem;
    height: 0.6rem;
    border: 1.5px solid #6f5546;
    border-radius: 50%;
  }
  .pips i.full {
    border-color: #b8892f;
    background: #d9a53a;
  }

  .t-slow {
    --c: #3f6fb5;
  }
  .t-area {
    --c: #c65f3c;
  }
  .t-guard {
    --c: #6b7684;
  }
  .t-move {
    --c: #1f9a8f;
  }
  .t-range {
    --c: #7a6a9a;
  }
  .t-heal {
    --c: #4f9a34;
  }

  /* Граф */
  .board {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 1rem;
  }
  .mapwrap {
    min-width: 0;
  }
  .viewport {
    position: relative;
    height: clamp(440px, 72vh, 820px);
    overflow: hidden;
    border: 1px solid #c9b392;
    border-radius: 1rem;
    background: radial-gradient(circle at 50% 50%, #fffdf8, #efe2cb 70%, #e4d3b6 100%);
    box-shadow: inset 0 0 70px rgba(111, 59, 36, 0.14);
    cursor: grab;
    touch-action: none;
    user-select: none;
  }
  .viewport:active {
    cursor: grabbing;
  }
  .world {
    position: absolute;
    left: 0;
    top: 0;
    transform-origin: 0 0;
    --orb: 62px;
    font-size: 17px;
    --tc-slow: #3f6fb5;
    --tc-area: #c65f3c;
    --tc-guard: #6b7684;
    --tc-move: #1f9a8f;
    --tc-range: #7a6a9a;
    --tc-heal: #4f9a34;
  }
  .wires {
    overflow: visible;
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
  }
  .ring {
    fill: none;
    stroke: #d8c6b1;
    stroke-width: 1;
    stroke-dasharray: 2 7;
    opacity: 0.8;
  }
  /* Закрытый путь — тонкий пунктир; открытый (предыдущее взято) — сплошная тонкая; взятый — толстая со свечением. */
  .wire {
    fill: none;
    stroke: color-mix(in srgb, var(--c, #8a6a55) 65%, #cdb89a);
    stroke-width: 2.5;
    stroke-dasharray: 0.014 0.022;
    stroke-linecap: round;
    opacity: 0.9;
  }
  .wire.reach {
    stroke: color-mix(in srgb, var(--c, #8a6a55) 85%, #cdb89a);
    stroke-width: 3.5;
    stroke-dasharray: none;
    opacity: 1;
  }
  .wire.open {
    stroke: #b8892f;
    stroke-width: 3;
    stroke-dasharray: none;
    opacity: 1;
  }
  .wire.taken {
    opacity: 1;
    stroke: var(--c, #8a6a55);
    stroke-width: 6;
    stroke-dasharray: none;
    filter: drop-shadow(0 0 5px color-mix(in srgb, var(--c, #8a6a55) 65%, transparent));
  }
  .wire.ready {
    stroke: #c65f3c;
    stroke-width: 4.5;
    stroke-dasharray: 0.03 0.03;
    filter: drop-shadow(0 0 4px rgba(198, 95, 60, 0.5));
    animation: flow 1.2s linear infinite;
  }
  .wire.sel {
    stroke-width: 6;
    opacity: 1;
  }
  .wire.quiet {
    opacity: 0.45;
  }
  .wire.quiet.sel {
    opacity: 1;
  }
  .wire.fresh {
    stroke-dasharray: 1;
    animation: draw 0.9s ease-out;
  }
  @keyframes flow {
    to {
      stroke-dashoffset: -0.06;
    }
  }
  @keyframes draw {
    from {
      stroke-dashoffset: 1;
    }
    to {
      stroke-dashoffset: 0;
    }
  }

  /* Центр узла — центр круга: линии графа сходятся в него, подпись висит под кругом. */
  .hub {
    --sz: calc(var(--orb) * 1.4);
    position: absolute;
    width: 0;
    height: 0;
    padding: 0;
    border: 0;
    background: none;
    color: #34251c;
    font: inherit;
    cursor: pointer;
    overflow: visible;
  }
  .hub:disabled {
    pointer-events: none;
    color: #34251c;
  }
  .hub:not(:disabled):hover .orb.hubo {
    transform: translate(-50%, -50%) scale(1.06);
  }
  .hub:not(:disabled):hover .plate {
    border-color: var(--c, #8a6a55);
  }
  .hub:focus-visible .plate {
    outline: 2px solid #6f3b24;
    outline-offset: 2px;
  }
  .partners {
    display: inline-flex;
    align-items: center;
    gap: 5px;
  }
  .partners b {
    color: #5a4234;
    font-size: 16px;
    font-weight: 600;
  }
  .pt {
    display: inline-grid;
    place-items: center;
    width: 28px;
    height: 28px;
    border: 2px solid var(--c);
    border-radius: 50%;
    background: #fffdf8;
    color: var(--c);
    font-size: 16px;
  }
  .pt.done {
    background: var(--c);
    color: #fffdf8;
  }
  .plate .warn {
    max-width: 200px;
    white-space: normal;
    text-align: center;
    color: #8a3d1f;
    font-size: 14px;
    line-height: 1.25;
  }
  .hub.empty .orb.hubo,
  .hub.empty .plate strong {
    opacity: 0.85;
  }
  .colhead {
    position: absolute;
    transform: translateX(-50%);
    padding: 3px 14px;
    border: 1px solid #b8892f;
    border-radius: 999px;
    background: #fbf0d5;
    color: #6f4f12;
    font-family: 'Cormorant Garamond', Georgia, serif;
    font-size: 19px;
    pointer-events: none;
    white-space: nowrap;
  }
  .colrule {
    stroke: #d9c28a;
    stroke-width: 2;
    stroke-dasharray: 4 8;
  }
  .hub.lit .orb.hubo {
    box-shadow: 0 0 0 5px color-mix(in srgb, var(--c) 30%, transparent), 0 0 18px color-mix(in srgb, var(--c) 55%, transparent);
  }
  .hub.mute {
    opacity: 0.62;
  }
  .plate .stat {
    font-size: 15px;
    font-weight: 600;
  }
  .plate .rdy.idle {
    background: #efe2cb;
    color: #5a4234;
    font-weight: 500;
  }
  .plate .rdy {
    padding: 1px 9px;
    border-radius: 999px;
    background: #c65f3c;
    color: #fff8ee;
    font-weight: 600;
  }
  .plate .bar {
    display: block;
    width: 140px;
    height: 9px;
    border-radius: 4px;
    background: color-mix(in srgb, var(--c, #8a6a55) 18%, #efe2cb);
    overflow: hidden;
  }
  .plate .bar b {
    display: block;
    height: 100%;
    border-radius: 4px;
    background: var(--c, #8a6a55);
    transition: width 0.4s ease;
  }

  .gn .partner {
    color: #6f5546;
    font-size: 13px;
    text-shadow: 0 0 3px #fffdf8, 0 0 6px #fffdf8;
  }
  .tabs {
    display: flex;
    flex-wrap: wrap;
    gap: 0.35rem;
    margin: 0 0 0.5rem;
  }
  .tab {
    display: inline-flex;
    align-items: center;
    gap: 0.4rem;
    padding: 0.35rem 0.8rem;
    border: 1px solid #d8c6b1;
    border-radius: 999px;
    background: #fffdf8;
    color: #6f3b24;
    font: inherit;
    font-size: 0.9rem;
    cursor: pointer;
  }
  .tab:hover {
    border-color: var(--c, #c65f3c);
  }
  .tab.on {
    border-color: var(--c, #6f3b24);
    background: color-mix(in srgb, var(--c, #6f3b24) 14%, #fffdf8);
    font-weight: 600;
  }
  .tab .dot {
    width: 0.65rem;
    height: 0.65rem;
    border-radius: 50%;
    background: var(--c, #8a6a55);
  }
  .tab em {
    min-width: 1.2rem;
    padding: 0 0.3rem;
    border-radius: 999px;
    background: #c65f3c;
    color: #fff8ee;
    font-size: 0.75rem;
    font-style: normal;
    text-align: center;
  }
  .hub > .orb {
    position: absolute;
    transform: translate(-50%, -50%);
  }
  .plate {
    position: absolute;
    top: calc(var(--sz) / 2 + 3px);
    left: 0;
    transform: translateX(-50%);
    display: grid;
    justify-items: center;
    gap: 5px;
    padding: 6px 18px 9px;
    border: 2px solid color-mix(in srgb, var(--c, #8a6a55) 70%, #d8c6b1);
    border-top: 7px solid var(--c, #8a6a55);
    border-radius: 16px;
    background: color-mix(in srgb, var(--c, #8a6a55) 9%, #fffdf8);
    box-shadow: 0 3px 10px color-mix(in srgb, var(--c, #6f3b24) 22%, transparent);
    white-space: nowrap;
  }
  .plate small {
    color: #5a4234;
    font-size: 15px;
  }
  /* Нижние темы: цепочки уходят вниз, поэтому подпись над кругом. */
  .hub.above .plate {
    top: auto;
    bottom: calc(var(--sz) / 2 + 3px);
    border-top: 2px solid color-mix(in srgb, var(--c, #8a6a55) 70%, #d8c6b1);
    border-bottom: 7px solid var(--c, #8a6a55);
  }
  .hub.base .plate {
    top: 0;
    transform: translate(-50%, -50%);
  }
  .hub strong {
    font-family: 'Cormorant Garamond', Georgia, serif;
    font-size: 24px;
    color: color-mix(in srgb, var(--c, #6f3b24) 70%, #20150f);
  }
  .hub.base strong {
    color: #6f5546;
    letter-spacing: 0.1em;
    text-transform: uppercase;
    font-size: 15px;
  }
  .orb.hubo {
    --sz: calc(var(--orb) * 1.4);
    border-width: 4px;
    border-color: var(--c);
    background: color-mix(in srgb, var(--c) 24%, #fffdf8);
    box-shadow: 0 0 16px color-mix(in srgb, var(--c) 35%, transparent);
  }
  .hub.done .orb.hubo {
    background: var(--c);
    color: #fff8ee;
    box-shadow: 0 0 0 6px color-mix(in srgb, var(--c) 25%, transparent), 0 0 20px color-mix(in srgb, var(--c) 55%, transparent);
  }
  .meter {
    display: inline-flex;
    gap: 5px;
  }
  .meter i {
    width: 34px;
    height: 10px;
    border-radius: 4px;
    border: 1px solid var(--c);
  }
  .meter i.full {
    background: var(--c);
  }

  /* Узел графа: центр — центр круга, подпись и ранги висят под ним. */
  .gn {
    --sz: var(--orb);
    position: absolute;
    width: 0;
    height: 0;
    padding: 0;
    border: 0;
    background: none;
    color: #34251c;
    font: inherit;
    cursor: pointer;
    overflow: visible;
  }
  .gn > .orb {
    position: absolute;
    left: 0;
    top: 0;
    transform: translate(-50%, -50%);
  }
  .gn .cap {
    position: absolute;
    top: calc(var(--sz) / 2 + 6px);
    left: 0;
    transform: translateX(-50%);
    display: grid;
    justify-items: center;
    gap: 3px;
    width: 160px;
    pointer-events: none;
  }
  .gn .nm {
    padding: 0 5px;
    border-radius: 6px;
    background: rgba(255, 253, 248, 0.94);
    font-size: 17px;
    font-weight: 500;
    line-height: 1.15;
    text-align: center;
    text-shadow: 0 0 3px #fffdf8, 0 0 3px #fffdf8, 0 0 7px #fffdf8, 0 0 7px #fffdf8, 0 0 12px #fffdf8;
  }
  .gn .pips {
    filter: drop-shadow(0 0 3px #fffdf8) drop-shadow(0 0 3px #fffdf8);
  }
  .gn .pips i {
    width: 14px;
    height: 14px;
  }
  .gn.base {
    --c: #8a6a55;
  }
  .gn.combo {
    --c: #b8892f;
    --sz: calc(var(--orb) * 1.15);
  }
  .gn.combo .cap {
    top: calc(var(--sz) * 0.8 + 6px);
  }
  .gn.combo > .orb {
    border-radius: 14px;
    transform: translate(-50%, -50%) rotate(45deg);
  }
  .gn.combo > .orb {
    border-color: #b8892f;
    background: linear-gradient(45deg, color-mix(in srgb, var(--c1, #b8892f) 30%, #fffdf8) 50%, color-mix(in srgb, var(--c2, #b8892f) 30%, #fffdf8) 50%);
    color: #6f4f12;
  }
  .gn.combo.off > .orb {
    filter: none;
    border-color: #a67c1f;
    background: linear-gradient(45deg, color-mix(in srgb, var(--c1, #b8892f) 38%, #fffdf8) 50%, color-mix(in srgb, var(--c2, #b8892f) 38%, #fffdf8) 50%);
    color: #4a3510;
  }
  .gn.combo > .orb > .gl {
    transform: rotate(-45deg);
  }
  .gn.taken > .orb {
    background: color-mix(in srgb, var(--c) 30%, #fffdf8);
    border-color: var(--c);
    border-width: 3px;
    box-shadow: 0 0 10px color-mix(in srgb, var(--c) 40%, transparent);
  }
  .gn.taken .nm {
    font-weight: 600;
    color: color-mix(in srgb, var(--c) 60%, #20150f);
  }
  .gn.maxed > .orb {
    background: var(--c);
    color: #fff8ee;
    border-color: color-mix(in srgb, var(--c) 70%, #000);
    box-shadow: 0 0 14px color-mix(in srgb, var(--c) 50%, transparent);
  }
  .gn.open > .orb {
    background: color-mix(in srgb, var(--c, #8a6a55) 8%, #fffdf8);
  }
  .gn.blocked {
    opacity: 0.85;
  }
  .gn.blocked > .orb {
    border-style: dashed;
  }
  .gn.na {
    opacity: 0.6;
    cursor: default;
  }
  .gn.na > .orb {
    border-style: dotted;
  }
  .lockmark.na {
    color: #8a3d1f;
    border-color: #b98a74;
  }
  .detail .why.na {
    padding: 0.5rem 0.7rem;
    border: 1px dashed #b98a74;
    border-radius: 0.6rem;
    background: #fbf0e8;
    color: #5f3a28;
  }
  .gn.absent {
    opacity: 0.55;
  }
  .gn.dim {
    opacity: 0.42;
  }
  .gn.ready > .orb {
    border-color: #c65f3c;
    border-width: 3px;
    color: #c65f3c;
    background: #fff3e4;
    animation: pulse 1.8s ease-in-out infinite;
  }
  .gn.ready .nm {
    border: 1px solid #c65f3c;
    background: #fff3e4;
    color: #8a3d1f;
    font-weight: 600;
  }
  .gn.sel > .orb {
    box-shadow: 0 0 0 4px #fffdf8, 0 0 0 7px #6f3b24;
  }
  .gn.sel .nm {
    font-weight: 700;
  }
  .gn:hover > .orb {
    transform: translate(-50%, -50%) scale(1.08);
  }
  .gn.combo:hover > .orb {
    transform: translate(-50%, -50%) rotate(45deg) scale(1.08);
  }
  .gn:focus-visible > .orb {
    outline: 2px solid #6f3b24;
    outline-offset: 4px;
  }
  .gn.fresh > .orb {
    animation: burst 1.2s ease-out;
  }
  @keyframes pulse {
    0%,
    100% {
      box-shadow: 0 0 0 0 rgba(198, 95, 60, 0.55);
    }
    50% {
      box-shadow: 0 0 0 14px rgba(198, 95, 60, 0);
    }
  }
  @keyframes burst {
    0% {
      box-shadow: 0 0 0 0 rgba(217, 165, 58, 0.95);
      filter: brightness(1.6);
    }
    100% {
      box-shadow: 0 0 0 46px rgba(217, 165, 58, 0);
      filter: none;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .gn.ready > .orb,
    .gn.fresh > .orb,
    .wire.ready,
    .wire.fresh {
      animation: none;
    }
    .gn.ready > .orb {
      box-shadow: 0 0 0 3px rgba(198, 95, 60, 0.4);
    }
    .offercard,
    .orb {
      transition: none;
    }
  }

  .backbtn {
    position: absolute;
    top: 0.6rem;
    left: 0.6rem;
    z-index: 3;
    padding: 0.4rem 0.9rem;
    border: 1px solid #d8c6b1;
    border-radius: 999px;
    background: rgba(255, 253, 248, 0.95);
    color: #6f3b24;
    font: inherit;
    font-size: 0.95rem;
    cursor: pointer;
  }
  .backbtn:hover {
    border-color: #c65f3c;
    background: #fff3e4;
  }
  .zoombar {
    position: absolute;
    top: 0.6rem;
    right: 0.6rem;
    display: grid;
    gap: 0.3rem;
  }
  .zoombar button {
    width: 2rem;
    height: 2rem;
    border: 1px solid #d8c6b1;
    border-radius: 0.5rem;
    background: rgba(255, 253, 248, 0.95);
    color: #6f3b24;
    font: 1.1rem/1 Georgia, serif;
    cursor: pointer;
  }
  .zoombar button:hover {
    background: #fff3e4;
    border-color: #c65f3c;
  }
  .legendbox {
    display: grid;
    justify-items: start;
    gap: 0.3rem;
    margin-top: 0.5rem;
  }
  .legendtoggle {
    padding: 0.2rem 0.7rem;
    border: 1px solid #d8c6b1;
    border-radius: 999px;
    background: rgba(255, 253, 248, 0.95);
    color: #6f3b24;
    font: inherit;
    font-size: 0.78rem;
    cursor: pointer;
  }
  .legend {
    display: flex;
    flex-wrap: wrap;
    gap: 0.4rem 0.9rem;
    margin: 0;
    padding: 0.35rem 0.8rem;
    border: 1px solid #eadfcd;
    border-radius: 0.9rem;
    background: rgba(255, 253, 248, 0.95);
    list-style: none;
    font-size: 0.78rem;
    color: #5f4a3c;
    pointer-events: none;
  }
  .legend li {
    display: inline-flex;
    align-items: center;
    gap: 0.35rem;
  }
  .sw {
    display: inline-block;
    width: 0.85rem;
    height: 0.85rem;
    border: 2px solid #8a6a55;
    border-radius: 50%;
  }
  .sw.ready {
    border-color: #c65f3c;
    background: #fff3e4;
    box-shadow: 0 0 0 3px rgba(198, 95, 60, 0.3);
  }
  .sw.taken {
    border-color: #4a7fb0;
    background: #e5eef7;
  }
  .sw.maxed {
    border-color: #8a6410;
    background: #b8892f;
  }
  .sw.blocked {
    border-style: dashed;
    opacity: 0.6;
  }
  .sw.line {
    width: 1.4rem;
    height: 0;
    border-width: 0 0 3px;
    border-radius: 0;
    border-color: #8a6a55;
  }
  .sw.combo {
    border-color: #b8892f;
    border-radius: 3px;
    transform: rotate(45deg) scale(0.85);
    background: #fbf0d5;
  }
  .help {
    margin: 0.4rem 0 0;
    font-size: 0.78rem;
    color: #8a6a55;
  }

  /* Список вместо графа: телефон */
  .lists {
    display: none;
  }
  .lsec {
    margin-bottom: 0.9rem;
    padding: 0.5rem 0.7rem 0.6rem;
    border: 1px solid #d8c6b1;
    border-top: 4px solid var(--c, #8a6a55);
    border-radius: 0.7rem;
    background: rgba(255, 252, 246, 0.8);
  }
  .lsec h4 {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    margin: 0 0 0.4rem;
    font-family: 'Cormorant Garamond', Georgia, serif;
    font-size: 1.2rem;
    color: var(--c, #6f3b24);
  }
  .lsec h4 small {
    font: 0.75rem Inter, sans-serif;
    color: #6f5546;
  }
  .lsec ul {
    display: grid;
    gap: 0.4rem;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .lrow {
    display: grid;
    grid-template-columns: 2.6rem 1fr auto;
    gap: 0.6rem;
    align-items: center;
  }
  .lrow .orb {
    --sz: 2.6rem;
  }
  .lrow.blocked,
  .lrow.absent {
    opacity: 0.55;
  }
  .lrow.ready .orb {
    border-color: #c65f3c;
    color: #c65f3c;
    background: #fff3e4;
  }
  .lrow.taken .orb,
  .lrow.maxed .orb {
    border-color: var(--c, #b8892f);
    background: color-mix(in srgb, var(--c, #b8892f) 14%, #fffdf8);
  }
  .ltext {
    display: grid;
    min-width: 0;
  }
  .ltext small {
    color: #6f5546;
    font-size: 0.78rem;
  }

  /* Описание выбранного и сборка */
  .rankline {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    font-size: 0.82rem;
    color: #6f5546;
  }
  .text {
    font-size: 0.9rem;
    color: #34251c;
  }
  .chips {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 0.35rem;
  }
  .chip {
    padding: 0.1rem 0.6rem;
    border: 1px solid var(--c, #8a6a55);
    border-radius: 999px;
    color: var(--c, #6f5546);
    font-size: 0.75rem;
  }
  .chip.ab {
    --c: #6f3b24;
  }
  .effect {
    padding: 0.15rem 0.7rem;
    border-radius: 999px;
    background: #eef3e6;
    color: #3f6b34;
    font-size: 0.82rem;
    font-weight: 500;
    font-variant-numeric: tabular-nums;
  }
  .offered {
    font-size: 0.75rem;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: #c65f3c;
  }
  .why {
    font-size: 0.82rem;
    color: #6f5546;
  }
  .buildbar {
    display: grid;
    gap: 0.5rem;
    margin-top: 0.9rem;
    padding: 0.8rem 1rem;
    border: 1px solid #d8c6b1;
    border-radius: 0.9rem;
    background: rgba(255, 252, 246, 0.8);
  }
  .buildbar h5 {
    margin: 0;
    font-size: 0.72rem;
    font-weight: 400;
    letter-spacing: 0.1em;
    text-transform: uppercase;
    color: #8a6a55;
  }
  .bar {
    height: 7px;
    border-radius: 4px;
    background: #eadfcd;
    overflow: hidden;
  }
  .bar i {
    display: block;
    height: 100%;
    background: linear-gradient(90deg, #b8892f, #e0b04a);
    transition: width 0.4s ease;
  }
  .takenlist {
    display: flex;
    flex-wrap: wrap;
    gap: 0.3rem;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .takenlist button {
    padding: 0.1rem 0.6rem;
    border: 1px solid #d8c6b1;
    border-radius: 999px;
    background: #fbf6ec;
    color: #34251c;
    font: inherit;
    font-size: 0.78rem;
    cursor: pointer;
  }
  .takenlist button:hover {
    border-color: #c65f3c;
  }
  .undo {
    display: grid;
    gap: 0.2rem;
  }
  .undo small {
    color: #8a6a55;
  }
  .take {
    padding: 0.4rem 1.1rem;
    border: 0;
    border-radius: 999px;
    background: linear-gradient(135deg, #8a4a2c, #c65f3c);
    color: #fff8ee;
    font: inherit;
    cursor: pointer;
  }
  .take.wide {
    width: 100%;
  }
  .take:disabled {
    opacity: 0.5;
    cursor: default;
  }
  .hint {
    margin: 0.6rem 0 0;
    font-size: 0.8rem;
    color: #6f5546;
  }
  .quiet {
    margin: 0;
    color: #6f5546;
    font-size: 0.85rem;
  }

  /* Нельзя взять сейчас: явно отключено, но выбирается — чтобы прочитать, чего не хватает. */
  .gn.off {
    cursor: not-allowed;
  }
  .gn.off > .orb {
    filter: grayscale(0.45);
    border-style: dashed;
    border-color: color-mix(in srgb, var(--c, #8a6a55) 60%, #a89580);
    background: #e8dcc6;
    color: color-mix(in srgb, var(--c, #8a6a55) 70%, #5f4a3c);
  }
  .gn.off .nm {
    color: #4a3628;
    font-weight: 500;
    background: rgba(255, 253, 248, 0.92);
    border: 1px solid #dccdb4;
  }
  .gn.off.blocked {
    opacity: 1;
  }
  .gn.off.sel {
    opacity: 0.9;
  }
  .lockmark {
    position: absolute;
    right: -5px;
    bottom: -5px;
    display: grid;
    place-items: center;
    width: 24px;
    height: 24px;
    border: 1.5px solid #8a7566;
    border-radius: 50%;
    background: #fffdf8;
    color: #6f5546;
    font-size: 15px;
  }
  .gn.combo .lockmark {
    transform: rotate(-45deg);
  }
  .link:disabled {
    color: #9a8576;
    text-decoration: none;
    cursor: not-allowed;
  }
  .take:disabled {
    background: #e7dccb;
    color: #8a7566;
    cursor: not-allowed;
    opacity: 1;
  }
  .reqs {
    display: grid;
    gap: 0.3rem;
    width: 100%;
    margin: 0;
    padding: 0;
    list-style: none;
    text-align: left;
    font-size: 0.82rem;
    color: #6f5546;
  }
  .reqs li {
    display: grid;
    grid-template-columns: 1.1rem 1fr;
    gap: 0.3rem;
  }
  .reqs i {
    font-style: normal;
    color: #a0614a;
  }
  .reqgo {
    all: unset;
    cursor: pointer;
    color: #8a4a30;
    text-decoration: underline;
    text-underline-offset: 2px;
  }
  .reqgo:hover,
  .reqgo:focus-visible {
    color: #c65f3c;
  }
  .reqs li.ok {
    color: #3f6b34;
  }
  .reqs li.ok i {
    color: #5f8a4f;
  }


  /* Панель описания справа от поля */
  .detail {
    align-self: start;
    position: sticky;
    top: 1rem;
    display: grid;
    gap: 0.5rem;
    padding: 0.9rem 1rem 1rem;
    border: 1px solid #d8c6b1;
    border-top: 4px solid var(--c, #c65f3c);
    border-radius: 0.9rem;
    background: #fffdf8;
  }
  .detail.t-combo,
  .pop.t-combo {
    --c: #b8892f;
  }
  .detail.t-base,
  .pop.t-base {
    --c: #8a6a55;
  }
  .detail header,
  .pop header {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 0.7rem;
    align-items: center;
  }
  .detail header .orb,
  .pop header .orb {
    --sz: 3rem;
    color: var(--c);
    border-color: var(--c);
    background: color-mix(in srgb, var(--c) 10%, #fffdf8);
  }
  .detail h4,
  .pop h4 {
    margin: 0;
    font-family: 'Cormorant Garamond', Georgia, serif;
    font-size: 1.3rem;
    font-weight: 600;
    line-height: 1.1;
  }
  .detail p,
  .pop p {
    margin: 0;
  }
  .detail .take.wide,
  .pop .take.wide {
    padding: 0.55rem 1rem;
    font-size: 1.02rem;
    box-shadow: 0 4px 12px rgba(198, 95, 60, 0.35);
  }
  .detail .take.wide:disabled,
  .pop .take.wide:disabled {
    box-shadow: none;
  }
  .detail .rankline,
  .detail .chips,
  .pop .rankline,
  .pop .chips {
    justify-content: flex-start;
  }
  .detail .effect,
  .pop .effect {
    justify-self: start;
  }
  .pop {
    position: absolute;
    z-index: 5;
    display: grid;
    gap: 0.5rem;
    padding: 0.9rem 1rem 1rem;
    border: 1px solid #d8c6b1;
    border-top: 4px solid var(--c, #c65f3c);
    border-radius: 0.9rem;
    background: #fffdf8;
    box-shadow: 0 14px 34px rgba(60, 35, 20, 0.28);
    cursor: default;
    user-select: text;
    animation: popin 0.16s ease-out;
  }
  .pop.t-combo {
    --c: #b8892f;
  }
  .pop.t-base {
    --c: #8a6a55;
  }
  .pop::before {
    content: '';
    position: absolute;
    top: calc(var(--ay) - 8px);
    left: -8px;
    width: 14px;
    height: 14px;
    border-left: 1px solid #d8c6b1;
    border-bottom: 1px solid #d8c6b1;
    background: #fffdf8;
    transform: rotate(45deg);
  }
  .pop.left::before {
    left: auto;
    right: -8px;
    border-left: 0;
    border-bottom: 0;
    border-right: 1px solid #d8c6b1;
    border-top: 1px solid #d8c6b1;
  }
  .pop header {
    padding-right: 1.4rem;
  }
  .popx {
    position: absolute;
    top: 0.4rem;
    right: 0.5rem;
    width: 1.6rem;
    height: 1.6rem;
    border: 0;
    border-radius: 50%;
    background: none;
    color: #8a6a55;
    font-size: 1.2rem;
    line-height: 1;
    cursor: pointer;
  }
  .popx:hover {
    background: #f4ead9;
    color: #34251c;
  }
  @keyframes popin {
    from {
      opacity: 0;
      transform: scale(0.94);
    }
    to {
      opacity: 1;
      transform: none;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .pop {
      animation: none;
    }
  }
  .gn.faded {
    opacity: 0.45;
    filter: grayscale(0.7);
  }
  .tabtools {
    display: inline-flex;
    align-items: center;
    gap: 0.8rem;
    margin-left: auto;
  }
  .onlyready {
    display: inline-flex;
    align-items: center;
    gap: 0.35rem;
    font-size: 0.9rem;
    color: #6f3b24;
    cursor: pointer;
  }
  .nextready {
    padding: 0.35rem 0.8rem;
    border: 1px solid #c65f3c;
    border-radius: 999px;
    background: #fff3e4;
    color: #8a3d1f;
    font: inherit;
    font-size: 0.9rem;
    cursor: pointer;
  }
  .nextready:disabled {
    border-color: #d8c6b1;
    background: #fffdf8;
    color: #b0a090;
    cursor: default;
  }
  .nextready kbd {
    margin-left: 0.25rem;
    padding: 0 0.3rem;
    border: 1px solid currentColor;
    border-radius: 4px;
    font-size: 0.75rem;
  }

  @media (min-width: 961px) {
    .board {
      grid-template-columns: minmax(0, 1fr) 310px;
    }
  }
  @media (max-width: 960px) {
    .board {
      grid-template-columns: minmax(0, 1fr);
    }
  }
  /* Телефон: вместо поля — список по темам. */
  @media (max-width: 640px) {
    .mapwrap {
      display: none;
    }
    .pop,
    .detail,
    .tabtools {
      display: none;
    }
    .lists {
      display: block;
    }
    .squadtab small {
      display: none;
    }
  }
</style>
