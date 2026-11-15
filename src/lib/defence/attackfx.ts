// Вид удара в «Обороне работы»: снаряд в полёте, вспышка выстрела, попадание.
// Только картинка страницы: движок и переигровка на сервере этого не видят.
// Одни и те же функции рисуют и поле игры, и предпросмотр в админке
// («Эффекты ударов»), поэтому вид там и там совпадает.

import type { BattleCard } from '$lib/types/api';
import { drawBolt } from './bolt';
import type { FxImpactKind, FxMuzzleKind, FxPreset, FxProjectileKind } from './types';

export const PROJECTILE_KINDS: FxProjectileKind[] = ['orb', 'bolt', 'lightning', 'blade', 'fire', 'ice', 'shadow', 'sparks', 'shell', 'bullet', 'beam', 'rocket', 'pellet'];
/** Что можно сыграть в предпросмотре. */
export type Act = 'shot' | 'throw' | 'area' | 'special';

export const MUZZLE_KINDS: FxMuzzleKind[] = ['flash', 'burst', 'ring', 'none'];
export const IMPACT_KINDS: FxImpactKind[] = ['burst', 'ring', 'splash', 'cross', 'none'];
export const BUILT_IN_SOUNDS = ['magic', 'arrow', 'fire', 'ice', 'blade', 'shadow', 'zap', 'soft'] as const;

/** Длина вспышки выстрела и попадания, секунды. */
export const MUZZLE_SECONDS = 0.16;
export const IMPACT_SECONDS = 0.38;

type Pt = { x: number; y: number };
export interface ShotLike {
  id: number;
  x: number;
  y: number;
  vx: number;
  vy: number;
  area: number;
}

const BASE = 110;

export function newPreset(id: string, name: string, kind: FxProjectileKind = 'orb'): FxPreset {
  return { id, name, ...structuredClone(START[kind]) };
}

type Body = Pick<FxPreset, 'projectile' | 'muzzle' | 'impact' | 'sound' | 'throw' | 'area' | 'special' | 'mine'>;
const mk = (projectile: Body['projectile'], muzzle: Body['muzzle'], impact: Body['impact'], sound: { shot: string; hit: string }): Body => ({
  projectile,
  muzzle,
  impact,
  sound: { ...sound, volume: 60 },
  throw: { kind: '', color: '', size: 0 },
  area: { kind: '', color: '', size: 0 },
  special: { kind: '', color: '', size: 0 },
  mine: false,
});

/** Готовые заготовки по виду снаряда: от них начинают подбор. */
export const START: Record<FxProjectileKind, Body> = {
  orb: mk(
    { kind: 'orb', color: '#8a5bd6', color2: '#f2e6ff', size: 110, glow: 80, trail: 70, spin: 0 },
    { kind: 'flash', color: '#d9c2ff', size: 110, particles: 6 },
    { kind: 'ring', color: '#8a5bd6', size: 110, particles: 12, shake: 25, freeze: 25 },
    { shot: 'magic', hit: 'soft' },
  ),
  bolt: mk(
    { kind: 'bolt', color: '#6f3b24', color2: '#e8d4b0', size: 100, glow: 10, trail: 30, spin: 0 },
    { kind: 'burst', color: '#e8d4b0', size: 80, particles: 5 },
    { kind: 'cross', color: '#6f3b24', size: 90, particles: 6, shake: 20, freeze: 20 },
    { shot: 'arrow', hit: 'arrow' },
  ),
  lightning: mk(
    { kind: 'lightning', color: '#4aa8ff', color2: '#ffffff', size: 90, glow: 90, trail: 100, spin: 0 },
    { kind: 'flash', color: '#bfe3ff', size: 120, particles: 8 },
    { kind: 'burst', color: '#6cb8ff', size: 120, particles: 16, shake: 40, freeze: 35 },
    { shot: 'zap', hit: 'zap' },
  ),
  blade: mk(
    { kind: 'blade', color: '#b8c4d0', color2: '#ffffff', size: 120, glow: 30, trail: 60, spin: 70 },
    { kind: 'ring', color: '#e6edf4', size: 90, particles: 4 },
    { kind: 'cross', color: '#cfd8e2', size: 110, particles: 8, shake: 30, freeze: 30 },
    { shot: 'blade', hit: 'blade' },
  ),
  fire: mk(
    { kind: 'fire', color: '#e8501c', color2: '#ffd36a', size: 120, glow: 85, trail: 80, spin: 0 },
    { kind: 'burst', color: '#ffb44a', size: 110, particles: 10 },
    { kind: 'splash', color: '#ff7a2e', size: 130, particles: 18, shake: 45, freeze: 35 },
    { shot: 'fire', hit: 'fire' },
  ),
  ice: mk(
    { kind: 'ice', color: '#6fd0f0', color2: '#ffffff', size: 105, glow: 70, trail: 60, spin: 20 },
    { kind: 'flash', color: '#cdf2ff', size: 100, particles: 6 },
    { kind: 'burst', color: '#9ee3f8', size: 120, particles: 16, shake: 25, freeze: 30 },
    { shot: 'ice', hit: 'ice' },
  ),
  shadow: mk(
    { kind: 'shadow', color: '#3a2b52', color2: '#9a6fd0', size: 120, glow: 55, trail: 85, spin: 0 },
    { kind: 'ring', color: '#6b4a96', size: 110, particles: 8 },
    { kind: 'splash', color: '#4a3470', size: 125, particles: 14, shake: 30, freeze: 25 },
    { shot: 'shadow', hit: 'shadow' },
  ),
  sparks: mk(
    { kind: 'sparks', color: '#ffc83d', color2: '#fff4c2', size: 100, glow: 60, trail: 60, spin: 60 },
    { kind: 'burst', color: '#ffe38a', size: 100, particles: 12 },
    { kind: 'burst', color: '#ffc83d', size: 110, particles: 20, shake: 20, freeze: 15 },
    { shot: 'magic', hit: 'zap' },
  ),
  shell: mk(
    { kind: 'shell', color: '#3b3a40', color2: '#b8b2a8', size: 130, glow: 25, trail: 90, spin: 0 },
    { kind: 'burst', color: '#8a8378', size: 130, particles: 12 },
    { kind: 'splash', color: '#6f665a', size: 130, particles: 16, shake: 50, freeze: 40 },
    { shot: 'fire', hit: 'fire' },
  ),
  bullet: mk(
    { kind: 'bullet', color: '#e0a526', color2: '#fff2b8', size: 115, glow: 70, trail: 60, spin: 0 },
    { kind: 'flash', color: '#ffd36a', size: 80, particles: 3 },
    { kind: 'burst', color: '#ffd36a', size: 70, particles: 6, shake: 8, freeze: 8 },
    { shot: 'zap', hit: 'zap' },
  ),
  beam: mk(
    { kind: 'beam', color: '#e8f4ff', color2: '#ffffff', size: 90, glow: 90, trail: 100, spin: 0 },
    { kind: 'ring', color: '#cfe6ff', size: 100, particles: 6 },
    { kind: 'cross', color: '#9fd0ff', size: 110, particles: 10, shake: 35, freeze: 35 },
    { shot: 'zap', hit: 'zap' },
  ),
  rocket: mk(
    { kind: 'rocket', color: '#c94a3a', color2: '#ffd36a', size: 190, glow: 70, trail: 100, spin: 0 },
    { kind: 'burst', color: '#ffb44a', size: 130, particles: 14 },
    { kind: 'splash', color: '#ff7a2e', size: 140, particles: 24, shake: 55, freeze: 40 },
    { shot: 'fire', hit: 'fire' },
  ),
  pellet: mk(
    { kind: 'pellet', color: '#b9a98a', color2: '#fffbe8', size: 100, glow: 30, trail: 35, spin: 0 },
    { kind: 'burst', color: '#d9cdb0', size: 90, particles: 10 },
    { kind: 'burst', color: '#b9a98a', size: 80, particles: 8, shake: 12, freeze: 10 },
    { shot: 'soft', hit: 'soft' },
  ),
};

