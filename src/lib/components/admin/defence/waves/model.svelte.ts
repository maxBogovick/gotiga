// Модель редактора волн «Обороны работы» (§ 32): общая для экрана и его частей.
// Хранит черновик с номерами групп (чтобы выбор не сбивался при пересортировке),
// историю для «Отменить» и пределы, те же, что у сервера (`DefenceSettings::clamped`).
import { get } from 'svelte/store';
import { t, type TranslationKey } from '$lib/i18n';
import type { Group, PestKind, Side } from '$lib/defence/types';

const say = (key: TranslationKey, vars: Record<string, string | number> = {}) =>
  Object.entries(vars).reduce((s, [k, v]) => s.replace(`{${k}}`, String(v)), get(t)(key));

export const MAX_WAVES = 20;
export const MAX_GROUPS = 30;
export const MAX_COUNT = 40;
export const MAX_AT = 3600;
/** Скорость группы, проценты от обычной (сервер держит 20–500). */
export const MIN_SPEED = 20;
export const MAX_SPEED = 400;
export const NORMAL_SPEED = 100;
export const STEPS = 30;
/** Шагов между вредителями одной группы (`waves::GAP`). */
export const GAP = 12;
export const KINDS: PestKind[] = ['mouse', 'thief', 'alpha', 'moth', 'queen', 'damp', 'sunbeam', 'cat'];
export const SIDES: Side[] = ['top', 'right', 'bottom', 'left'];
export const COLORS: Record<string, string> = { mouse: '#7a6a5c', moth: '#9c7fb3', damp: '#4f7f9f', sunbeam: '#c98f1f', cat: '#c65f3c', thief: '#a2662f', alpha: '#4a2f5e', queen: '#d19a1f' };

export type Item = Group & { id: number };
export type Wave = { id: number; groups: Item[] };

export const sec = (steps: number) => Math.round((steps / STEPS) * 10) / 10;
export const toSteps = (s: number) => Math.round(s * STEPS);
export const endOf = (w: Wave) => w.groups.reduce((m, g) => Math.max(m, g.at + Math.max(0, g.count - 1) * GAP), 0);
export const totalOf = (w: Wave) => w.groups.reduce((a, g) => a + g.count, 0);
export const mixOf = (w: Wave): [PestKind, number][] => {
  const sum = new Map<PestKind, number>();
  for (const g of w.groups) sum.set(g.kind, (sum.get(g.kind) ?? 0) + g.count);
  return KINDS.filter((k) => sum.has(k)).map((k) => [k, sum.get(k)!]);
};
/** Длина шкалы времени в шагах: с запасом и кратно 5 секундам. */
export const horizonOf = (w: Wave) => Math.max(30 * STEPS, Math.ceil((endOf(w) + 6 * STEPS) / (5 * STEPS)) * 5 * STEPS);

const clamp = (n: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, Number.isFinite(n) ? n : lo));

export class Editor {
  waves = $state<Wave[]>([]);
  custom = $state(false);
  saved = $state<Group[][]>([]);
  /** Номер выбранной волны и выбранной группы (по `id`). */
  cur = $state(0);
  sel = $state<number | null>(null);
  /** Что сделано последним: для строки «Отменить». */
  note = $state('');
  depth = $state(0);
  ahead = $state(0);

  private past: string[] = [];
  private future: string[] = [];
  private nextId = 1;
  private flash: (message: string) => void;

  constructor(flash: (message: string) => void) {
    this.flash = flash;
  }

  dirty = $derived(JSON.stringify(this.custom ? this.toGroups() : []) !== JSON.stringify(this.saved));

  load(saved: Group[][], builtIn: Group[][]) {
    this.saved = saved;
    this.custom = saved.length > 0;
    this.waves = (saved.length ? saved : builtIn).map((w) => this.wave(w));
    this.cur = Math.min(this.cur, Math.max(0, this.waves.length - 1));
    this.sel = null;
    this.past = [];
    this.future = [];
    this.depth = 0;
    this.ahead = 0;
    this.note = '';
  }

  private wave(groups: Group[]): Wave {
    return { id: this.nextId++, groups: groups.map((g) => ({ ...g, speed: g.speed || NORMAL_SPEED, id: this.nextId++ })) };
  }

