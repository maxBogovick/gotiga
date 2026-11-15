<script lang="ts">
  // Записи партии таблицами (§ 32): отдельная таблица на каждый вид записи, отбор по волне,
  // времени и карте, поиск, подсветка строк с находками проверки, выгрузка в CSV,
  // полный JSON записи по нажатию. Читает записи у сервера постранично.
  import { t, lang, type TranslationKey } from '$lib/i18n';
  import { api, ApiError } from '$lib/api';
  import { makeNames, cap, csvLine, jsonHtml } from '$lib/defence/recordNames';
  import type { AnalysisExplained, ProtocolFinding, ProtocolRecord } from '$lib/defence/types';

  let {
    runId,
    findings = [],
    explained = [],
    focus = null,
    flash,
  }: {
    runId: string;
    findings?: ProtocolFinding[];
    explained?: AnalysisExplained[];
    /** Куда перейти: волна, шаг и код находки; `n` растёт при каждом нажатии. */
    focus?: { wave: number; tick: number; code: string; n: number } | null;
    flash: (m: string, ms?: number) => void;
  } = $props();

  type Tab = 'calc' | 'ev' | 'snap' | 'cmd' | 'shotMade' | 'squad' | 'other';
  const TABS: [Tab, TranslationKey][] = [
    ['calc', 'adminDefenceRcTabCalc'],
    ['ev', 'adminDefenceRcTabEv'],
    ['snap', 'adminDefenceRcTabSnap'],
    ['cmd', 'adminDefenceRcTabCmd'],
    ['shotMade', 'adminDefenceRcTabShots'],
    ['squad', 'adminDefenceRcTabSquad'],
    ['other', 'adminDefenceRcTabOther'],
  ];
  const OTHER_KINDS = ['start', 'waveBegin', 'waveEnd', 'page', 'input'];
  const PAGE = 500;

  let tab = $state<Tab>('calc');
  let otherKind = $state('start');
  let wave = $state('');
  let secFrom = $state('');
  let secTo = $state('');
  let search = $state('');
  let slot = $state('');
  let rows = $state<ProtocolRecord[]>([]);
  /** Вкладка, для которой загружены `rows`: колонки берутся по ней, а не по нажатой вкладке. */
  let rowsTab = $state<Tab>('calc');
  let next = $state<number | null>(null);
  let loading = $state(false);
  let loaded = $state(false);
  let open = $state<Set<number>>(new Set());
  /** Вид вредителя по его номеру: расчёты урона называют вредителя только номером. */
  let kinds = $state<Map<number, string>>(new Map());
  /** Применённые способности карты по волне и карте: чем именно нанесён урон способностью. */
  let acted = $state<Map<string, { tick: number; action: string }[]>>(new Map());

  const N = $derived(makeNames($t));
  /** Время внутри волны: минуты:секунды.десятые (шаги идут по 1/30 секунды от начала волны). */
  const clock = (tick: number) => {
    const sec = tick / 30;
    return `${Math.floor(sec / 60)}:${(sec % 60).toFixed(1).padStart(4, '0')}`;
  };
  const fail = (err: unknown) => flash(err instanceof ApiError ? err.message : String(err));
  const num = (v: string) => (v.trim() === '' || Number.isNaN(Number(v)) ? undefined : Number(v));

  const kindFilter = $derived(tab === 'other' ? otherKind : tab === 'squad' ? 'start' : tab);

  async function load(more = false) {
    loading = true;
    const forTab = tab;
    try {
      const r = await api.adminDefenceProtocolRecords(runId, {
        wave: num(wave),
        kind: kindFilter,
        tickFrom: num(secFrom) === undefined ? undefined : Math.round(Number(secFrom) * 30),
        tickTo: num(secTo) === undefined ? undefined : Math.round(Number(secTo) * 30),
        after: more ? (next ?? undefined) : undefined,
        limit: PAGE,
      });
      // Пока шёл запрос, могли нажать другую вкладку: этот ответ уже не нужен.
      if (forTab !== tab) return;
      const items = forTab === 'squad' ? squadRows(r.items) : r.items;
      rows = more ? [...rows, ...items] : items;
      rowsTab = forTab;
      next = r.next;
      if (!more) open = new Set();
    } catch (err) {
      fail(err);
    }
    if (forTab === tab) loading = false;
    loaded = true;
  }

  /** Отряд на начало партии: по строке на карту из записи `start`. */
  function squadRows(items: ProtocolRecord[]): ProtocolRecord[] {
    const squad = ((items[0]?.data as { squad?: Record<string, unknown>[] } | undefined)?.squad ?? []) as Record<string, unknown>[];
    return squad.map((f, i) => ({ id: -1 - i, wave: 0, tick: 0, kind: 'squad', data: f }));
  }

  /** Виды вредителей: из событий «вышел», страница за страницей (до 10 тысяч событий). */
  async function loadKinds() {
    const map = new Map<number, string>();
    const acts = new Map<string, { tick: number; action: string }[]>();
    let after: number | undefined;
    for (let i = 0; i < 10; i++) {
      try {
        const r = await api.adminDefenceProtocolRecords(runId, { kind: 'ev', after, limit: 1000 });
        for (const x of r.items) {
          const d = x.data as { type?: string; id?: number; pest?: string; slot?: number; action?: string } | undefined;
          if (d?.type === 'spawned' && d.id !== undefined && d.pest) map.set(d.id, d.pest);
          if (d?.type === 'acted' && d.slot !== undefined && d.action) {
            const key = `${x.wave}:${d.slot}`;
            acts.set(key, [...(acts.get(key) ?? []), { tick: x.tick, action: d.action }]);
          }
        }
        if (r.next === null) break;
        after = r.next;
      } catch {
        break;
      }
    }
    kinds = map;
    acted = acts;
  }

  // Загрузка при смене партии, вкладки и отбора по волне и времени.
  $effect(() => {
    void runId;
    void kindFilter;
    void wave;
    void secFrom;
    void secTo;
    load(false);
  });
  $effect(() => {
    void runId;
    loadKinds();
  });

  // Переход от находки: нужная вкладка, волна и окно в 1 секунду до и 0,2 после.
  let lastFocus = 0;
  $effect(() => {
    if (!focus || focus.n === lastFocus) return;
    lastFocus = focus.n;
    const c = focus.code;
    tab = /^(snap|dust|fire\.snap|boss\.phase)/.test(c) ? 'snap' : /^(cmd|ban|buy|pick|reward|boost)/.test(c) ? 'cmd' : /^(shot)/.test(c) ? 'shotMade' : 'calc';
    wave = String(focus.wave);
    secFrom = String(Math.max(0, (focus.tick - 30) / 30).toFixed(1));
    secTo = String(((focus.tick + 6) / 30).toFixed(1));
    search = '';
    slot = '';
  });

  // ── Находки по строкам ──
  const byTick = $derived.by(() => {
    const m = new Map<string, ProtocolFinding[]>();
    for (const f of findings) m.set(`${f.wave}:${f.tick}`, [...(m.get(`${f.wave}:${f.tick}`) ?? []), f]);
    return m;
  });
  const titleOf = (code: string) => {
    const e = explained.find((x) => x.code === code);
    if (!e) return code;
    return $lang === 'ru' || $lang === 'uk' ? e.titleRu : e.titleEn;
  };
  const hits = (r: ProtocolRecord) => byTick.get(`${r.wave}:${r.tick}`) ?? [];
  const sevOf = (r: ProtocolRecord) => (hits(r).some((f) => f.sev === 'error') ? 'bad' : hits(r).length ? 'warn' : '');

  // ── Колонки ──
  type D = Record<string, any>; // eslint-disable-line @typescript-eslint/no-explicit-any
  /** `w` — ширина колонки по умолчанию, px. */
  type Col = { head: TranslationKey; w: number; cell: (r: ProtocolRecord, d: D) => string; num?: boolean; cls?: (d: D) => string };
  const dd = (r: ProtocolRecord): D => (r.data ?? {}) as D;

  const stepLabel = (what: string) => {
    const key = ('adminDefenceRcStep' + cap(what)) as TranslationKey;
    const v = $t(key);
    return v === key ? what : v;
  };
  /** Одна поправка расчёта словами; поправка, которая ничего не изменила, не показывается. */
  function stepText(st: D): string | null {
    const n = (x: number) => String(x);
    switch (st.what) {
      case 'versus':
        return st.arg ? stepLabel('versus').replace('{n}', (st.arg > 0 ? '+' : '') + n(st.arg)) : null;
      case 'armor':
      case 'guard':
      case 'shield':
        return st.arg ? stepLabel(st.what).replace('{n}', n(st.arg)) : null;
      case 'floor':
        return st.before !== st.after ? stepLabel('floor').replace('{n}', n(st.arg)) : null;
      default:
        return st.before !== st.after ? `${stepLabel(st.what)}: ${st.before} → ${st.after}` : null;
    }
  }
  const stepsOf = (d: D) => {
    const list = (d.steps ?? []).map(stepText).filter((x: string | null): x is string => x !== null);
    return list.length ? list.join(' · ') : $t('adminDefenceRcNoChanges');
  };
  /** Здоровье «было → стало»: ниже нуля не показывается, вместо этого пометка, что цель побита. */
  function healthText(d: D): string {
    if (d.kind === 'blocked') return $t('adminDefenceRcNoChange');
    const after = d.kind === 'damage' ? Math.max(0, d.hpAfter) : d.hpAfter;
    const down = d.kind === 'damage' && d.hpBefore > 0 && d.hpAfter <= 0;
    const mark = !down ? '' : d.to?.kind === 'pest' ? $t('adminDefenceRcDefeated') : d.to?.kind === 'work' ? $t('adminDefenceRcWorkFell') : $t('adminDefenceRcFallenCard');
    return `${d.hpBefore} → ${after}${mark ? ' · ' + mark : ''}`;
  }
  const evName = (type: string) => {
    const key = ('adminDefenceEv' + cap(type)) as TranslationKey;
    const v = $t(key);
    return v === key ? type : v;
  };
  const cmdName = (type: string) => {
    const key = ('adminDefenceCmd' + cap(type)) as TranslationKey;
    const v = $t(key);
    return v === key ? type : v;
  };
  const srcName = (s: { kind: string; id?: number } | undefined) => {
    if (!s) return '—';
    const key = ('adminDefenceRcSrc' + cap(s.kind)) as TranslationKey;
    const v = $t(key);
    return (v === key ? s.kind : v) + (s.id !== undefined ? ` #${s.id}` : '');
  };
  /** Способность карты, применённая незадолго до записи (урон способности приходит в тот же момент или чуть позже). */
  function actedFor(r: ProtocolRecord, slot: number): string {
    const list = acted.get(`${r.wave}:${slot}`) ?? [];
    for (let i = list.length - 1; i >= 0; i--) {
      if (list[i].tick <= r.tick && r.tick - list[i].tick <= 120) return N.nm('defenceAction', list[i].action);
    }
    return '';
  }
  /** Чем нанесён урон: удар, выстрел с номером, способность (какая), цепь, взрыв; у вредителей — их удар. */
  function howText(r: ProtocolRecord, d: D): string {
    if (d.kind === 'heal') {
      const a = d.by?.kind === 'fighter' ? actedFor(r, d.by.id) : '';
      return a ? `${$t('adminDefenceRcHowHeal')} (${a})` : $t('adminDefenceRcHowHeal');
    }
    const src = d.src as { kind: string; id?: number } | undefined;
    if (!src) {
      switch (d.by?.kind) {
        case 'pest':
          return $t('adminDefenceRcHowPest');
        case 'puddle':
          return $t('adminDefenceAnSrcPuddles');
        case 'work':
          return $t('adminDefenceAnSrcFire');
        case 'land':
          return $t('adminDefenceAnSrcLand');
        default:
          return '—';
      }
    }
    const label = srcName({ kind: src.kind });
    if (src.kind === 'ability') {
      const a = d.by?.kind === 'fighter' ? actedFor(r, d.by.id) : '';
      return a ? `${label}: ${a}` : label;
    }
    if (src.kind === 'chain' || src.kind === 'blast') return `${label} ${$t('adminDefenceRcOfShot')} #${src.id}`;
    return src.id !== undefined ? `${label} #${src.id}` : label;
  }
  const amountText = (d: D) => (d.kind === 'damage' ? `−${d.dealt}` : d.kind === 'heal' ? `+${d.dealt}` : '0');
  const amountClass = (d: D) => (d.kind === 'damage' ? 'dmg' : d.kind === 'heal' ? 'heal' : 'blk');
  const calcKind = (k: string) => $t(('adminDefenceRcCalc' + cap(k)) as TranslationKey);
  const sq = (d: D) => (d.squad ?? []).map((f: D) => `${f.hp}/${f.maxHp}${f.fallen ? ' ✗' : ''}`).join(' · ');
  const dustOf = (s: D | undefined) => (s ? String(s.dust) : '—');

  const COLS: Record<Tab, Col[]> = {
    calc: [
      { head: 'adminDefenceRcBy', w: 120, cell: (_r, d) => N.who(d.by, kinds) },
      { head: 'adminDefenceRcHow', w: 230, cell: (r, d) => howText(r, d) },
      { head: 'adminDefenceRcTo', w: 120, cell: (_r, d) => N.who(d.to, kinds) },
      { head: 'adminDefenceRcAmount', w: 96, num: true, cls: amountClass, cell: (_r, d) => amountText(d) },
      { head: 'adminDefenceRcBase', w: 96, num: true, cell: (_r, d) => String(d.base) },
      { head: 'adminDefenceRcSteps', w: 300, cell: (_r, d) => stepsOf(d) },
      { head: 'adminDefenceRcHealth', w: 150, cell: (_r, d) => healthText(d) },
    ],
    ev: [
      { head: 'adminDefenceRcEvent', w: 170, cell: (_r, d) => evName(d.type) },
      { head: 'adminDefenceRcDetails', w: 560, cell: (_r, d) => N.details(d) },
    ],
    snap: [
      { head: 'adminDefenceRcPhase', w: 90, cell: (_r, d) => String(d.phase) },
      { head: 'adminDefenceRcWork', w: 100, num: true, cell: (_r, d) => `${d.workHp} / ${d.workMax}` },
      { head: 'adminDefenceRcFire', w: 64, num: true, cell: (_r, d) => String(d.workFire) },
      { head: 'adminDefenceAnDust', w: 64, num: true, cell: (_r, d) => String(d.dust) },
      { head: 'adminDefenceRcCards', w: 220, cell: (_r, d) => sq(d) },
      { head: 'adminDefenceRcPests', w: 84, num: true, cell: (_r, d) => String((d.pests ?? []).length) },
      { head: 'adminDefenceRcShotsLive', w: 110, num: true, cell: (_r, d) => String(d.shots) },
      { head: 'adminDefenceRcBoosts', w: 200, cell: (_r, d) => (d.boosts ?? []).map((b: string) => N.nm('defenceBoost', b)).join(', ') || '—' },
    ],
    cmd: [
      { head: 'adminDefenceRcCommand', w: 170, cell: (_r, d) => cmdName(d.cmd?.type ?? '') },
      { head: 'adminDefenceRcDetails', w: 360, cell: (_r, d) => N.details(d.cmd ?? {}) },
      { head: 'adminDefenceRcResult', w: 150, cell: (_r, d) => (d.ok ? $t('adminDefenceRcOk') : `${$t('adminDefenceRcRefused')}: ${d.refusal ?? ''}`) },
      { head: 'adminDefenceRcDustChange', w: 100, num: true, cell: (_r, d) => `${dustOf(d.before)} → ${dustOf(d.after)}` },
    ],
    shotMade: [
      { head: 'adminDefenceRcNumber', w: 64, num: true, cell: (_r, d) => String(d.id) },
      { head: 'adminDefenceRcCard', w: 110, cell: (_r, d) => N.card(d.slot) },
      { head: 'adminDefenceRcDamage', w: 80, num: true, cell: (_r, d) => String(d.damage) },
      { head: 'adminDefenceRcPierce', w: 80, num: true, cell: (_r, d) => String(d.pierce) },
      { head: 'adminDefenceRcArea', w: 80, num: true, cell: (_r, d) => String(d.area) },
      { head: 'adminDefenceRcLeft', w: 80, num: true, cell: (_r, d) => String(d.left) },
      { head: 'adminDefenceRcSlow', w: 80, num: true, cell: (_r, d) => String(d.slow) },
      { head: 'adminDefenceRcFlags', w: 160, cell: (_r, d) => [d.frag ? $t('adminDefenceRcFrag') : '', d.boomerang ? $t('adminDefenceRcBoomerang') : ''].filter(Boolean).join(', ') || '—' },
    ],
    squad: [
      { head: 'adminDefenceRcCard', w: 110, cell: (_r, d) => N.card(d.slot) },
      { head: 'adminDefenceAnLevel', w: 70, num: true, cell: (_r, d) => String(d.level) },
      { head: 'adminDefenceRcHitStat', w: 100, num: true, cell: (_r, d) => String(d.hit) },
      { head: 'adminDefenceRcHp', w: 90, num: true, cell: (_r, d) => String(d.maxHp) },
      { head: 'adminDefenceRcArmor', w: 80, num: true, cell: (_r, d) => String(d.armor) },
      { head: 'adminDefenceRcSpellDefence', w: 110, num: true, cell: (_r, d) => String(d.spellDefence) },
      { head: 'adminDefenceRcRadius', w: 100, num: true, cell: (_r, d) => String(d.radius) },
      { head: 'adminDefenceRcPeriod', w: 100, num: true, cell: (_r, d) => String(d.period) },
      { head: 'adminDefenceRcSpeed', w: 90, num: true, cell: (_r, d) => String(d.speed) },
      { head: 'adminDefenceAnAbilities', w: 240, cell: (_r, d) => (d.actions ?? []).map((a: string) => N.nm('defenceAction', a)).join(', ') },
      { head: 'adminDefenceRcUps', w: 260, cell: (_r, d) => (d.ups ?? []).map((u: string) => N.nm('defenceUp3', u)).join(', ') || '—' },
    ],
    other: [{ head: 'adminDefenceRcDetails', w: 900, cell: (_r, d) => N.details(d) }],
  };
  const cols = $derived(COLS[rowsTab]);

  /** Карта, к которой относится запись (для отбора по карте). */
  function slotOf(r: ProtocolRecord): number | null {
    const d = dd(r);
    if (rowsTab === 'calc') {
      if (d.by?.kind === 'fighter') return d.by.id;
      if (d.to?.kind === 'fighter') return d.to.id;
      return null;
    }
    if (rowsTab === 'shotMade') return d.slot ?? null;
    if (rowsTab === 'ev' && typeof d.slot === 'number') return d.slot;
    if (rowsTab === 'cmd' && typeof d.cmd?.slot === 'number') return d.cmd.slot;
    return null;
  }
  const slotsInRows = $derived(rowsTab === 'snap' || rowsTab === 'other' || rowsTab === 'squad' ? [] : [...new Set(rows.map(slotOf).filter((x): x is number => x !== null))].sort((a, b) => a - b));

  const text = (r: ProtocolRecord) => cols.map((c) => c.cell(r, dd(r))).join(' ');
  const shown = $derived.by(() => {
    const q = search.trim().toLowerCase();
    return rows.filter((r) => {
      if (slot !== '' && slotOf(r) !== Number(slot)) return false;
      if (q && !text(r).toLowerCase().includes(q) && !JSON.stringify(r.data ?? {}).toLowerCase().includes(q)) return false;
      return true;
    });
  });
  const problems = $derived(shown.filter((r) => hits(r).length).length);

  // ── Ширина колонок: тянется за границу заголовка, запоминается по вкладкам ──
  const WIDTH_KEY = 'gotiga_defence_rc_cols';
  const MIN_W = 40;
  const BASE_W = [80, 136];
  const JSON_W = 44;
  function readSaved(): Record<string, number[]> {
    try {
      const v = JSON.parse(localStorage.getItem(WIDTH_KEY) ?? '{}');
      return v && typeof v === 'object' ? v : {};
    } catch {
      return {};
    }
  }
  let saved = $state<Record<string, number[]>>(readSaved());
  const defaults = (tb: Tab) => [...BASE_W, ...COLS[tb].map((c) => c.w), JSON_W];
  const widths = $derived.by(() => {
    const own = saved[rowsTab];
    const def = defaults(rowsTab);
    return Array.isArray(own) && own.length === def.length && own.every((x) => Number.isFinite(x)) ? own : def;
  });
  const total = $derived(widths.reduce((a, b) => a + b, 0));
  function persist() {
    try {
      localStorage.setItem(WIDTH_KEY, JSON.stringify(saved));
    } catch {
      /* без хранилища ширина просто не запоминается */
    }
  }
  function startResize(e: PointerEvent, i: number) {
    e.preventDefault();
    e.stopPropagation();
    const grip = e.currentTarget as HTMLElement;
    grip.setPointerCapture(e.pointerId);
    const x0 = e.clientX;
    const w0 = widths[i];
    const tb = rowsTab;
    const move = (ev: PointerEvent) => {
      const next = [...widths];
      next[i] = Math.max(MIN_W, Math.round(w0 + ev.clientX - x0));
      saved = { ...saved, [tb]: next };
    };
    const up = () => {
      grip.removeEventListener('pointermove', move);
      grip.removeEventListener('pointerup', up);
      grip.removeEventListener('pointercancel', up);
      persist();
    };
    grip.addEventListener('pointermove', move);
    grip.addEventListener('pointerup', up);
    grip.addEventListener('pointercancel', up);
  }
  /** Двойное нажатие на границу возвращает ширину этой колонки. */
  function resetOne(i: number) {
    const next = [...widths];
    next[i] = defaults(rowsTab)[i];
    saved = { ...saved, [rowsTab]: next };
    persist();
  }
  function resetWidths() {
    const { [rowsTab]: _gone, ...rest } = saved;
    saved = rest;
    persist();
  }

  let copied = $state<number | null>(null);
  async function copy(r: ProtocolRecord) {
    try {
      await navigator.clipboard.writeText(JSON.stringify(r.data, null, 2));
      copied = r.id;
      setTimeout(() => (copied = null), 1500);
    } catch {
      flash('JSON');
    }
  }

  function toggle(id: number) {
    const s = new Set(open);
    if (s.has(id)) s.delete(id);
    else s.add(id);
    open = s;
  }

  function csv() {
    const head = [$t('adminDefenceProtocolWave'), $t('adminDefenceRcTime'), $t('adminDefenceProtocolStep'), ...cols.map((c) => $t(c.head))];
    const lines = [csvLine(head)];
    for (const r of shown) lines.push(csvLine([String(r.wave + 1), clock(r.tick), String(r.tick), ...cols.map((c) => c.cell(r, dd(r)))]));
    const blob = new Blob(['﻿' + lines.join('\n')], { type: 'text/csv;charset=utf-8' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = `defence-${runId}-${kindFilter}.csv`;
    a.click();
    URL.revokeObjectURL(url);
  }

  function reset() {
    wave = '';
    secFrom = '';
    secTo = '';
    search = '';
    slot = '';
  }
</script>

<div class="rc">
  <div class="tabs" role="tablist">
    {#each TABS as [id, key] (id)}
      <button type="button" role="tab" aria-selected={tab === id} class:on={tab === id} onclick={() => { tab = id; slot = ''; }}>{$t(key)}</button>
    {/each}
  </div>

  <div class="filters">
    <label>{$t('adminDefenceProtocolWave')} <input type="number" min="1" value={wave === '' ? '' : Number(wave) + 1} oninput={(e) => (wave = e.currentTarget.value === '' ? '' : String(Number(e.currentTarget.value) - 1))} /></label>
    <label>{$t('adminDefenceRcFromSec')} <input type="number" min="0" step="0.5" bind:value={secFrom} /></label>
    <label>{$t('adminDefenceRcToSec')} <input type="number" min="0" step="0.5" bind:value={secTo} /></label>
    {#if tab === 'other'}
      <label>
        {$t('adminDefenceProtocolKind')}
        <select bind:value={otherKind}>
          {#each OTHER_KINDS as k (k)}<option value={k}>{k}</option>{/each}
        </select>
      </label>
    {/if}
    {#if slotsInRows.length}
      <label>
        {$t('adminDefenceRcCard')}
        <select bind:value={slot}>
          <option value="">{$t('adminDefenceProtocolAnyKind')}</option>
          {#each slotsInRows as s (s)}<option value={String(s)}>{N.card(s)}</option>{/each}
        </select>
      </label>
    {/if}
    <label class="wide">{$t('adminDefenceRcSearch')} <input type="search" bind:value={search} placeholder={$t('adminDefenceRcSearchHint')} /></label>
    <button type="button" onclick={reset}>{$t('adminDefenceRcReset')}</button>
    <button type="button" onclick={resetWidths}>{$t('adminDefenceRcResetWidths')}</button>
    <button type="button" onclick={csv} disabled={!shown.length}>{$t('adminDefenceRcCsv')}</button>
  </div>

  <p class="count">
    {$t('adminDefenceRcShown').replace('{n}', String(shown.length)).replace('{m}', String(rows.length))}
    {#if problems}<span class="bad"> · {$t('adminDefenceRcProblems').replace('{n}', String(problems))}</span>{/if}
    {#if loading}<span> · {$t('adminDefenceProtocolBusy')}</span>{/if}
  </p>

  {#if rowsTab === 'calc'}<p class="hint">{$t('adminDefenceRcHintCalc')}</p>{/if}

  {#if loaded && !rows.length && !loading}
    <p class="none">{$t('adminDefenceRcEmpty')}</p>
  {:else if shown.length}
    <div class="scroll">
      <table class="dtable" style="width: {total}px">
        <colgroup>
          {#each widths as w, i (i)}<col style="width: {w}px" />{/each}
        </colgroup>
        <thead>
          <tr>
            {#each [{ head: 'adminDefenceProtocolWave', num: false }, { head: 'adminDefenceRcTime', num: false }, ...cols, { head: 'adminDefenceRcJson', num: false }] as c, i (i)}
              <th class:num={c.num} class:stick={i < 2} style={i === 1 ? `left: ${widths[0]}px` : i === 0 ? 'left: 0' : ''} title={$t(c.head as TranslationKey)}>
                <span class="hd">{$t(c.head as TranslationKey)}</span>
                <span class="grip" role="separator" aria-orientation="vertical" aria-label={$t('adminDefenceRcResizeHint')} title={$t('adminDefenceRcResizeHint')} onpointerdown={(e) => startResize(e, i)} ondblclick={() => resetOne(i)}></span>
              </th>
            {/each}
          </tr>
        </thead>
        <tbody>
          {#each shown as r (r.id)}
            <tr class={sevOf(r)}>
              <td class="stick s0">{r.wave + 1}</td>
              <td class="stick s1" style="left: {widths[0]}px" title={`${$t('adminDefenceProtocolStep')} ${r.tick}`}>{clock(r.tick)}</td>
              {#each cols as c (c.head)}<td class:num={c.num} class="cell {c.cls ? c.cls(dd(r)) : ''}">{c.cell(r, dd(r))}</td>{/each}
              <td class="jsoncell"><button type="button" class="mini" aria-expanded={open.has(r.id)} onclick={() => toggle(r.id)}>{open.has(r.id) ? '▾' : '▸'}</button></td>
            </tr>
            {#if hits(r).length}
              <tr class="note {sevOf(r)}">
                <td colspan={cols.length + 3}>
                  {#each hits(r) as f, i (i)}
                    <div><b>{titleOf(f.code)}</b> · <code>{f.code}</code> — {f.msg}</div>
                  {/each}
                </td>
              </tr>
            {/if}
            {#if open.has(r.id)}
              <tr class="json">
                <td colspan={cols.length + 3}>
                  <div class="jbar"><button type="button" class="mini" onclick={() => copy(r)}>{copied === r.id ? $t('adminDefenceRcCopied') : $t('adminDefenceRcCopy')}</button></div>
                  <pre class="jv">{@html jsonHtml(r.data)}</pre>
                </td>
              </tr>
            {/if}
          {/each}
        </tbody>
      </table>
    </div>
  {/if}
  {#if next !== null}<button type="button" onclick={() => load(true)} disabled={loading}>{$t('adminDefenceProtocolMore')}</button>{/if}
</div>

<style>
  .rc {
    display: grid;
    gap: 0.5rem;
  }
  .tabs {
    display: flex;
    flex-wrap: wrap;
    gap: 0.3rem;
  }
  button {
    padding: 0.3rem 0.7rem;
    border: 1px solid #d8c6b1;
    background: #fffaf2;
    cursor: pointer;
    font: inherit;
    font-size: 0.78rem;
  }
  button.on {
    background: #34251c;
    color: #f8f1e7;
    border-color: #34251c;
  }
  button:disabled {
    opacity: 0.5;
    cursor: default;
  }
  button.mini {
    padding: 0 0.4rem;
  }
  .filters {
    display: flex;
    flex-wrap: wrap;
    gap: 0.6rem;
    align-items: end;
  }
  .filters label {
    display: grid;
    gap: 0.15rem;
    font-size: 0.72rem;
    color: #8a6a55;
  }
  .filters input,
  .filters select {
    padding: 0.25rem 0.4rem;
    border: 1px solid #d8c6b1;
    background: #fff;
    width: 6rem;
    font-size: 0.8rem;
  }
  .filters .wide input {
    width: 14rem;
  }
  .count {
    margin: 0;
    font-size: 0.78rem;
    color: #8a6a55;
  }
  .none {
    color: #8a6a55;
    font-size: 0.85rem;
  }
  .scroll {
    overflow: auto;
    max-height: 70vh;
    border: 1px solid #d8c6b1;
  }
  .dtable {
    table-layout: fixed;
    /* Раздельные границы: у закреплённых ячеек они часть ячейки, иначе сквозь них просвечивает соседний текст. */
    border-collapse: separate;
    border-spacing: 0;
    font-size: 0.78rem;
  }
  .dtable th {
    position: sticky;
    top: 0;
    z-index: 1;
    background: #f4e9d8;
    color: #6f3b24;
    font-weight: normal;
    font-size: 0.7rem;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    text-align: left;
    padding: 0.4rem 0.6rem;
    border-bottom: 2px solid #d8c6b1;
    border-right: 1px solid #d8c6b1;
    overflow: hidden;
  }
  .dtable th .hd {
    display: block;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .dtable th.num {
    text-align: right;
  }
  .grip {
    position: absolute;
    top: 0;
    right: 0;
    bottom: 0;
    width: 8px;
    cursor: col-resize;
    touch-action: none;
  }
  .grip:hover,
  .grip:active {
    background: rgba(111, 59, 36, 0.25);
  }
  .dtable td {
    padding: 0.3rem 0.6rem;
    border-bottom: 1px solid #ecdfce;
    border-right: 1px solid #ecdfce;
    vertical-align: top;
    overflow-wrap: anywhere;
  }
  .dtable tbody tr {
    background: #fffaf2;
  }
  .dtable tbody tr:nth-child(even):not(.bad):not(.warn):not(.note):not(.json) {
    background: #fcf7ef;
  }
  .dtable tbody tr:hover:not(.note):not(.json) {
    background: #f7ecda;
  }
  .num {
    text-align: right;
    font-variant-numeric: tabular-nums;
  }
  .jsoncell {
    text-align: center;
  }
  /* Волна и время всегда на виду при прокрутке вправо. */
  .dtable td.stick {
    position: sticky;
    background-color: #fffaf2;
    z-index: 1;
    font-variant-numeric: tabular-nums;
  }
  .dtable tbody tr:nth-child(even) td.stick {
    background-color: #fcf7ef;
  }
  .dtable tbody tr.bad td.stick {
    background-color: #fbeae4;
  }
  .dtable tbody tr.warn td.stick {
    background-color: #fbf3df;
  }
  .dtable tbody tr:hover td.stick {
    background-color: #f7ecda;
  }
  .dtable td.s0 {
    left: 0;
  }
  .dtable td.s1 {
    box-shadow: 2px 0 0 #d8c6b1;
  }
  .dtable th.stick {
    z-index: 3;
  }
  .dtable td.dmg {
    color: #a3361a;
    font-weight: 600;
  }
  .dtable td.heal {
    color: #2f6b3a;
    font-weight: 600;
  }
  .dtable td.blk {
    color: #8a6a55;
  }
  tr.bad > td:first-child {
    box-shadow: inset 4px 0 0 #a3361a;
  }
  tr.warn > td:first-child {
    box-shadow: inset 4px 0 0 #b9852b;
  }
  tr.bad {
    background: #fbeae4;
  }
  tr.warn {
    background: #fbf3df;
  }
  tr.note td {
    font-size: 0.74rem;
    padding-left: 1.2rem;
  }
  .hint {
    margin: 0;
    font-size: 0.76rem;
    color: #6f3b24;
    background: #f4e9d8;
    padding: 0.4rem 0.6rem;
  }
  tr.json td {
    background: #1f1a17;
    padding: 0.4rem 0.8rem;
    overflow: hidden;
  }
  .jbar {
    display: flex;
    justify-content: flex-end;
  }
  .jbar button {
    background: #3a312b;
    color: #e8dccb;
    border-color: #5a4a3e;
  }
  pre.jv {
    margin: 0.2rem 0 0;
    max-height: 22rem;
    overflow: auto;
    white-space: pre;
    tab-size: 2;
    font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, 'Liberation Mono', monospace;
    font-size: 0.78rem;
    line-height: 1.5;
    color: #e8dccb;
  }
  pre.jv :global(.jk) {
    color: #e6a97a;
  }
  pre.jv :global(.js) {
    color: #a9d18e;
  }
  pre.jv :global(.jn) {
    color: #8fc1e8;
  }
  pre.jv :global(.jb) {
    color: #d79cd0;
  }
  pre.jv :global(.jz) {
    color: #9a8d80;
  }
  .count .bad {
    color: #a3361a;
  }
</style>