// ── Готовые пресеты ──────────────────────────────────────────────────────────

type P = [FxProjectileKind, string, string, number, number, number, number];
type M = [FxMuzzleKind, string, number, number];
type I = [FxImpactKind, string, number, number, number, number];
interface Ab {
  throw?: Partial<FxPreset['throw']>;
  area?: Partial<FxPreset['area']>;
  special?: Partial<FxPreset['special']>;
}
export interface LibraryEntry {
  id: string;
  ru: string;
  en: string;
  preset: FxPreset;
}

function entry(id: string, ru: string, en: string, p: P, m: M, i: I, s: [string, string], ab: Ab = {}): LibraryEntry {
  const none = { kind: '', color: '', size: 0 };
  return {
    id,
    ru,
    en,
    preset: {
      id: `lib-${id}`,
      name: en,
      projectile: { kind: p[0], color: p[1], color2: p[2], size: p[3], glow: p[4], trail: p[5], spin: p[6] },
      muzzle: { kind: m[0], color: m[1], size: m[2], particles: m[3] },
      impact: { kind: i[0], color: i[1], size: i[2], particles: i[3], shake: i[4], freeze: i[5] },
      sound: { shot: s[0], hit: s[1], volume: 60 },
      throw: { ...none, ...ab.throw },
      area: { ...none, ...ab.area },
      special: { ...none, size: 180, ...ab.special },
      mine: false,
    },
  };
}

/** Готовые пресеты: автор берёт их в свой список одним нажатием и правит. Вид карты без
 *  пресета тоже берётся отсюда (`defaultFor`). */