  toGroups(): Group[][] {
    return this.waves
      .map((w) =>
        w.groups
          .filter((g) => g.count > 0)
          .map(({ at, kind, count, side, speed }) => ({ at, kind, count, side, speed }))
          .sort((a, b) => a.at - b.at),
      )
      .filter((w) => w.length);
  }

  private snap() {
    return JSON.stringify({ waves: this.waves, custom: this.custom, cur: this.cur });
  }

  private push() {
    this.past.push(this.snap());
    if (this.past.length > 100) this.past.shift();
    this.future = [];
    this.depth = this.past.length;
    this.ahead = 0;
  }

  private restore(s: string) {
    const v = JSON.parse(s);
    this.waves = v.waves;
    this.custom = v.custom;
    this.cur = Math.min(v.cur, Math.max(0, v.waves.length - 1));
    this.sel = null;
    this.depth = this.past.length;
    this.ahead = this.future.length;
  }

  undo() {
    const s = this.past.pop();
    if (!s) return;
    this.future.push(this.snap());
    this.restore(s);
    this.note = '';
  }

  redo() {
    const s = this.future.pop();
    if (!s) return;
    this.past.push(this.snap());
    this.restore(s);
    this.note = '';
  }

  private run(note: string, change: () => void) {
    this.push();
    this.custom = true;
    change();
    this.note = note;
  }

  find(id: number): { wi: number; gi: number } | null {
    for (let wi = 0; wi < this.waves.length; wi++) {
      const gi = this.waves[wi].groups.findIndex((g) => g.id === id);
      if (gi >= 0) return { wi, gi };
    }
    return null;
  }

  group(id: number | null): Item | null {
    if (id === null) return null;
    const at = this.find(id);
    return at ? this.waves[at.wi].groups[at.gi] : null;
  }

  private tooMany(): boolean {
    this.flash(say('adminWaveTooMany', { w: MAX_WAVES, g: MAX_GROUPS }));
    return true;
  }

  addWave() {
    if (this.waves.length >= MAX_WAVES) return this.tooMany();
    this.run(say('adminWaveNoteAdded', { n: this.waves.length + 1 }), () => {
      this.waves.push(this.wave([{ at: 0, kind: 'mouse', count: 3, side: 'left', speed: NORMAL_SPEED }]));
      this.cur = this.waves.length - 1;
      this.sel = null;
    });
  }

  duplicateWave(wi: number) {
    if (this.waves.length >= MAX_WAVES) return this.tooMany();
    this.run(say('adminWaveNoteCopied', { n: wi + 1 }), () => {
      this.waves.splice(wi + 1, 0, this.wave(this.waves[wi].groups));
      this.cur = wi + 1;
      this.sel = null;
    });
  }

  moveWave(wi: number, to: number) {
    if (to < 0 || to >= this.waves.length || to === wi) return;
    this.run(say('adminWaveNoteMoved', { n: wi + 1, m: to + 1 }), () => {
      const [w] = this.waves.splice(wi, 1);
      this.waves.splice(to, 0, w);
      this.cur = to;
    });
  }

  removeWave(wi: number) {
    this.run(say('adminWaveNoteRemoved', { n: wi + 1 }), () => {
      this.waves.splice(wi, 1);
      this.cur = Math.min(this.cur, Math.max(0, this.waves.length - 1));
      this.sel = null;
    });
  }

  addGroup(wi: number, patch: Partial<Group> = {}): number | null {
    if (this.waves[wi].groups.length >= MAX_GROUPS) {
      this.tooMany();
      return null;
    }
    let made = 0;
    this.run(say('adminWaveNoteGroupAdded'), () => {
      const last = this.waves[wi].groups.reduce<Item | null>((m, g) => (!m || g.at > m.at ? g : m), null);
      const g: Item = { id: this.nextId++, at: last ? last.at + 240 : 0, kind: 'mouse', count: 3, side: 'left', speed: NORMAL_SPEED, ...patch };
      g.at = clamp(Math.round(g.at), 0, MAX_AT);
      this.waves[wi].groups.push(g);
      this.waves[wi].groups.sort((a, b) => a.at - b.at);
      this.sel = g.id;
      made = g.id;
    });
    return made;
  }

  duplicateGroup(id: number) {
    const at = this.find(id);
    if (!at) return;
    const src = this.waves[at.wi].groups[at.gi];
    this.addGroup(at.wi, { kind: src.kind, count: src.count, side: src.side, speed: src.speed, at: src.at + 240 });
  }

