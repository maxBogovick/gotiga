<script lang="ts">
  // Вкладка «Эффекты ударов». Порядок работы человека: выбрать карту, выбрать ей вид
  // удара, подправить. Слева карты, в середине предпросмотр и выбор вида, справа
  // настройка. Правка общего вида сама делает копию для этой карты, поэтому чужие
  // карты не меняются. Виды, которые автор сохранил («Мои виды»), живут отдельно;
  // остальные пропадают, когда их никто не берёт. В игру всё попадает после «Сохранить».
  import { onMount, tick } from 'svelte';
  import { t, lang, type TranslationKey } from '$lib/i18n';
  import { api, ApiError } from '$lib/api';
  import type { BattleCard } from '$lib/types/api';
  import type { FxPreset } from '$lib/defence/types';
  import type { FxLevel } from '$lib/defence/fx';
  import { type Act, type LibraryEntry, BUILT_IN_SOUNDS, IMPACT_KINDS, LIBRARY, MUZZLE_KINDS, PROJECTILE_KINDS, defaultFor, fromLibrary, newPreset, randomPreset } from '$lib/defence/attackfx';
  import { sfx } from '$lib/sfx';
  import { cardTitle } from '$lib/defence/ui/view';
  import EffectPreview from './EffectPreview.svelte';
  import PresetThumb from './PresetThumb.svelte';
  import FxDialog from './FxDialog.svelte';

  let {
    presets,
    cardFx,
    raceFx,
    cards,
    allSlugs,
    images,
    busy,
    active,
    onsave,
    ondirty,
    flash,
  }: {
    presets: FxPreset[];
    cardFx: Record<string, string>;
    raceFx: Record<string, string>;
    cards: BattleCard[];
    /** Слаги всех карт: назначения для удалённых карт при сохранении убираются. */
    allSlugs: Set<string>;
    images: Record<string, string>;
    busy: boolean;
    /** Вкладка открыта: горячие клавиши работают только тогда. */
    active: boolean;
    onsave: (presets: FxPreset[], cardFx: Record<string, string>, raceFx: Record<string, string>) => Promise<void>;
    ondirty: (dirty: boolean) => void;
    flash: (m: string, ms?: number) => void;
  } = $props();

  type Tab = 'projectile' | 'muzzle' | 'impact' | 'sound';
  const TABS: [Tab, TranslationKey][] = [
    ['projectile', 'adminFxTabProjectile'],
    ['muzzle', 'adminFxTabMuzzle'],
    ['impact', 'adminFxTabImpact'],
    ['sound', 'adminFxTabSound'],
  ];
  const LEVELS: FxLevel[] = ['min', 'norm', 'full'];
  const KEY_RECENT = 'gotiga_fx_recent';
  const KEY_LEVEL = 'gotiga_fx_level';
  const HEX = /^#[0-9a-fA-F]{6}$/;

  const own = <T,>(v: T): T => JSON.parse(JSON.stringify(v));
  let draft = $state<FxPreset[]>(own(presets));
  let assign = $state<Record<string, string>>({ ...cardFx });
  let byRace = $state<Record<string, string>>({ ...raceFx });
  let slug = $state('');
  let selected = $state<string[]>([]);
  let tab = $state<Tab>('projectile');
  let query = $state('');
  let raceFilter = $state('');
  let hover = $state<FxPreset | null>(null);
  let lookQuery = $state('');
  let lookKind = $state('');
  let applied = $state<string | null>(null);
  let appliedTimer: ReturnType<typeof setTimeout> | undefined;
  let dialog = $state<null | 'looks' | 'races'>(null);
  let naming = $state(false);
  let lookName = $state('');
  let importText = $state('');
  let loop = $state(true);
  let slow = $state(false);
  let sound = $state(true);
  let level = $state<FxLevel>('norm');
  let recent = $state<string[]>([]);
  let preview = $state<{ fire: (a: Act) => void }>();

  onMount(() => {
    try {
      recent = JSON.parse(localStorage.getItem(KEY_RECENT) ?? '[]');
      const l = localStorage.getItem(KEY_LEVEL);
      if (l === 'min' || l === 'norm' || l === 'full') level = l;
    } catch {
      // Хранилище закрыто — настройки страницы живут до перезагрузки.
    }
  });
  $effect(() => {
    if (!slug && cards[0]) slug = cards[0].slug;
  });
  $effect(() => {
    try {
      localStorage.setItem(KEY_LEVEL, level);
    } catch {
      // см. выше
    }
  });

  // ── Что у карты сейчас ─────────────────────────────────────────────────────
  const name = (c: BattleCard | undefined) => (c ? cardTitle(c, $lang) : '');
  const raceName = (c: BattleCard) => (($lang === 'ru' || $lang === 'uk' ? c.raceNameRu : c.raceNameEn) ?? c.raceNameEn ?? '');
  const byId = (id: string | undefined) => (id ? draft.find((p) => p.id === id) : undefined);
  /** Вид карты: свой, по расе или вид по умолчанию. */
  const lookOf = (c: BattleCard | undefined): FxPreset => byId(c ? assign[c.slug] : undefined) ?? byId(c?.raceId ? byRace[c.raceId] : undefined) ?? defaultFor(c);
  const card = $derived(cards.find((c) => c.slug === slug));
  const current = $derived(lookOf(card));
  const shown = $derived(hover ?? current);
  const hasOwn = $derived(!!byId(assign[slug]));
  const usedBy = (id: string) => Object.values(assign).filter((x) => x === id).length;
  const usedAny = (id: string) => usedBy(id) + Object.values(byRace).filter((x) => x === id).length;
  const mine = $derived(draft.filter((p) => p.mine));
  const dirty = $derived(
    JSON.stringify(draft) !== JSON.stringify(presets) || JSON.stringify(assign) !== JSON.stringify(cardFx) || JSON.stringify(byRace) !== JSON.stringify(raceFx),
  );
  $effect(() => ondirty(dirty));
  const rows = $derived(
    cards.filter((c) => (!raceFilter || c.raceId === raceFilter) && (!query.trim() || name(c).toLowerCase().includes(query.trim().toLowerCase()))),
  );
  const races = $derived.by(() => {
    const m = new Map<string, string>();
    for (const c of cards) if (c.raceId) m.set(c.raceId, raceName(c) || c.raceId);
    return [...m.entries()];
  });
  const libName = (e: LibraryEntry) => ($lang === 'ru' || $lang === 'uk' ? e.ru : e.en);
  // ── Галерея готовых видов ──────────────────────────────────────────────────
  /** Виды в галерее: по стихии снаряда и по тексту поиска. */
  const gallery = $derived.by(() => {
    const q = lookQuery.trim().toLowerCase();
    return LIBRARY.filter((e) => (!lookKind || e.preset.projectile.kind === lookKind) && (!q || libName(e).toLowerCase().includes(q)));
  });
  const stripLook = (p: FxPreset) => JSON.stringify({ ...p, id: '', name: '', mine: false });
  /** Какой готовый вид сейчас у карты (если она его не правила). */
  const activeLib = $derived(LIBRARY.find((e) => stripLook(e.preset) === stripLook(current))?.id ?? '');
  /** Выбор в галерее: вид применяется, выстрел сразу проигрывается, отмена под рукой. */
  async function chooseLook(e: LibraryEntry) {
    applyLibrary(e);
    applied = libName(e);
    clearTimeout(appliedTimer);
    appliedTimer = setTimeout(() => (applied = null), 7000);
    await tick();
    preview?.fire('shot');
  }
  function undoApplied() {
    undo();
    applied = null;
  }
  function gridKeys(e: KeyboardEvent) {
    const step: Record<string, number> = { ArrowRight: 1, ArrowLeft: -1, ArrowDown: 0, ArrowUp: 0 };
    if (!(e.key in step)) return;
    const grid = e.currentTarget as HTMLElement;
    const tiles = [...grid.querySelectorAll<HTMLButtonElement>('button.look')];
    const i = tiles.indexOf(document.activeElement as HTMLButtonElement);
    if (i < 0) return;
    const cols = getComputedStyle(grid).gridTemplateColumns.split(' ').length || 1;
    const d = e.key === 'ArrowDown' ? cols : e.key === 'ArrowUp' ? -cols : step[e.key];
    const next = tiles[i + d];
    if (!next) return;
    e.preventDefault();
    next.focus();
  }

  // ── История правок ─────────────────────────────────────────────────────────
  type Snap = { d: FxPreset[]; a: Record<string, string>; r: Record<string, string> };
  let undoStack = $state<string[]>([]);
  let redoStack = $state<string[]>([]);
  let lastEdit = 0;
  const frame = (): string => JSON.stringify({ d: draft, a: assign, r: byRace } satisfies Snap);
  function snap() {
    const f = frame();
    if (undoStack[undoStack.length - 1] !== f) undoStack = [...undoStack.slice(-79), f];
    redoStack = [];
  }
  /** Правка слайдера идёт потоком: один шаг истории на серию правок. */
  function snapSoft() {
    const n = Date.now();
    if (n - lastEdit > 700) snap();
    lastEdit = n;
  }
  function restoreFrame(f: string) {
    const s: Snap = JSON.parse(f);
    draft = s.d;
    assign = s.a;
    byRace = s.r;
  }
  function undo() {
    const f = undoStack[undoStack.length - 1];
    if (!f) return;
    redoStack = [...redoStack, frame()];
    undoStack = undoStack.slice(0, -1);
    restoreFrame(f);
  }
  function redo() {
    const f = redoStack[redoStack.length - 1];
    if (!f) return;
    undoStack = [...undoStack, frame()];
    redoStack = redoStack.slice(0, -1);
    restoreFrame(f);
  }
  export function setDraft(p: FxPreset[], c: Record<string, string>, r: Record<string, string> = {}) {
    snap();
    draft = own(p);
    assign = { ...c };
    byRace = { ...r };
  }

  // ── Действия ───────────────────────────────────────────────────────────────
  const uid = () => `fx${Date.now().toString(36)}${Math.floor(Math.random() * 1296).toString(36)}`;
  /** Виды, которые никто не берёт и автор не сохранил, пропадают. */
  function prune() {
    const keep = draft.filter((p) => p.mine || usedAny(p.id) > 0);
    if (keep.length !== draft.length) draft = keep;
  }
  const full = () => draft.length >= 60 && (flash($t('adminFxFull')), true);

  function pickCard(s: string) {
    slug = s;
    hover = null;
    naming = false;
  }
  /** Готовый вид карте: свой вид карты заменяется, чужого не касаемся. */
  function applyLibrary(e: LibraryEntry) {
    if (!card) return;
    snap();
    const cur = byId(assign[slug]);
    const reuse = !!cur && !cur.mine && usedAny(cur.id) === 1;
    const fresh = fromLibrary(e, reuse ? cur!.id : uid(), $lang);
    fresh.name = name(card);
    draft = reuse ? draft.map((p) => (p.id === cur!.id ? fresh : p)) : [...draft, fresh];
    assign = { ...assign, [slug]: fresh.id };
    hover = null;
    prune();
  }
  /** Вид из «Мои виды» карте: общий, правка сама сделает копию. */
  function applyMine(p: FxPreset) {
    snap();
    assign = { ...assign, [slug]: p.id };
    hover = null;
    prune();
  }
  /** Вид, который можно править: свой у этой карты или его копия. */
  function ownLook(): FxPreset | undefined {
    const cur = byId(assign[slug]);
    if (cur && !cur.mine && usedAny(cur.id) === 1) return cur;
    if (full()) return undefined;
    const copy: FxPreset = { ...own(current), id: uid(), name: name(card), mine: false };
    const shared = !!cur && (cur.mine || usedAny(cur.id) > 1);
    draft = [...draft, copy];
    assign = { ...assign, [slug]: copy.id };
    prune();
    if (shared) flash($t('adminFxCopiedLook'));
    return byId(copy.id);
  }
  const edit = (fn: (p: FxPreset) => void) => {
    snapSoft();
    const p = ownLook();
    if (p) fn(p);
  };
  function shuffle() {
    edit((p) => {
      const n = randomPreset(own(p), { sound: true });
      p.projectile = n.projectile;
      p.muzzle = n.muzzle;
      p.impact = n.impact;
    });
  }
  function saveLook() {
    const n = lookName.trim();
    if (!n || full()) return;
    snap();
    const p: FxPreset = { ...own(current), id: uid(), name: n.slice(0, 60), mine: true };
    draft = [...draft, p];
    naming = false;
    lookName = '';
    flash($t('adminFxLookSaved').replace('{name}', p.name));
  }
  /** Вид этой карты — выбранным: он общий, правка у каждой сама сделает копию. */
  function applyToSelected() {
    const targets = selected.filter((s) => s !== slug);
    if (!targets.length || !card) return;
    snap();
    let id = assign[slug];
    if (!byId(id)) {
      if (full()) return;
      const p: FxPreset = { ...own(current), id: uid(), name: name(card), mine: false };
      draft = [...draft, p];
      id = p.id;
    }
    const next = { ...assign, [slug]: id };
    for (const s of targets) next[s] = id;
    assign = next;
    flash($t('adminFxAssigned').replace('{n}', String(targets.length)));
    selected = [];
    prune();
  }
  function clearOwn() {
    snap();
    assign = Object.fromEntries(Object.entries(assign).filter(([k]) => k !== slug));
    prune();
  }
  function toggle(s: string) {
    selected = selected.includes(s) ? selected.filter((x) => x !== s) : [...selected, s];
  }
  function setRace(raceId: string, value: string) {
    snap();
    let id = value;
    if (value.startsWith('l:')) {
      const e = LIBRARY.find((x) => x.id === value.slice(2));
      if (!e || full()) return;
      const p = fromLibrary(e, uid(), $lang);
      draft = [...draft, p];
      id = p.id;
    }
    byRace = id ? { ...byRace, [raceId]: id } : Object.fromEntries(Object.entries(byRace).filter(([k]) => k !== raceId));
    prune();
  }
  function removeMine(p: FxPreset) {
    snap();
    const id = p.id;
    draft = draft.filter((x) => x.id !== id);
    assign = Object.fromEntries(Object.entries(assign).filter(([, v]) => v !== id));
    byRace = Object.fromEntries(Object.entries(byRace).filter(([, v]) => v !== id));
    prune();
  }
  async function copyJson() {
    const { id: _id, mine: _m, ...rest } = own(current);
    try {
      await navigator.clipboard.writeText(JSON.stringify(rest, null, 2));
      flash($t('adminFxCopied'));
    } catch {
      flash($t('adminFxCopyFailed'));
    }
  }
  function importJson() {
    try {
      const raw = JSON.parse(importText);
      if (!raw || typeof raw !== 'object' || !raw.projectile) throw new Error('shape');
      const base = newPreset(uid(), String(raw.name ?? name(card)));
      const merged: FxPreset = { ...base, ...raw, id: base.id, mine: true, projectile: { ...base.projectile, ...raw.projectile }, muzzle: { ...base.muzzle, ...raw.muzzle }, impact: { ...base.impact, ...raw.impact }, sound: { ...base.sound, ...raw.sound }, throw: { ...base.throw, ...raw.throw }, area: { ...base.area, ...raw.area }, special: { ...base.special, ...raw.special } };
      if (full()) return;
      snap();
      draft = [...draft, merged];
      importText = '';
      flash($t('adminFxLookSaved').replace('{name}', merged.name));
    } catch {
      flash($t('adminFxImportBad'));
    }
  }

  async function upload(role: 'shot' | 'hit', file: File | undefined) {
    if (!file) return;
    if (!/\.(mp3|ogg|wav)$/i.test(file.name)) return flash($t('adminFxSoundType'));
    if (file.size > 400 * 1024) return flash($t('adminFxSoundBig'));
    try {
      const res = await api.adminUploadDefenceSound(file);
      edit((p) => (p.sound[role] = res.path));
    } catch (err) {
      flash(err instanceof ApiError ? err.message : String(err));
    }
  }
  const isBuiltIn = (v: string) => (BUILT_IN_SOUNDS as readonly string[]).includes(v);
  const soundMode = (v: string) => (v === '' ? '' : isBuiltIn(v) ? v : 'own');
  const label = (kind: string, muzzle = false) => (kind === '' ? $t('adminFxInherit') : $t(`adminFxK_${muzzle && kind === 'burst' ? 'rays' : kind}` as TranslationKey));
  const play = (role: 'shot' | 'hit') => sfx.fx(current.sound[role], role === 'shot' ? () => sfx.shot() : () => sfx.hit(true, 'mouse'), `listen-${role}`, current.sound.volume);
  const kindLook = (k: FxPreset['projectile']['kind']): FxPreset => ({ ...current, projectile: { ...current.projectile, kind: k }, id: 'k' });

  function remember(c: string) {
    if (!HEX.test(c)) return;
    recent = [c, ...recent.filter((x) => x !== c)].slice(0, 6);
    try {
      localStorage.setItem(KEY_RECENT, JSON.stringify(recent));
    } catch {
      // Недавние цвета живут до перезагрузки.
    }
  }

  function save() {
    prune();
    const slugs = allSlugs.size ? allSlugs : new Set(cards.map((c) => c.slug));
    const a = Object.fromEntries(Object.entries(assign).filter(([k]) => slugs.has(k)));
    return onsave(own(draft), a, own(byRace));
  }

  function keys(e: KeyboardEvent) {
    if (!active || dialog) return;
    const el = e.target as HTMLElement | null;
    const typing = !!el && (el.tagName === 'TEXTAREA' || (el.tagName === 'INPUT' && ['text', 'number'].includes((el as HTMLInputElement).type)) || el.tagName === 'SELECT');
    if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'z' && !typing) {
      e.preventDefault();
      if (e.shiftKey) redo();
      else undo();
      return;
    }
    if (typing || e.metaKey || e.ctrlKey || e.altKey) return;
    if (e.code === 'KeyR' && card) {
      e.preventDefault();
      shuffle();
      return;
    }
    const acts: Record<string, Act> = { ' ': 'shot', '1': 'shot', '2': 'throw', '3': 'area', '4': 'special' };
    const act = acts[e.key];
    if (!act) return;
    if (e.key === ' ' && el?.tagName === 'BUTTON') return;
    e.preventDefault();
    preview?.fire(act);
  }