export const LIBRARY: LibraryEntry[] = [
  entry('arcane', 'Тайная магия', 'Arcane magic', ['orb', '#8a5bd6', '#f2e6ff', 115, 85, 75, 0], ['flash', '#d9c2ff', 115, 8], ['ring', '#8a5bd6', 120, 14, 25, 25], ['magic', 'soft'], { area: { kind: 'ring' }, special: { kind: 'ring', color: '#d9c2ff', size: 200 } }),
  entry('moon', 'Лунный свет', 'Moonlight', ['orb', '#9fc8ff', '#ffffff', 105, 95, 85, 0], ['ring', '#cfe4ff', 110, 6], ['ring', '#bcd8ff', 115, 12, 20, 20], ['magic', 'soft']),
  entry('stardust', 'Звёздная пыль', 'Stardust', ['sparks', '#ffd86b', '#fffbe0', 110, 70, 70, 70], ['burst', '#ffe9a8', 100, 12], ['burst', '#ffd86b', 120, 24, 20, 15], ['magic', 'zap']),
  entry('gold', 'Золотая вспышка', 'Golden flash', ['orb', '#ffcc33', '#fff7d1', 110, 100, 60, 0], ['flash', '#fff0b3', 120, 8], ['ring', '#ffcc33', 125, 16, 30, 25], ['magic', 'magic']),
  entry('wisp', 'Болотный огонёк', 'Marsh wisp', ['orb', '#5fe08a', '#eafff0', 105, 90, 95, 0], ['flash', '#b8ffd0', 100, 6], ['splash', '#5fe08a', 115, 14, 15, 15], ['magic', 'shadow']),
  entry('fireball', 'Огненный шар', 'Fireball', ['fire', '#e8501c', '#ffd36a', 135, 85, 80, 0], ['burst', '#ffb44a', 115, 12], ['splash', '#ff7a2e', 135, 20, 55, 35], ['fire', 'fire'], { throw: { kind: 'fire', size: 180 }, area: { kind: 'splash', size: 140 }, special: { kind: 'splash', color: '#ffd36a', size: 220 } }),
  entry('hellfire', 'Адское пламя', 'Hellfire', ['fire', '#c1121f', '#ffb703', 130, 95, 90, 0], ['flash', '#ff7b5c', 125, 12], ['splash', '#c1121f', 140, 24, 60, 45], ['fire', 'fire'], { special: { kind: 'splash', color: '#ffb703', size: 230 } }),
  entry('meteor', 'Метеор', 'Meteor', ['fire', '#ff6b35', '#fff1c1', 165, 90, 100, 0], ['burst', '#ffd29a', 140, 16], ['splash', '#ff6b35', 170, 30, 75, 60], ['fire', 'fire'], { special: { kind: 'splash', size: 250 } }),
  entry('frost', 'Ледяной осколок', 'Frost shard', ['ice', '#6fd0f0', '#ffffff', 110, 70, 65, 15], ['flash', '#cdf2ff', 105, 8], ['burst', '#9ee3f8', 125, 18, 25, 30], ['ice', 'ice']),
  entry('blizzard', 'Вьюга', 'Blizzard', ['ice', '#bfe9ff', '#ffffff', 125, 80, 85, 75], ['ring', '#e3f6ff', 115, 10], ['ring', '#bfe9ff', 130, 22, 25, 30], ['ice', 'soft'], { area: { kind: 'ring', size: 140 } }),
  entry('tide', 'Морской прибой', 'Tide', ['ice', '#2a9d8f', '#e0fbfc', 115, 60, 70, 20], ['ring', '#9be4dc', 110, 8], ['splash', '#2a9d8f', 125, 16, 20, 20], ['soft', 'soft']),
  entry('shadow', 'Тёмная магия', 'Shadow bolt', ['shadow', '#3a2b52', '#9a6fd0', 125, 60, 90, 0], ['ring', '#6b4a96', 115, 8], ['splash', '#4a3470', 130, 16, 35, 25], ['shadow', 'shadow']),
  entry('hex', 'Проклятие ведьмы', 'Witch’s hex', ['shadow', '#2d6a4f', '#95d5b2', 125, 70, 90, 0], ['burst', '#74c69d', 110, 10], ['splash', '#2d6a4f', 130, 18, 30, 25], ['shadow', 'shadow'], { special: { kind: 'splash', color: '#95d5b2', size: 210 } }),
  entry('soul', 'Душа мертвеца', 'Soul', ['shadow', '#5fd3c4', '#eafffb', 115, 85, 100, 0], ['flash', '#aef5ea', 105, 8], ['ring', '#5fd3c4', 120, 14, 20, 20], ['shadow', 'soft']),
  entry('blood', 'Кровавая магия', 'Blood magic', ['orb', '#8b0a1a', '#ff6b6b', 115, 60, 70, 0], ['ring', '#c9184a', 110, 8], ['splash', '#8b0a1a', 130, 18, 40, 30], ['shadow', 'shadow']),
  entry('lightning', 'Молния', 'Lightning', ['lightning', '#4aa8ff', '#ffffff', 95, 90, 100, 0], ['flash', '#bfe3ff', 125, 10], ['burst', '#6cb8ff', 125, 18, 45, 35], ['zap', 'zap']),
  entry('storm', 'Грозовой разряд', 'Storm bolt', ['lightning', '#ffe66d', '#fffbe0', 110, 95, 100, 0], ['flash', '#fff3a8', 135, 12], ['cross', '#ffe66d', 130, 18, 55, 45], ['zap', 'zap'], { special: { kind: 'cross', size: 230 } }),
  entry('arc', 'Фиолетовая дуга', 'Violet arc', ['lightning', '#b57bff', '#ffffff', 100, 90, 95, 0], ['ring', '#d9b8ff', 115, 8], ['burst', '#b57bff', 120, 16, 35, 30], ['zap', 'magic']),
  entry('arrow', 'Деревянная стрела', 'Wooden arrow', ['bolt', '#6f3b24', '#e8d4b0', 100, 10, 30, 0], ['burst', '#e8d4b0', 80, 5], ['cross', '#6f3b24', 90, 6, 20, 20], ['arrow', 'arrow']),
  entry('firearrow', 'Огненная стрела', 'Fire arrow', ['bolt', '#e8501c', '#ffd36a', 105, 70, 70, 0], ['burst', '#ffb44a', 95, 8], ['splash', '#ff7a2e', 105, 14, 30, 25], ['arrow', 'fire']),
  entry('frostbolt', 'Ледяной болт', 'Frost bolt', ['bolt', '#6fd0f0', '#ffffff', 105, 55, 60, 0], ['flash', '#cdf2ff', 90, 6], ['burst', '#9ee3f8', 105, 12, 25, 25], ['arrow', 'ice']),
  entry('rusty', 'Ржавый болт', 'Rusty bolt', ['bolt', '#8d5524', '#d9b38c', 90, 0, 20, 0], ['burst', '#d9b38c', 70, 4], ['cross', '#8d5524', 80, 5, 20, 15], ['arrow', 'arrow']),
  entry('silver', 'Серебряное лезвие', 'Silver blade', ['blade', '#b8c4d0', '#ffffff', 120, 35, 60, 70], ['ring', '#e6edf4', 90, 4], ['cross', '#cfd8e2', 115, 8, 30, 30], ['blade', 'blade']),
  entry('crimson', 'Алое лезвие', 'Crimson blade', ['blade', '#c1121f', '#ffccd5', 130, 45, 70, 90], ['ring', '#ff758f', 100, 6], ['cross', '#c1121f', 120, 12, 45, 40], ['blade', 'blade']),
  entry('sparks', 'Искры', 'Sparks', ['sparks', '#ffc83d', '#fff4c2', 100, 60, 60, 60], ['burst', '#ffe38a', 100, 12], ['burst', '#ffc83d', 110, 20, 20, 15], ['magic', 'zap']),
  entry('fireflies', 'Светлячки', 'Fireflies', ['sparks', '#c8ff6b', '#fcffe0', 105, 75, 90, 30], ['burst', '#e6ffa8', 90, 10], ['burst', '#c8ff6b', 105, 16, 10, 10], ['soft', 'soft']),
  entry('gem', 'Самоцвет', 'Gem', ['ice', '#ff4fa3', '#fff0f8', 110, 75, 65, 40], ['flash', '#ffc2e0', 105, 8], ['burst', '#ff4fa3', 120, 18, 25, 25], ['magic', 'ice']),
  entry('whisper', 'Тихий шёпот', 'Whisper', ['shadow', '#6c757d', '#dee2e6', 95, 30, 60, 0], ['ring', '#adb5bd', 80, 4], ['ring', '#adb5bd', 85, 8, 0, 0], ['soft', 'soft']),
];

