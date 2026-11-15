// Динамика выстрела в «Обороне работы»: отдача, растяжение снаряда, вспышка,
// тряска поля, остановка кадра, отбрасывание попавшего, частицы, замедление.
// Только картинка и время страницы: правила боя и переигровка этого не видят.
// Выбор варианта лежит в `gotiga_defence_dyn`; на уровне «Минимум» динамика не действует.

import { START, drawProjectile, type Act, type ShotLike } from './attackfx';
import type { Fx } from './fx';
import type { FxPreset, FxProjectileKind } from './types';

export interface Dyn {
  id: string;
  /** Отдача карты при выстреле: на сколько единиц и сколько секунд. */
  recoil: number;
  recoilSec: number;
  /** Растяжение снаряда вдоль полёта (1 — без растяжения). */
  stretch: number;
  /** Во сколько раз снаряд больше в первые 0,12 с (1 — без этого). */
  pop: number;
  /** Размер снаряда относительно обычного. */
  size: number;
  /** Длина следа относительно обычной. */
  trail: number;
  /** Сколько частиц добавить к вспышке выстрела. */
  muzzleParticles: number;
  /** Тряска поля на выстрел и на попадание, 0..1. */
  shotShake: number;
  hitShake: number;
  /** Остановка кадра на попадании, секунд. */
  hitStop: number;
  /** Как далеко откидывает попавшего (единицы) и за сколько секунд возвращает. */
  knock: number;
  knockSec: number;
  /** Частицы попадания: сколько и как быстро. */
  hitParticles: number;
  hitSpeed: number;
  /** Замедление времени после попадания: секунд и во сколько раз медленнее (0 — нет). */
  slowSec: number;
  slowScale: number;
  /** Свой вид снаряда вместо вида карты: пусто — как у карты. */
  kind?: FxProjectileKind;
  color?: string;
  color2?: string;
}

/** Виды со своей формой: растяжение вдоль полёта им не нужно. */
const OWN_SHAPE: FxProjectileKind[] = ['shell', 'bullet', 'beam', 'rocket', 'pellet'];

/** «Сейчас»: как было до выбора. Нужен как точка отсчёта на странице сравнения. */
export const DYN_NOW: Dyn = {
  id: 'now',
  recoil: 260,
  recoilSec: 0.12,
  stretch: 1,
  pop: 1,
  size: 1,
  trail: 1,
  muzzleParticles: 0,
  shotShake: 0,
  hitShake: 0,
  hitStop: 0,
  knock: 0,
  knockSec: 0.15,
  hitParticles: 0,
  hitSpeed: 4000,
  slowSec: 0,
  slowScale: 1,
};

/** Пять вариантов, от спокойного к самому резкому. */
export const DYNAMICS: Dyn[] = [
  { id: 'soft', recoil: 380, recoilSec: 0.18, stretch: 1, pop: 1.5, size: 1.4, trail: 1.3, muzzleParticles: 4, shotShake: 0, hitShake: 0.04, hitStop: 0, knock: 260, knockSec: 0.2, hitParticles: 6, hitSpeed: 3500, slowSec: 0, slowScale: 1 },
  { id: 'snappy', recoil: 600, recoilSec: 0.1, stretch: 2.2, pop: 1.8, size: 1.3, trail: 0.7, muzzleParticles: 3, shotShake: 0.05, hitShake: 0.12, hitStop: 0.04, knock: 650, knockSec: 0.12, hitParticles: 8, hitSpeed: 6000, slowSec: 0, slowScale: 1 },
  { id: 'heavy', recoil: 1100, recoilSec: 0.22, stretch: 1.4, pop: 2.2, size: 1.8, trail: 1, muzzleParticles: 8, shotShake: 0.22, hitShake: 0.35, hitStop: 0.09, knock: 1100, knockSec: 0.25, hitParticles: 14, hitSpeed: 6500, slowSec: 0, slowScale: 1 },
  { id: 'sparks', recoil: 450, recoilSec: 0.14, stretch: 1.6, pop: 1.6, size: 1.4, trail: 1.8, muzzleParticles: 14, shotShake: 0, hitShake: 0.1, hitStop: 0.03, knock: 400, knockSec: 0.15, hitParticles: 24, hitSpeed: 8500, slowSec: 0, slowScale: 1 },
  { id: 'slowmo', recoil: 700, recoilSec: 0.2, stretch: 2.6, pop: 1.3, size: 1.5, trail: 2.2, muzzleParticles: 6, shotShake: 0.12, hitShake: 0.4, hitStop: 0.06, knock: 800, knockSec: 0.22, hitParticles: 12, hitSpeed: 6000, slowSec: 0.35, slowScale: 0.35 },
];

export const DYN_IDS = ['now', ...DYNAMICS.map((d) => d.id)];

const KEY = 'gotiga_defence_dyn';

const KEY_CUSTOM = 'gotiga_defence_dyn_custom';