  removeGroup(id: number) {
    const at = this.find(id);
    if (!at) return;
    this.run(say('adminWaveNoteGroupRemoved'), () => {
      this.waves[at.wi].groups.splice(at.gi, 1);
      if (this.sel === id) this.sel = null;
    });
  }

  /** Правка одной группы. `quiet` — внутри перетаскивания: история пишется один раз в `begin`. */
  patch(id: number, p: Partial<Group>, quiet = false) {
    const g = this.group(id);
    if (!g) return;
    const apply = () => {
      if (p.kind) g.kind = p.kind;
      if (p.side) g.side = p.side;
      if (p.speed !== undefined) g.speed = clamp(Math.round(p.speed), MIN_SPEED, MAX_SPEED);
      if (p.count !== undefined) g.count = clamp(Math.round(p.count), 1, MAX_COUNT);
      if (p.at !== undefined) {
        g.at = clamp(Math.round(p.at), 0, MAX_AT);
        const at = this.find(id)!;
        this.waves[at.wi].groups.sort((a, b) => a.at - b.at);
      }
    };
    if (quiet) apply();
    else this.run('', apply);
  }

  begin() {
    this.push();
    this.custom = true;
  }

  backToEngine(builtIn: Group[][]) {
    this.run(say('adminWaveNoteEngine'), () => {
      this.waves = builtIn.map((w) => this.wave(w));
      this.custom = false;
      this.cur = 0;
      this.sel = null;
    });
  }

  /** Шаблон волны: новой волной после открытой или вместо открытой. */
  applyTemplate(groups: Group[], name: string, mode: 'new' | 'replace') {
    const replace = mode === 'replace' && this.waves.length > 0;
    if (!replace && this.waves.length >= MAX_WAVES) return this.tooMany();
    this.run(say(replace ? 'adminWaveNoteTplReplace' : 'adminWaveNoteTplNew', { name }), () => {
      const w = this.wave(groups);
      if (replace) this.waves[this.cur] = w;
      else {
        const at = this.waves.length ? this.cur + 1 : 0;
        this.waves.splice(at, 0, w);
        this.cur = at;
      }
      this.sel = null;
    });
  }

  /** Шаблон группы: встаёт в конец волны, через две секунды после последнего выхода. */
  addPreset(wi: number, group: Group, name: string) {
    const w = this.waves[wi];
    if (!w) return;
    const at = w.groups.length ? endOf(w) + 2 * STEPS : 0;
    const id = this.addGroup(wi, { ...group, at });
    if (id) this.note = say('adminWaveNoteGroupTpl', { name });
  }

  /** Преобразование всех групп открытой волны одним действием. */
  transform(wi: number, change: (groups: Group[]) => Group[], name: string) {
    const w = this.waves[wi];
    if (!w || !w.groups.length) return;
    this.run(name, () => {
      const next = change(w.groups.map(({ id: _id, ...rest }) => rest));
      w.groups = next.map((x, i) => ({ ...x, at: clamp(x.at, 0, MAX_AT), id: w.groups[i].id }));
      w.groups.sort((a, b) => a.at - b.at);
    });
  }

  importJson(raw: string): boolean {
    try {
      const parsed = JSON.parse(raw);
      if (!Array.isArray(parsed) || !parsed.every(Array.isArray)) throw new Error('shape');
      const ok = (g: unknown): g is Group =>
        !!g && typeof g === 'object' && KINDS.includes((g as Group).kind) && SIDES.includes((g as Group).side) && Number.isFinite((g as Group).at) && Number.isFinite((g as Group).count);
      const waves = (parsed as unknown[][]).slice(0, MAX_WAVES).map((w) =>
        w.filter(ok).slice(0, MAX_GROUPS).map((g) => ({ kind: g.kind, side: g.side, at: clamp(Math.round(g.at), 0, MAX_AT), count: clamp(Math.round(g.count), 1, MAX_COUNT), speed: Number.isFinite(g.speed) ? clamp(Math.round(g.speed), MIN_SPEED, MAX_SPEED) : NORMAL_SPEED })),
      );
      this.run(say('adminWaveNoteJson'), () => {
        this.waves = waves.map((w) => this.wave(w));
        this.cur = 0;
        this.sel = null;
      });
      return true;
    } catch {
      return false;
    }
  }
}