const LIBRARY_BY_ID = new Map(LIBRARY.map((e) => [e.id, e]));

/** Копия готового пресета с новым id; имя — на языке админки. */
export function fromLibrary(e: LibraryEntry, id: string, lang: string): FxPreset {
  return { ...structuredClone(e.preset), id, name: lang === 'ru' || lang === 'uk' ? e.ru : e.en };
}

/** Вид по умолчанию: готовый пресет по расе и каналу урона карты. Пока автор не назначил свой. */
export function defaultFor(card: Pick<BattleCard, 'raceNameEn' | 'attackChannel'> | undefined | null): FxPreset {
  const race = (card?.raceNameEn ?? '').toLowerCase();
  const id = /mage|wizard/.test(race)
    ? 'arcane'
    : /witch/.test(race)
      ? 'hex'
      : /undead/.test(race)
        ? 'soul'
        : /water|merm|naiad/.test(race)
          ? 'tide'
          : card?.attackChannel === 'magic'
            ? 'arcane'
            : 'arrow';
  return LIBRARY_BY_ID.get(id)!.preset;
}

/** Цвета расы карты в пресет: снаряд, вспышка и попадание. Вид и размеры остаются. */
export function withRaceColors(p: FxPreset, card: Pick<BattleCard, 'raceNameEn' | 'attackChannel'> | undefined | null): FxPreset {
  const d = defaultFor(card);
  return {
    ...p,
    projectile: { ...p.projectile, color: d.projectile.color, color2: d.projectile.color2 },
    muzzle: { ...p.muzzle, color: d.muzzle.color },
    impact: { ...p.impact, color: d.impact.color },
  };
}

/** Снаряд броска: вид, цвет и размер из отличий способности. */
export function projectileOf(p: FxPreset, thrown: boolean): FxPreset['projectile'] {
  const t = p.throw;
  if (!thrown || !t || (!t.kind && !t.color && !t.size)) return p.projectile;
  return { ...p.projectile, kind: (t.kind || p.projectile.kind) as FxProjectileKind, color: t.color || p.projectile.color, size: t.size || p.projectile.size };
}

/** Пресет с попаданием, как оно выглядит у способности. Обычный выстрел — без отличий. */
export function impactFor(p: FxPreset, act: Act | undefined): FxPreset {
  const o = act === 'throw' ? p.throw : act === 'area' ? p.area : act === 'special' ? p.special : undefined;
  if (!o || (!o.kind && !o.color && !o.size)) return p;
  const kind = act === 'throw' ? p.impact.kind : ((o.kind || p.impact.kind) as FxImpactKind);
  return { ...p, impact: { ...p.impact, kind, color: o.color || p.impact.color, size: o.size || p.impact.size } };
}

/** Цвет и размер круга способности на поле: площадь и особая. */
export function ringOf(p: FxPreset, act: 'area' | 'special'): { color: string; size: number } {
  const o = act === 'area' ? p.area : p.special;
  return { color: o?.color || p.impact.color, size: (o?.size || 100) / 100 };
}

/** Копия с тем же видом, но с другим цветом и размером: для «Случайного варианта». */
export function randomPreset(from: FxPreset, keep: { kind?: boolean; colors?: boolean; sound?: boolean } = {}): FxPreset {
  const kind = keep.kind ? from.projectile.kind : PROJECTILE_KINDS[Math.floor(Math.random() * PROJECTILE_KINDS.length)];
  const hue = Math.floor(Math.random() * 360);
  const c1 = hsl(hue, 70, 52);
  const c2 = hsl((hue + 40) % 360, 90, 85);
  const base = START[kind];
  const col = (own: string, fresh: string) => (keep.colors ? own : fresh);
  return {
    ...from,
    projectile: {
      ...base.projectile,
      color: col(from.projectile.color, c1),
      color2: col(from.projectile.color2, c2),
      size: 80 + Math.floor(Math.random() * 70),
      glow: 40 + Math.floor(Math.random() * 55),
      trail: 30 + Math.floor(Math.random() * 70),
      spin: kind === 'blade' || kind === 'sparks' ? 40 + Math.floor(Math.random() * 50) : 0,
    },
    muzzle: { ...base.muzzle, color: col(from.muzzle.color, c2) },
    impact: { ...base.impact, color: col(from.impact.color, c1) },
    sound: keep.sound ? { ...from.sound } : { ...base.sound, volume: from.sound.volume },
  };
}