/** Свой вариант из лаборатории: числа лежат в браузере целиком. */
export function saveCustomDyn(d: Dyn) {
  try {
    localStorage.setItem(KEY_CUSTOM, JSON.stringify({ ...d, id: 'custom' }));
    localStorage.setItem(KEY, 'custom');
  } catch {
    // Выбор живёт до перезагрузки.
  }
}

function customDyn(): Dyn | null {
  try {
    const raw = localStorage.getItem(KEY_CUSTOM);
    return raw ? { ...DYN_NOW, ...JSON.parse(raw), id: 'custom' } : null;
  } catch {
    return null;
  }
}

export function dynById(id: string | null | undefined): Dyn | null {
  if (!id || id === 'now') return null;
  if (id === 'custom') return customDyn();
  return DYNAMICS.find((d) => d.id === id) ?? null;
}

/** Вариант, пока игрок не выбрал свой: заметный выстрел и отброс, без тяжёлой тряски. */
export const DYN_DEFAULT = 'snappy';

/** Выбранный вариант; `null` — «как раньше» (игрок выбрал его сам). */
export function loadDyn(): Dyn | null {
  try {
    const v = localStorage.getItem(KEY);
    return dynById(v === null ? DYN_DEFAULT : v);
  } catch {
    return dynById(DYN_DEFAULT);
  }
}

export function saveDyn(id: string) {
  try {
    localStorage.setItem(KEY, id);
  } catch {
    // Выбор живёт до перезагрузки.
  }
}

export function savedDynId(): string {
  try {
    const v = localStorage.getItem(KEY);
    if (v === null) return DYN_DEFAULT;
    return v === 'now' || dynById(v) ? v : DYN_DEFAULT;
  } catch {
    return DYN_DEFAULT;
  }
}

/** Выстрел: отдача карты, добавка к вспышке, тряска. `dir` — угол выстрела. */
export function onShot(fx: Fx, d: Dyn, key: string, x: number, y: number, dir: number, color: string, now: number) {
  fx.kick(key, -Math.cos(dir) * d.recoil, -Math.sin(dir) * d.recoil, now, d.recoilSec);
  if (d.muzzleParticles > 0) fx.dynBurst(x + Math.cos(dir) * 500, y + Math.sin(dir) * 500, d.muzzleParticles, color, 4500, now);
  if (d.shotShake > 0) fx.dynShake(d.shotShake);
}

/** Попадание по вредителю `key`: откидывание вдоль выстрела, частицы, тряска, остановка кадра, замедление. */
export function onHit(fx: Fx, d: Dyn, key: string, x: number, y: number, dir: number, color: string, now: number) {
  if (d.knock > 0) fx.kick(key, Math.cos(dir) * d.knock, Math.sin(dir) * d.knock, now, d.knockSec);
  if (d.hitParticles > 0) fx.dynBurst(x, y, d.hitParticles, color, d.hitSpeed, now);
  if (d.hitShake > 0) fx.dynShake(d.hitShake);
  if (d.hitStop > 0) fx.dynFreeze(now, d.hitStop);
  if (d.slowSec > 0) fx.dynSlow(d.slowSec, d.slowScale);
}

/** Снаряд с растяжением, «вылетом» (увеличен в начале пути) и длиной следа варианта. `age` — секунды в полёте. */
export function drawShot(ctx: CanvasRenderingContext2D, preset: FxPreset, s: ShotLike, trail: { x: number; y: number }[] | undefined, now: number, d: Dyn | null, age: number, simple: boolean) {
  if (!d || simple) {
    drawProjectile(ctx, preset, s, trail, now, true, simple);
    return;
  }
  const pop = 1 + (d.pop - 1) * Math.max(0, 1 - age / 0.12);
  const p = s.area > 0 || !d.kind ? preset.projectile : { ...START[d.kind].projectile, color: d.color || START[d.kind].projectile.color, color2: d.color2 || START[d.kind].projectile.color2 };
  const shaped: FxPreset = { ...preset, projectile: { ...p, size: p.size * pop * d.size, trail: Math.min(100, p.trail * Math.min(1, d.trail)) } };
  const angle = s.vx || s.vy ? Math.atan2(s.vy, s.vx) : 0;
  ctx.save();
  if (d.stretch !== 1 && !OWN_SHAPE.includes(shaped.projectile.kind)) {
    ctx.translate(s.x, s.y);
    ctx.rotate(angle);
    ctx.scale(d.stretch, 1);
    ctx.rotate(-angle);
    ctx.translate(-s.x, -s.y);
  }
  drawProjectile(ctx, shaped, s, trail, now, true, false);
  ctx.restore();
}

/** Сколько точек следа хранить: обычно 12. */
export function trailMax(d: Dyn | null): number {
  return Math.round(12 * Math.max(1, d?.trail ?? 1));
}

export type { Act };