</script>

<svelte:window onkeydown={keys} />

{#snippet slider(title: TranslationKey, value: number, min: number, max: number, set: (v: number) => void, autoZero = false)}
  <div class="row">
    <span>{$t(title)}</span>
    <input type="range" {min} {max} {value} aria-label={$t(title)} oninput={(e) => set(Number(e.currentTarget.value))} />
    <input type="number" class="num" {min} {max} {value} aria-label={$t(title)} oninput={(e) => set(Math.max(min, Math.min(max, Number(e.currentTarget.value) || 0)))} />
    {#if autoZero && value === 0}<small class="auto">{$t('adminFxAuto0')}</small>{/if}
  </div>
{/snippet}
{#snippet color(title: TranslationKey, value: string, set: (v: string) => void, swatches = false)}
  <div class="row">
    <span>{$t(title)}</span>
    <div class="colors">
      <input type="color" value={HEX.test(value) ? value : '#000000'} aria-label={$t(title)} oninput={(e) => set(e.currentTarget.value)} onchange={(e) => remember(e.currentTarget.value)} />
      <input type="text" class="hex" maxlength="7" {value} aria-label={$t(title)} oninput={(e) => HEX.test(e.currentTarget.value) && set(e.currentTarget.value)} />
      {#if swatches}
        {#each recent as c (c)}<button type="button" class="sw" style="background:{c}" title={c} aria-label={c} onclick={() => set(c)}></button>{/each}
      {/if}
    </div>
  </div>
{/snippet}
{#snippet kindsRow(kinds: readonly string[], now: string, set: (k: string) => void, muzzle = false)}
  <div class="kinds">
    {#each kinds as k (k)}
      <button type="button" class:on={now === k} onclick={() => set(k)}>{label(k, muzzle)}</button>
    {/each}
  </div>
{/snippet}

<div class="fx">
  <header class="top">
    <span class="state" class:dirty>{dirty ? $t('adminFxUnsaved') : $t('adminFxSavedState')}</span>
    <div class="bar">
      <button type="button" class="ghost" onclick={undo} disabled={!undoStack.length} title="Ctrl+Z" aria-label={$t('adminFxUndo')}>↶</button>
      <button type="button" class="ghost" onclick={redo} disabled={!redoStack.length} title="Ctrl+Shift+Z" aria-label={$t('adminFxRedo')}>↷</button>
      {#if dirty}<button type="button" class="ghost" onclick={() => setDraft(presets, cardFx, raceFx)}>{$t('adminFxRevert')}</button>{/if}
      <button type="button" class="save" disabled={busy || !dirty} onclick={save}>{$t('adminDefenceSave')}</button>
    </div>
  </header>

  <div class="cols">
    <aside class="cards">
      <input type="text" placeholder={$t('adminFxSearch')} bind:value={query} aria-label={$t('adminFxSearch')} />
      <select bind:value={raceFilter} aria-label={$t('adminFxRaceCol')}>
        <option value="">{$t('adminFxAllRaces')}</option>
        {#each races as [id, n] (id)}<option value={id}>{n}</option>{/each}
      </select>
      <ul class="list">
        {#each rows as c (c.slug)}
          <li class:on={c.slug === slug}>
            <input type="checkbox" checked={selected.includes(c.slug)} aria-label={name(c)} onchange={() => toggle(c.slug)} />
            <button type="button" class="pick" onclick={() => pickCard(c.slug)}>
              <span class="mini"><PresetThumb preset={lookOf(c)} /></span>
              <span class="nm">{name(c)}</span>
              <small>{assign[c.slug] ? $t('adminFxOwn') : $t('adminFxAutoShort')}</small>
            </button>
          </li>
        {:else}
          <li class="none">{$t('adminFxNoCards')}</li>
        {/each}
      </ul>
      {#if selected.length}
        <div class="bulk">
          <button type="button" class="strong" onclick={applyToSelected} disabled={!selected.some((s) => s !== slug)}>{$t('adminFxApplyToSelected').replace('{n}', String(selected.filter((s) => s !== slug).length))}</button>
          <button type="button" class="ghost" onclick={() => (selected = [])}>{$t('adminFxClearSel')}</button>
        </div>
      {:else}
        <p class="hint">{$t('adminFxSelectHint')}</p>
      {/if}
      <button type="button" onclick={() => (dialog = 'races')}>{$t('adminFxRacesBtn')}</button>
    </aside>

    <main class="main">
      <h3 class="title">{$t('adminFxLookOf').replace('{name}', name(card))}</h3>
      {#if !cards.length}
        <p class="hint">{$t('adminFxNoCards')}</p>
      {:else}
        <div class="two">
          <div class="left">
          <div class="pin">
            <EffectPreview bind:this={preview} preset={shown} {card} {images} {level} {loop} {slow} {sound} />
            <div class="acts">
              <button type="button" onclick={() => preview?.fire('shot')}>{$t('adminFxShot')}</button>
              <button type="button" onclick={() => preview?.fire('throw')}>{$t('adminFxThrow')}</button>
              <button type="button" onclick={() => preview?.fire('area')}>{$t('adminFxArea')}</button>
              <button type="button" onclick={() => preview?.fire('special')}>{$t('adminFxSpecial')}</button>
              <button type="button" onclick={() => (loop = !loop)}>{loop ? $t('adminFxStop') : $t('adminFxStart')}</button>
            </div>
            <details class="opts">
              <summary>{$t('adminFxPreviewMenu')}</summary>
              <div class="optrow">
                <label><input type="checkbox" bind:checked={loop} /> {$t('adminFxLoop')}</label>
                <label><input type="checkbox" bind:checked={slow} /> {$t('adminFxSlow')}</label>
                <label><input type="checkbox" bind:checked={sound} /> {$t('adminFxSoundOn')}</label>
                <label>
                  {$t('adminFxLevel')}
                  <select bind:value={level}>
                    {#each LEVELS as l (l)}<option value={l}>{$t(`adminFxLevel_${l}` as TranslationKey)}</option>{/each}
                  </select>
                </label>
              </div>
              <p class="hint">{$t('adminFxHotkeys')}</p>
            </details>

          </div>
          <div class="choose">
            <h4>{$t('adminFxPickLook')}</h4>
            <p class="cur">
              <span>{$t('adminFxNow')}:</span>
              <b>{hasOwn ? current.name : $t('adminFxAuto')}</b>
              {#if activeLib}<small>{$t('adminFxReady')}</small>{:else if hasOwn}<small>{$t('adminFxEdited')}</small>{/if}
            </p>
            <input type="text" placeholder={$t('adminFxLookSearch')} bind:value={lookQuery} aria-label={$t('adminFxLookSearch')} />
            <div class="chips" role="group">
              <button type="button" class:on={lookKind === ''} onclick={() => (lookKind = '')}>{$t('adminFxFilterAll')}</button>
              {#each PROJECTILE_KINDS as k (k)}
                <button type="button" class:on={lookKind === k} onclick={() => (lookKind = lookKind === k ? '' : k)}>{label(k)}</button>
              {/each}
            </div>
            <div class="looks" onmouseleave={() => (hover = null)} onkeydown={gridKeys} role="presentation">
              {#each gallery as e (e.id)}
                <button type="button" class="look" class:now={activeLib === e.id} onmouseenter={() => (hover = e.preset)} onfocus={() => (hover = e.preset)} onblur={() => (hover = null)} onclick={() => chooseLook(e)} title={libName(e)}>
                  <PresetThumb preset={e.preset} />
                  <span>{libName(e)}</span>
                </button>
              {:else}
                <p class="hint wide">{$t('adminFxNoLooks')}</p>
              {/each}
            </div>
            {#if applied}
              <div class="undo" role="status">
                <span>{$t('adminFxApplied').replace('{name}', applied)}</span>
                <button type="button" class="strong" onclick={undoApplied} disabled={!undoStack.length}>{$t('adminFxUndoShort')}</button>
              </div>
            {/if}
            <div class="bar">
              <button type="button" onclick={shuffle}>{$t('adminFxRandom')} (R)</button>
              <button type="button" onclick={() => (dialog = 'looks')}>{$t('adminFxExchange')}</button>
              {#if hasOwn}<button type="button" class="ghost" onclick={clearOwn}>{$t('adminFxBackToRace')}</button>{/if}
            </div>
            <p class="hint">{$t('adminFxHoverHint')}</p>
          </div>
          </div>

          <div class="tune">
            <h4>{$t('adminFxTune')}</h4>
            <div class="tabs" role="tablist">
              {#each TABS as [id, key] (id)}
                <button type="button" role="tab" aria-selected={tab === id} class:on={tab === id} onclick={() => (tab = id)}>{$t(key)}</button>
              {/each}
            </div>

            <div class="params">
              {#if tab === 'projectile'}
                <div class="kindtiles">
                  {#each PROJECTILE_KINDS as k (k)}
                    <button type="button" class="kt" class:on={current.projectile.kind === k} onclick={() => edit((p) => (p.projectile.kind = k))}>
                      <PresetThumb preset={kindLook(k)} />
                      <span>{label(k)}</span>
                    </button>
                  {/each}
                </div>
                {@render color('adminFxColor', current.projectile.color, (v) => edit((p) => (p.projectile.color = v)), true)}
                {@render slider('adminFxSize', current.projectile.size, 40, 300, (v) => edit((p) => (p.projectile.size = v)))}
                {@render slider('adminFxGlow', current.projectile.glow, 0, 100, (v) => edit((p) => (p.projectile.glow = v)))}
                <details class="more">
                  <summary>{$t('adminFxMore')}</summary>
                  {@render color('adminFxColor2', current.projectile.color2, (v) => edit((p) => (p.projectile.color2 = v)))}
                  {@render slider('adminFxTrail', current.projectile.trail, 0, 100, (v) => edit((p) => (p.projectile.trail = v)))}
                  {@render slider('adminFxSpin', current.projectile.spin, 0, 100, (v) => edit((p) => (p.projectile.spin = v)))}
                  <p class="sub">{$t('adminFxThrow')}</p>
                  {@render kindsRow(['', ...PROJECTILE_KINDS], current.throw.kind, (k) => edit((p) => (p.throw.kind = k)))}
                  {@render slider('adminFxSize', current.throw.size, 0, 300, (v) => edit((p) => (p.throw.size = v === 0 ? 0 : Math.max(40, v))), true)}
                </details>
              {:else if tab === 'muzzle'}
                {@render kindsRow(MUZZLE_KINDS, current.muzzle.kind, (k) => edit((p) => (p.muzzle.kind = k as typeof p.muzzle.kind)), true)}
                {@render color('adminFxColor', current.muzzle.color, (v) => edit((p) => (p.muzzle.color = v)), true)}
                {@render slider('adminFxSize', current.muzzle.size, 40, 300, (v) => edit((p) => (p.muzzle.size = v)))}
                <details class="more">
                  <summary>{$t('adminFxMore')}</summary>
                  {@render slider('adminFxParticles', current.muzzle.particles, 0, 40, (v) => edit((p) => (p.muzzle.particles = v)))}
                </details>
              {:else if tab === 'impact'}
                {@render kindsRow(IMPACT_KINDS, current.impact.kind, (k) => edit((p) => (p.impact.kind = k as typeof p.impact.kind)))}
                {@render color('adminFxColor', current.impact.color, (v) => edit((p) => (p.impact.color = v)), true)}
                {@render slider('adminFxSize', current.impact.size, 40, 300, (v) => edit((p) => (p.impact.size = v)))}
                {@render slider('adminFxShake', current.impact.shake, 0, 100, (v) => edit((p) => (p.impact.shake = v)))}
                <details class="more">
                  <summary>{$t('adminFxMore')}</summary>
                  {@render slider('adminFxParticles', current.impact.particles, 0, 40, (v) => edit((p) => (p.impact.particles = v)))}
                  {@render slider('adminFxFreeze', current.impact.freeze, 0, 100, (v) => edit((p) => (p.impact.freeze = v)))}
                  {#each [['area', 'adminFxArea'], ['special', 'adminFxSpecial']] as [key, title] (key)}
                    {@const k = key as 'area' | 'special'}
                    <p class="sub">{$t(title as TranslationKey)}</p>
                    {@render kindsRow(['', ...IMPACT_KINDS], current[k].kind, (v) => edit((p) => (p[k].kind = v)))}
                    {@render slider('adminFxSize', current[k].size, 0, 300, (v) => edit((p) => (p[k].size = v === 0 ? 0 : Math.max(40, v))), true)}
                  {/each}
                </details>
              {:else}
                {#each [['shot', 'adminFxSoundShot'], ['hit', 'adminFxSoundHit']] as [role, title] (role)}
                  {@const r = role as 'shot' | 'hit'}
                  <div class="field">
                    <span>{$t(title as TranslationKey)}</span>
                    <div class="sound">
                      <select
                        value={soundMode(current.sound[r])}
                        onchange={(e) => {
                          const v = e.currentTarget.value;
                          edit((p) => (p.sound[r] = v === 'own' ? p.sound[r] : v));
                        }}
                      >
                        <option value="">{$t('adminFxSoundDefault')}</option>
                        {#each BUILT_IN_SOUNDS as s (s)}<option value={s}>{$t(`adminFxS_${s}` as TranslationKey)}</option>{/each}
                        {#if soundMode(current.sound[r]) === 'own'}<option value="own">{$t('adminFxSoundOwn')}</option>{/if}
                      </select>
                      <button type="button" aria-label={$t('adminFxSoundPlay')} onclick={() => play(r)}>▶</button>
                    </div>
                  </div>
                {/each}
                <details class="more">
                  <summary>{$t('adminFxMore')}</summary>
                  {@render slider('adminFxVolume', current.sound.volume, 0, 100, (v) => edit((p) => (p.sound.volume = v)))}
                  <div class="bar">
                    {#each [['shot', 'adminFxSoundShot'], ['hit', 'adminFxSoundHit']] as [role, title] (role)}
                      <label class="file">
                        {$t('adminFxSoundUpload')}: {$t(title as TranslationKey)}
                        <input type="file" accept="audio/mpeg,audio/ogg,audio/wav,.mp3,.ogg,.wav" onchange={(e) => (upload(role as 'shot' | 'hit', e.currentTarget.files?.[0]), (e.currentTarget.value = ''))} />
                      </label>
                    {/each}
                  </div>
                </details>
              {/if}
            </div>

            <p class="hint">{$t('adminFxPrivateHint')}</p>
            {#if naming}
              <div class="bar">
                <input type="text" maxlength="60" bind:value={lookName} placeholder={$t('adminFxLookName')} onkeydown={(e) => e.key === 'Enter' && saveLook()} />
                <button type="button" class="strong" onclick={saveLook} disabled={!lookName.trim()}>OK</button>
                <button type="button" class="ghost" onclick={() => (naming = false)}>{$t('adminFxCancel')}</button>
              </div>
            {:else}
              <div class="bar">
                <button type="button" onclick={() => ((naming = true), (lookName = name(card)))}>{$t('adminFxSaveLook')}</button>
              </div>
            {/if}
          </div>
        </div>
      {/if}
    </main>
  </div>

  {#if dialog === 'looks'}
    <FxDialog title={$t('adminFxAllLooks')} onclose={() => (dialog = null)}>
      {#if mine.length}
        <h4>{$t('adminFxMyLooks')}</h4>
        <ul class="shelf">
          {#each mine as p (p.id)}
            <li>
              <button type="button" class="look" onclick={() => (applyMine(p), (dialog = null))}>
                <PresetThumb preset={p} />
                <span>{p.name}</span>
                <small>{$t('adminFxCardsN').replace('{n}', String(usedAny(p.id)))}</small>
              </button>
              <button type="button" class="x" aria-label={$t('adminFxDelete')} title={$t('adminFxDelete')} onclick={() => removeMine(p)}>×</button>
            </li>
          {/each}
        </ul>
      {/if}
      <h4>{$t('adminFxLibrary')} ({LIBRARY.length})</h4>
      <ul class="shelf">
        {#each LIBRARY as e (e.id)}
          <li>
            <button type="button" class="look" onclick={() => (applyLibrary(e), (dialog = null))}>
              <PresetThumb preset={e.preset} />
              <span>{libName(e)}</span>
            </button>
          </li>
        {/each}
      </ul>
      <details class="more">
        <summary>{$t('adminFxExchange')}</summary>
        <div class="bar"><button type="button" onclick={copyJson}>{$t('adminFxExport')}</button></div>
        <textarea rows="3" bind:value={importText} placeholder={$t('adminFxImport')}></textarea>
        <div class="bar"><button type="button" onclick={importJson} disabled={!importText.trim()}>{$t('adminFxImportBtn')}</button></div>
      </details>
    </FxDialog>
  {:else if dialog === 'races'}
    <FxDialog title={$t('adminFxRacesBtn')} onclose={() => (dialog = null)}>
      <p class="hint">{$t('adminFxRacesText')}</p>
      {#each races as [id, n] (id)}
        <label class="field race">
          <span>{n}</span>
          <select value={byRace[id] ?? ''} onchange={(e) => (setRace(id, e.currentTarget.value), (e.currentTarget.value = byRace[id] ?? ''))}>
            <option value="">{$t('adminFxAuto')}</option>
            {#if byRace[id] && !mine.some((p) => p.id === byRace[id])}
              <option value={byRace[id]}>{byId(byRace[id])?.name ?? ''}</option>
            {/if}
            {#if mine.length}
              <optgroup label={$t('adminFxMyLooks')}>
                {#each mine as p (p.id)}<option value={p.id}>{p.name}</option>{/each}
              </optgroup>
            {/if}
            <optgroup label={$t('adminFxLibrary')}>
              {#each LIBRARY as e (e.id)}<option value={`l:${e.id}`}>{libName(e)}</option>{/each}
            </optgroup>
          </select>
        </label>
      {/each}
    </FxDialog>
  {/if}
</div>

<style>
  /* Вкладка лежит в прокручиваемой области с отступом 1,5rem (BattlesPanel, `p-6`):
     закреплённый элемент отсчитывает `top` от края содержимого, а не от края окна.
     Поэтому полоса уходит на отступ вверх (`--pad`), а остальное закрепляется под ней. */
  .fx {
    --pad: 1.5rem;
    --bar: 4rem;
    display: grid;
    gap: 0.9rem;
    font-size: 13px;
  }
  .top {
    position: sticky;
    top: calc(-1 * var(--pad));
    margin-top: calc(-1 * var(--pad));
    z-index: 20;
    display: flex;
    align-items: center;
    gap: 1rem;
    height: var(--bar);
    padding: var(--pad) 0 0.55rem;
    box-sizing: border-box;
    background: #f8f1e7;
    border-bottom: 1px solid #d8c6b1;
  }
  .top .bar {
    margin-left: auto;
  }
  .state {
    font-size: 13px;
    color: #8a6a52;
  }
  .state.dirty {
    color: #c65f3c;
    font-weight: 600;
  }
  .cols {
    display: grid;
    grid-template-columns: 16rem minmax(0, 1fr);
    gap: 1.2rem;
    align-items: start;
  }
  @media (max-width: 1100px) {
    .cols {
      grid-template-columns: 1fr;
    }
  }
  .cards {
    position: sticky;
    top: calc(var(--bar) + 0.6rem - var(--pad));
    display: grid;
    gap: 0.5rem;
  }
  @media (max-width: 1100px) {
    .cards {
      position: static;
    }
  }
  .list {
    overflow-y: auto;
    border: 1px solid #d8c6b1;
    background: #fffaf2;
    min-height: 6rem;
    max-height: max(8rem, calc(100vh - var(--bar) - 15rem));
  }
  .list li {
    display: grid;
    grid-template-columns: auto 1fr;
    align-items: center;
    gap: 0.3rem;
    padding: 0.15rem 0.4rem;
    border-bottom: 1px solid #eadfcc;
  }
  .list li.on {
    background: #f3e7d4;
    box-shadow: inset 3px 0 0 #c65f3c;
  }
  .list li.none {
    display: block;
    padding: 0.8rem;
    color: #8a6a52;
  }
  .list input[type='checkbox'] {
    width: 1.1rem;
    height: 1.1rem;
    margin: 0;
    border-radius: 2px;
    appearance: auto;
  }
  .row .num::-webkit-inner-spin-button,
  .row .num::-webkit-outer-spin-button {
    -webkit-appearance: none;
    margin: 0;
  }
  .pick {
    display: grid;
    grid-template-columns: 3.4rem 1fr;
    grid-template-rows: auto auto;
    column-gap: 0.5rem;
    align-items: center;
    text-align: left;
    border: 0;
    background: none;
    padding: 0.25rem 0;
    cursor: pointer;
  }
  .pick .mini {
    grid-row: 1 / 3;
  }
  .pick .nm {
    font-size: 13px;
    color: #34251c;
  }
  .pick small {
    font-size: 11px;
    color: #8a6a52;
  }
  .bulk {
    display: grid;
    gap: 0.3rem;
  }
  .main {
    display: grid;
    gap: 0.8rem;
    min-width: 0;
  }
  .title {
    font-size: 18px;
    color: #34251c;
  }
  .two {
    display: grid;
    grid-template-columns: minmax(0, 1.1fr) minmax(0, 1fr);
    gap: 1.2rem;
    align-items: start;
  }
  @media (max-width: 1300px) {
    .two {
      grid-template-columns: 1fr;
    }
  }
  .left {
    display: grid;
    gap: 0.8rem;
    min-width: 0;
  }
  .pin {
    display: grid;
    gap: 0.6rem;
    background: #f8f1e7;
    padding-bottom: 0.5rem;
  }
  .choose {
    display: grid;
    gap: 0.6rem;
    padding: 3px; /* место для обводки плитки «Сейчас» */
  }
  /* Предпросмотр закрепляется, только когда он целиком помещается в окне:
     иначе он накрывает выбор вида под собой. */
  @media (min-width: 1301px) and (min-height: 900px) {
    .pin {
      position: sticky;
      top: calc(var(--bar) + 0.6rem - var(--pad));
      z-index: 5;
    }
  }
  .acts {
    display: flex;
    flex-wrap: wrap;
    gap: 0.4rem;
  }
  .opts summary {
    font-size: 12px;
    color: #8a6a52;
    cursor: pointer;
  }
  .optrow {
    display: flex;
    flex-wrap: wrap;
    gap: 0.4rem 1rem;
    margin: 0.5rem 0;
    font-size: 12px;
  }
  .optrow label {
    display: flex;
    gap: 0.3rem;
    align-items: center;
  }
  h4 {
    font-size: 12px;
    text-transform: uppercase;
    letter-spacing: 0.1em;
    color: #8a6a52;
  }
  .looks {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(6.5rem, 1fr));
    gap: 0.4rem;
    max-height: 22rem;
    overflow-y: auto;
    padding: 3px;
  }
  .looks .wide {
    grid-column: 1 / -1;
  }
  .cur {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 0.4rem;
    font-size: 13px;
    color: #8a6a52;
  }
  .cur b {
    color: #34251c;
  }
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 0.3rem;
  }
  .chips button {
    padding: 0.15rem 0.6rem;
    border-radius: 999px;
    font-size: 12px;
  }
  .chips button.on {
    background: #34251c;
    color: #f8f1e7;
  }
  .undo {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.6rem;
    padding: 0.35rem 0.6rem;
    border: 1px solid #d8c6b1;
    background: #f3e7d4;
  }
  .look {
    display: grid;
    gap: 0.2rem;
    padding: 0.3rem;
    text-align: left;
    min-width: 0;
  }
  .look span {
    font-size: 12px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .look small {
    font-size: 11px;
    color: #8a6a52;
  }
  .look.now {
    outline: 2px solid #c65f3c;
  }
  .tune {
    display: grid;
    gap: 0.7rem;
    align-content: start;
  }
  .tabs {
    display: flex;
    flex-wrap: wrap;
    gap: 0.3rem;
  }
  .tabs button.on,
  .kinds button.on {
    background: #34251c;
    color: #f8f1e7;
  }
  .params {
    display: grid;
    gap: 0.7rem;
  }
  .kindtiles {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: 0.4rem;
  }
  .kt {
    display: grid;
    gap: 0.15rem;
    padding: 0.2rem;
    text-align: center;
    min-width: 0;
  }
  .kt span {
    font-size: 11px;
  }
  .kt.on {
    outline: 2px solid #c65f3c;
  }
  .kinds {
    display: flex;
    flex-wrap: wrap;
    gap: 0.3rem;
  }
  .row {
    display: grid;
    grid-template-columns: 6.5rem 1fr 3.8rem;
    align-items: center;
    gap: 0.6rem;
    font-size: 13px;
  }
  input[type='range'] {
    accent-color: #c65f3c;
  }
  input[type='checkbox'] {
    accent-color: #34251c;
  }
  .row .num {
    -moz-appearance: textfield;
    appearance: textfield;
    text-align: center;
    width: 3.8rem;
    padding: 0.2rem 0.3rem;
    border: 1px solid #d8c6b1;
    background: #fffaf2;
  }
  .row .auto {
    grid-column: 2 / 4;
    color: #8a6a52;
  }
  .colors {
    grid-column: 2 / 4;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.35rem;
  }
  .colors input[type='color'] {
    width: 2.6rem;
    height: 1.8rem;
    padding: 0;
    border: 1px solid #d8c6b1;
    background: none;
  }
  .colors .hex {
    width: 5.8rem;
    font-family: monospace;
  }
  .sw {
    width: 1.3rem;
    height: 1.3rem;
    padding: 0;
    border: 1px solid #d8c6b1;
  }
  .more {
    border-top: 1px dashed #d8c6b1;
    padding-top: 0.5rem;
  }
  .more summary,
  .hint {
    font-size: 12px;
    color: #8a6a52;
    cursor: pointer;
  }
  .hint {
    cursor: default;
  }
  .more > :not(summary) {
    margin-top: 0.55rem;
  }
  .sub {
    font-size: 12px;
    color: #6f3b24;
    font-weight: 600;
  }
  .field {
    display: grid;
    gap: 0.25rem;
    font-size: 13px;
  }
  .field.race {
    grid-template-columns: 9rem 1fr;
    align-items: center;
    margin-bottom: 0.5rem;
  }
  .sound {
    display: flex;
    gap: 0.3rem;
  }
  .sound select {
    flex: 1;
  }
  .file input {
    display: none;
  }
  .bar {
    display: flex;
    flex-wrap: wrap;
    gap: 0.4rem;
    align-items: center;
  }
  button,
  .file {
    border: 1px solid #d8c6b1;
    padding: 0.35rem 0.8rem;
    background: #fffaf2;
    cursor: pointer;
    font-size: 13px;
  }
  button:hover:not(:disabled) {
    background: #f3e7d4;
  }
  button:disabled {
    opacity: 0.5;
    cursor: default;
  }
  button.save,
  button.strong {
    background: #34251c;
    color: #f8f1e7;
  }
  button.save {
    padding: 0.45rem 1.4rem;
    font-weight: 600;
  }
  button.ghost {
    border-color: transparent;
    background: none;
    color: #6f3b24;
  }
  .top button.ghost[aria-label] {
    font-size: 20px;
    line-height: 1;
    padding: 0.2rem 0.6rem;
    color: #34251c;
  }
  button.look,
  button.kt {
    padding: 0.25rem;
  }
  select,
  input[type='text'],
  textarea {
    border: 1px solid #d8c6b1;
    background: #fffaf2;
    padding: 0.35rem 0.5rem;
    width: 100%;
    font-size: 13px;
  }
  .shelf {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(8.5rem, 1fr));
    gap: 0.6rem;
    margin: 0.5rem 0 1rem;
  }
  .shelf li {
    position: relative;
  }
  .shelf .look {
    width: 100%;
  }
  .x {
    position: absolute;
    top: 0.2rem;
    right: 0.2rem;
    padding: 0 0.4rem;
    line-height: 1.3;
  }
</style>