function hsl(h: number, s: number, l: number): string {
  const a = (s / 100) * Math.min(l / 100, 1 - l / 100);
  const f = (n: number) => {
    const k = (n + h / 30) % 12;
    const v = l / 100 - a * Math.max(-1, Math.min(k - 3, 9 - k, 1));
    return Math.round(255 * v).toString(16).padStart(2, '0');
  };
  return `#${f(0)}${f(8)}${f(4)}`;
}

function rgba(hex: string, a: number): string {
  const n = parseInt(hex.slice(1), 16);
  return `rgba(${(n >> 16) & 255},${(n >> 8) & 255},${n & 255},${Math.max(0, Math.min(1, a))})`;
}

/** Псевдослучайное число 0..1 по зерну: дрожание молнии и искр не зависит от `Math.random`. */
function rnd(seed: number): number {
  const x = Math.sin(seed * 127.1 + 311.7) * 43758.5453;
  return x - Math.floor(x);
}

function glow(ctx: CanvasRenderingContext2D, x: number, y: number, r: number, color: string, a: number) {
  if (a <= 0) return;
  const g = ctx.createRadialGradient(x, y, 0, x, y, r);
  g.addColorStop(0, rgba(color, a));
  g.addColorStop(1, rgba(color, 0));
  ctx.fillStyle = g;
  ctx.beginPath();
  ctx.arc(x, y, r, 0, Math.PI * 2);
  ctx.fill();
}

/** Снаряд в полёте. `trail` — последние точки, от старой к новой; `now` — секунды страницы. */
export function drawProjectile(ctx: CanvasRenderingContext2D, preset: FxPreset, s: ShotLike, trail: Pt[] | undefined, now: number, withTrail = true, simple = false) {
  const p = projectileOf(preset, s.area > 0);
  const r = ((BASE * p.size) / 100) * (s.area > 0 ? 1.4 : 1) * (p.kind === 'bolt' || p.kind === 'blade' ? 1.5 : p.kind === 'ice' ? 1.35 : p.kind === 'sparks' ? 1.4 : 1);
  const angle = s.vx || s.vy ? Math.atan2(s.vy, s.vx) : 0;
  const g = p.glow / 100;
  if (simple) {
    // «Минимум»: плоский кружок без свечения и следа.
    ctx.fillStyle = p.color;
    ctx.beginPath();
    ctx.arc(s.x, s.y, r, 0, Math.PI * 2);
    ctx.fill();
    ctx.fillStyle = p.color2;
    ctx.beginPath();
    ctx.arc(s.x, s.y, r * 0.45, 0, Math.PI * 2);
    ctx.fill();
    return;
  }
  let pts = withTrail && trail ? trail.slice(-Math.max(1, Math.ceil((trail.length * p.trail) / 100))) : [];
  // Живой след: старые точки чуть качаются поперёк пути, голова и путь снаряда остаются на прямой.
  if (pts.length > 2 && (p.kind === 'orb' || p.kind === 'shadow' || p.kind === 'sparks')) {
    const nx = -Math.sin(angle);
    const ny = Math.cos(angle);
    pts = pts.map((pt, i) => {
      const age = 1 - (i + 1) / pts.length;
      const off = Math.sin(now * 16 + i * 0.9 + s.id) * r * 0.3 * age;
      return { x: pt.x + nx * off, y: pt.y + ny * off };
    });
  }
  ctx.save();
  switch (p.kind) {
    case 'orb': {
      pts.forEach((pt, i) => {
        const q = (i + 1) / pts.length;
        glow(ctx, pt.x, pt.y, r * (0.5 + 0.9 * q), p.color, q * 0.45);
      });
      glow(ctx, s.x, s.y, r * 2.6, p.color, 0.55 * g);
      ctx.fillStyle = p.color;
      ctx.beginPath();
      ctx.arc(s.x, s.y, r, 0, Math.PI * 2);
      ctx.fill();
      glow(ctx, s.x - r * 0.2, s.y - r * 0.2, r * 0.85, p.color2, 0.95);
      break;
    }
    case 'bolt': {
      if (pts.length > 1) {
        ctx.strokeStyle = rgba(p.color2, 0.35);
        ctx.lineWidth = r * 0.22;
        ctx.lineCap = 'round';
        ctx.beginPath();
        ctx.moveTo(pts[0].x, pts[0].y);
        for (const pt of pts) ctx.lineTo(pt.x, pt.y);
        ctx.stroke();
      }
      ctx.translate(s.x, s.y);
      ctx.rotate(angle);
      glow(ctx, 0, 0, r * 1.8, p.color2, 0.3 * g);
      ctx.fillStyle = p.color2;
      ctx.fillRect(-r * 2.2, -r * 0.16, r * 2.6, r * 0.32);
      ctx.fillStyle = p.color;
      ctx.beginPath();
      ctx.moveTo(r * 1.1, 0);
      ctx.lineTo(r * 0.3, -r * 0.5);
      ctx.lineTo(r * 0.3, r * 0.5);
      ctx.closePath();
      ctx.fill();
      ctx.fillStyle = p.color;
      ctx.beginPath();
      ctx.moveTo(-r * 2.2, 0);
      ctx.lineTo(-r * 2.7, -r * 0.4);
      ctx.lineTo(-r * 1.8, 0);
      ctx.lineTo(-r * 2.7, r * 0.4);
      ctx.closePath();
      ctx.fill();
      break;
    }
    case 'lightning': {
      // Короткая молния за головой: от точки следа назад или от пяти размеров позади.
      const from = pts.length ? pts[Math.max(0, pts.length - 4)] : { x: s.x - Math.cos(angle) * r * 5, y: s.y - Math.sin(angle) * r * 5 };
      drawBolt(ctx, from.x, from.y, s.x, s.y, { color: p.color, width: r * 0.55, alpha: 1, now, seed: s.id, branches: 1 });
      glow(ctx, s.x, s.y, r * 1.8, p.color2, 0.8 * g);
      break;
    }
    case 'blade': {
      const spin = now * (4 + p.spin / 8);
      pts.forEach((pt, i) => {
        const q = (i + 1) / pts.length;
        ctx.strokeStyle = rgba(p.color, q * 0.3);
        ctx.lineWidth = r * 0.5 * q;
        ctx.beginPath();
        ctx.arc(pt.x, pt.y, r * 0.8, spin, spin + 1.8);
        ctx.stroke();
      });
      ctx.translate(s.x, s.y);
      ctx.rotate(p.spin ? spin * 3 : angle);
      glow(ctx, 0, 0, r * 1.8, p.color2, 0.3 * g);
      ctx.fillStyle = p.color;
      ctx.beginPath();
      ctx.arc(0, 0, r * 1.1, -Math.PI * 0.9, Math.PI * 0.9);
      ctx.arc(r * 0.45, 0, r * 0.85, Math.PI * 0.9, -Math.PI * 0.9, true);
      ctx.closePath();
      ctx.fill();
      ctx.strokeStyle = p.color2;
      ctx.lineWidth = r * 0.1;
      ctx.stroke();
      break;
    }
    case 'fire': {
      pts.forEach((pt, i) => {
        const q = (i + 1) / pts.length;
        const j = (rnd(now * 20 + i + s.id) - 0.5) * r * 0.5;
        glow(ctx, pt.x + j, pt.y + j * 0.6, r * (0.35 + 0.8 * q), q > 0.5 ? p.color : p.color2, q * 0.55);
      });
      glow(ctx, s.x, s.y, r * 2.4, p.color, 0.5 * g);
      glow(ctx, s.x, s.y, r * 1.2, p.color, 0.95);
      glow(ctx, s.x, s.y, r * 0.65, p.color2, 1);
      break;
    }
    case 'ice': {
      pts.forEach((pt, i) => {
        const q = (i + 1) / pts.length;
        ctx.fillStyle = rgba(p.color, q * 0.4);
        ctx.beginPath();
        ctx.arc(pt.x + (rnd(i + s.id * 3) - 0.5) * r * 0.8, pt.y + (rnd(i * 5 + s.id) - 0.5) * r * 0.8, r * 0.2 * q, 0, Math.PI * 2);
        ctx.fill();
      });
      ctx.translate(s.x, s.y);
      ctx.rotate(angle + now * (p.spin / 25));
      glow(ctx, 0, 0, r * 2.2, p.color, 0.5 * g);
      ctx.fillStyle = p.color;
      ctx.beginPath();
      ctx.moveTo(r * 1.3, 0);
      ctx.lineTo(0, -r * 0.55);
      ctx.lineTo(-r * 0.9, 0);
      ctx.lineTo(0, r * 0.55);
      ctx.closePath();
      ctx.fill();
      ctx.fillStyle = rgba(p.color2, 0.85);
      ctx.beginPath();
      ctx.moveTo(r * 1.3, 0);
      ctx.lineTo(0, -r * 0.55);
      ctx.lineTo(-r * 0.1, 0);
      ctx.closePath();
      ctx.fill();
      break;
    }
    case 'shadow': {
      pts.forEach((pt, i) => {
        const q = (i + 1) / pts.length;
        glow(ctx, pt.x + (rnd(i + now * 8) - 0.5) * r, pt.y + (rnd(i * 3 + now * 8) - 0.5) * r, r * (0.5 + 0.9 * q), p.color, q * 0.5);
      });
      for (let i = 0; i < 4; i++) {
        const a = now * 3 + i * 1.6;
        glow(ctx, s.x + Math.cos(a) * r * 0.45, s.y + Math.sin(a * 1.3) * r * 0.45, r * 1.1, p.color, 0.8);
      }
      glow(ctx, s.x, s.y, r * 0.8, p.color2, 0.5 * g + 0.2);
      break;
    }
    case 'sparks': {
      pts.forEach((pt, i) => {
        const q = (i + 1) / pts.length;
        ctx.fillStyle = rgba(p.color, q * 0.6);
        ctx.beginPath();
        ctx.arc(pt.x + (rnd(i * 2 + s.id) - 0.5) * r, pt.y + (rnd(i * 7 + s.id) - 0.5) * r, r * 0.16 * q, 0, Math.PI * 2);
        ctx.fill();
      });
      glow(ctx, s.x, s.y, r * 1.8, p.color, 0.45 * g);
      const spin = now * (3 + p.spin / 10);
      for (let i = 0; i < 6; i++) {
        const a = spin + (i * Math.PI * 2) / 6;
        const d = r * (0.5 + 0.5 * rnd(i + s.id));
        ctx.fillStyle = i % 2 ? p.color : p.color2;
        ctx.beginPath();
        ctx.arc(s.x + Math.cos(a) * d, s.y + Math.sin(a) * d, r * 0.17, 0, Math.PI * 2);
        ctx.fill();
      }
      glow(ctx, s.x, s.y, r * 0.6, p.color2, 1);
      break;
    }
    case 'shell': {
      // Чугунное ядро: тёмный шар с бликом, за ним растущий дым.
      pts.forEach((pt, i) => {
        const q = (i + 1) / pts.length;
        const j = (rnd(i * 3 + s.id) - 0.5) * r * 0.5;
        glow(ctx, pt.x + j, pt.y - j, r * (1.3 - 0.6 * q), '#8a8378', (0.1 + q * 0.25) * (0.6 + g * 0.4));
      });
      glow(ctx, s.x, s.y, r * 1.5, '#ff8a3a', 0.18 * g);
      ctx.fillStyle = p.color;
      ctx.beginPath();
      ctx.arc(s.x, s.y, r * 0.85, 0, Math.PI * 2);
      ctx.fill();
      ctx.strokeStyle = rgba(p.color2, 0.45);
      ctx.lineWidth = r * 0.08;
      ctx.stroke();
      glow(ctx, s.x - r * 0.28, s.y - r * 0.28, r * 0.5, p.color2, 0.7);
      break;
    }
    case 'bullet': {
      // Латунная пуля с яркой трассой позади.
      const tail = pts.length ? pts[Math.max(0, pts.length - 6)] : { x: s.x - Math.cos(angle) * r * 7, y: s.y - Math.sin(angle) * r * 7 };
      const gr = ctx.createLinearGradient(tail.x, tail.y, s.x, s.y);
      gr.addColorStop(0, rgba(p.color, 0));
      gr.addColorStop(1, rgba(p.color2, 0.95));
      ctx.strokeStyle = gr;
      ctx.lineWidth = r * 0.5;
      ctx.lineCap = 'round';
      ctx.beginPath();
      ctx.moveTo(tail.x, tail.y);
      ctx.lineTo(s.x, s.y);
      ctx.stroke();
      ctx.translate(s.x, s.y);
      ctx.rotate(angle);
      glow(ctx, 0, 0, r * 1.5, p.color, 0.5 * g);
      ctx.fillStyle = p.color;
      ctx.beginPath();
      ctx.moveTo(r * 0.9, 0);
      ctx.quadraticCurveTo(r * 0.5, -r * 0.38, -r * 0.5, -r * 0.34);
      ctx.lineTo(-r * 0.5, r * 0.34);
      ctx.quadraticCurveTo(r * 0.5, r * 0.38, r * 0.9, 0);
      ctx.fill();
      ctx.fillStyle = p.color2;
      ctx.fillRect(-r * 0.2, -r * 0.12, r * 0.7, r * 0.12);
      break;
    }
    case 'beam': {
      // Луч: длинная прямая светящаяся линия до головы и кольцо удара воздуха на конце.
      const len = r * 38;
      const back = pts.length ? pts[0] : { x: s.x - Math.cos(angle) * len, y: s.y - Math.sin(angle) * len };
      const bx = s.x - back.x;
      const by = s.y - back.y;
      const d = Math.hypot(bx, by) || 1;
      const k = Math.max(1, len / d);
      const x0 = s.x - bx * k;
      const y0 = s.y - by * k;
      const gr = ctx.createLinearGradient(x0, y0, s.x, s.y);
      gr.addColorStop(0, rgba(p.color, 0));
      gr.addColorStop(0.7, rgba(p.color, 0.35));
      gr.addColorStop(1, rgba(p.color2, 1));
      ctx.lineCap = 'round';
      ctx.strokeStyle = gr;
      ctx.lineWidth = r * 0.9 * (0.5 + g);
      ctx.globalAlpha = 0.35;
      ctx.beginPath();
      ctx.moveTo(x0, y0);
      ctx.lineTo(s.x, s.y);
      ctx.stroke();
      ctx.globalAlpha = 1;
      ctx.lineWidth = r * 0.32;
      ctx.stroke();
      ctx.strokeStyle = rgba('#ffffff', 0.95);
      ctx.lineWidth = r * 0.1;
      ctx.beginPath();
      ctx.moveTo(s.x - Math.cos(angle) * r * 14, s.y - Math.sin(angle) * r * 14);
      ctx.lineTo(s.x, s.y);
      ctx.stroke();
      glow(ctx, s.x, s.y, r * 1.6, p.color2, 0.9);
      ctx.strokeStyle = rgba(p.color, 0.8);
      ctx.lineWidth = r * 0.12;
      ctx.beginPath();
      ctx.ellipse(s.x, s.y, r * 0.35, r * 1.1, angle, 0, Math.PI * 2);
      ctx.stroke();
      break;
    }
    case 'rocket': {
      // Ракета: корпус, нос, оперение, пламя и дымный хвост.
      pts.forEach((pt, i) => {
        const q = (i + 1) / pts.length;
        const j = (rnd(i * 5 + s.id) - 0.5) * r * 0.45;
        glow(ctx, pt.x + j, pt.y + j * 0.7, r * (1.1 - 0.5 * q), '#9a9288', (0.08 + q * 0.3) * 0.9);
      });
      ctx.translate(s.x, s.y);
      ctx.rotate(angle);
      const fl = 0.8 + 0.4 * rnd(now * 30 + s.id);
      glow(ctx, -r * 1.5, 0, r * 1.8 * fl, p.color2, 0.85 * g + 0.1);
      ctx.fillStyle = p.color2;
      ctx.beginPath();
      ctx.moveTo(-r * 0.9, 0);
      ctx.lineTo(-r * (1.9 + 0.9 * fl), -r * 0.01);
      ctx.lineTo(-r * 0.9, r * 0.01);
      ctx.moveTo(-r * 0.8, -r * 0.28);
      ctx.lineTo(-r * (1.7 + 0.8 * fl), 0);
      ctx.lineTo(-r * 0.8, r * 0.28);
      ctx.closePath();
      ctx.fill();
      ctx.fillStyle = '#d9d4c8';
      ctx.fillRect(-r * 0.9, -r * 0.26, r * 1.5, r * 0.52);
      ctx.fillStyle = p.color;
      ctx.beginPath();
      ctx.moveTo(r * 1.25, 0);
      ctx.quadraticCurveTo(r * 0.8, -r * 0.3, r * 0.6, -r * 0.26);
      ctx.lineTo(r * 0.6, r * 0.26);
      ctx.quadraticCurveTo(r * 0.8, r * 0.3, r * 1.25, 0);
      ctx.fill();
      ctx.beginPath();
      ctx.moveTo(-r * 0.9, -r * 0.26);
      ctx.lineTo(-r * 1.3, -r * 0.7);
      ctx.lineTo(-r * 0.4, -r * 0.26);
      ctx.moveTo(-r * 0.9, r * 0.26);
      ctx.lineTo(-r * 1.3, r * 0.7);
      ctx.lineTo(-r * 0.4, r * 0.26);
      ctx.fill();
      break;
    }
    case 'pellet': {
      // Картечь: тусклый свинцовый шарик с коротким следом.
      pts.slice(-3).forEach((pt, i, a) => {
        ctx.fillStyle = rgba(p.color, ((i + 1) / a.length) * 0.35);
        ctx.beginPath();
        ctx.arc(pt.x, pt.y, r * 0.3, 0, Math.PI * 2);
        ctx.fill();
      });
      ctx.fillStyle = p.color;
      ctx.beginPath();
      ctx.arc(s.x, s.y, r * 0.5, 0, Math.PI * 2);
      ctx.fill();
      ctx.strokeStyle = rgba('#3a2f20', 0.5);
      ctx.lineWidth = r * 0.07;
      ctx.stroke();
      glow(ctx, s.x - r * 0.15, s.y - r * 0.15, r * 0.25, p.color2, 0.9);
      break;
    }
  }
  ctx.restore();
}

/** Вспышка у карты. `age` 0..1. */
export function drawMuzzle(ctx: CanvasRenderingContext2D, preset: FxPreset, x: number, y: number, angle: number, age: number) {
  const m = preset.muzzle;
  if (m.kind === 'none') return;
  const r = (420 * m.size) / 100;
  const px = x + Math.cos(angle) * 520;
  const py = y + Math.sin(angle) * 520;
  ctx.save();
  ctx.globalAlpha = 1 - age;
  if (m.kind === 'flash') {
    glow(ctx, px, py, r * (1.3 - age * 0.4), m.color, 0.95);
  } else if (m.kind === 'ring') {
    ctx.strokeStyle = m.color;
    ctx.lineWidth = r * 0.12 * (1 - age);
    ctx.beginPath();
    ctx.arc(px, py, r * (0.3 + age * 0.9), 0, Math.PI * 2);
    ctx.stroke();
  } else {
    ctx.strokeStyle = m.color;
    ctx.lineCap = 'round';
    ctx.lineWidth = r * 0.07;
    const n = 8;
    for (let i = 0; i < n; i++) {
      const a = angle + (i / (n - 1) - 0.5) * 1.6;
      const d0 = r * (0.2 + age * 0.5);
      const d1 = d0 + r * 0.45 * (1 - age);
      ctx.beginPath();
      ctx.moveTo(px + Math.cos(a) * d0, py + Math.sin(a) * d0);
      ctx.lineTo(px + Math.cos(a) * d1, py + Math.sin(a) * d1);
      ctx.stroke();
    }
    glow(ctx, px, py, r * 0.6, m.color, 0.6);
  }
  ctx.restore();
}

/** Попадание: круг, крест или брызги на месте удара. `age` 0..1. */
export function drawImpact(ctx: CanvasRenderingContext2D, preset: FxPreset, x: number, y: number, age: number, seed: number) {
  const m = preset.impact;
  if (m.kind === 'none') return;
  const r = (520 * m.size) / 100;
  ctx.save();
  ctx.globalAlpha = 1 - age * age;
  if (m.kind === 'ring') {
    ctx.strokeStyle = m.color;
    ctx.lineWidth = r * 0.14 * (1 - age);
    ctx.beginPath();
    ctx.arc(x, y, r * (0.25 + age * 0.85), 0, Math.PI * 2);
    ctx.stroke();
    glow(ctx, x, y, r * 0.6 * (1 - age), m.color, 0.5);
  } else if (m.kind === 'cross') {
    ctx.strokeStyle = m.color;
    ctx.lineCap = 'round';
    ctx.lineWidth = r * 0.12 * (1 - age);
    const d = r * (0.3 + age * 0.5);
    ctx.rotate(0);
    for (const a of [Math.PI / 4, -Math.PI / 4]) {
      ctx.beginPath();
      ctx.moveTo(x - Math.cos(a) * d, y - Math.sin(a) * d);
      ctx.lineTo(x + Math.cos(a) * d, y + Math.sin(a) * d);
      ctx.stroke();
    }
    glow(ctx, x, y, r * 0.4, m.color, 0.6);
  } else if (m.kind === 'splash') {
    ctx.fillStyle = m.color;
    const n = 9;
    for (let i = 0; i < n; i++) {
      const a = (i / n) * Math.PI * 2 + rnd(seed + i) * 0.6;
      const d = r * (0.25 + 0.55 * age) * (0.6 + 0.6 * rnd(seed * 3 + i));
      ctx.beginPath();
      ctx.arc(x + Math.cos(a) * d, y + Math.sin(a) * d, r * 0.13 * (1 - age) * (0.6 + rnd(seed + i * 5)), 0, Math.PI * 2);
      ctx.fill();
    }
    glow(ctx, x, y, r * 0.7 * (1 - age * 0.5), m.color, 0.55);
  } else {
    glow(ctx, x, y, r * (0.4 + age * 0.8), m.color, 0.85);
  }
  ctx.restore();
}
