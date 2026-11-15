// Вид оружия на странице: снаряд, вспышка выстрела, попадание. Только картинка и
// звук: правил боя это не меняет (§ 32, `TASKS-DEFENCE-WEAPONS.md`). Вид собран
// тем же устройством, что «Эффекты ударов» карт (`FxPreset`), поэтому рисуют его
// те же функции (`drawProjectile`, `drawMuzzle`, `drawImpact`). Уровень оружия
// виден глазом: снаряд крупнее, свечение и след длиннее, вспышка и попадание сильнее.

import type { FxPreset, WeaponKind } from './types';

/** Порядок видов, как в `weapons::KINDS` движка: по нему читается код оружия в снаряде. */
export const WEAPON_ORDER: WeaponKind[] = [
  'crossbow', 'shotgun', 'boomerang', 'iceStaff', 'chainLightning', 'firePots',
  'laser', 'mines', 'flamethrower', 'ram', 'magnet',
];

/** Оружие и уровень из кода `Shot::weapon`; нет — выстрел не из оружия. */
export function decodeWeapon(code: number | undefined): { kind: WeaponKind; level: number } | null {
  if (!code || code < 4) return null;
  const kind = WEAPON_ORDER[Math.floor(code / 4) - 1];
  return kind ? { kind, level: code % 4 } : null;
}

type Look = {
  projectile: [FxPreset['projectile']['kind'], string, string, number, number, number, number];
  muzzle: [FxPreset['muzzle']['kind'], string, number, number];
  impact: [FxPreset['impact']['kind'], string, number, number, number, number];
  sound: [string, string];
};

const LOOKS: Record<WeaponKind, Look> = {
  crossbow: { projectile: ['bolt', '#7a4b2a', '#f5e3c2', 90, 20, 40, 0], muzzle: ['flash', '#e8c58a', 70, 3], impact: ['cross', '#c89b5a', 80, 5, 10, 0], sound: ['arrow', 'soft'] },
  shotgun: { projectile: ['pellet', '#8c3f5a', '#ffd2a8', 70, 30, 20, 0], muzzle: ['burst', '#ffcf8a', 120, 10], impact: ['burst', '#d9825a', 70, 6, 20, 0], sound: ['', 'soft'] },
  boomerang: { projectile: ['blade', '#b07a1f', '#ffe08a', 110, 20, 50, 90], muzzle: ['ring', '#e8c06a', 70, 2], impact: ['cross', '#d9a83a', 80, 5, 10, 0], sound: ['', 'soft'] },
  iceStaff: { projectile: ['ice', '#3a86b8', '#e0f4ff', 100, 60, 60, 0], muzzle: ['burst', '#bfe6ff', 80, 6], impact: ['splash', '#8fd0f5', 90, 10, 5, 0], sound: ['ice', 'ice'] },
  chainLightning: { projectile: ['lightning', '#2f6fd6', '#cfe2ff', 90, 60, 30, 0], muzzle: ['flash', '#a9c8ff', 90, 5], impact: ['burst', '#7fb0ff', 70, 6, 10, 0], sound: ['', 'zap'] },
  firePots: { projectile: ['fire', '#c4501f', '#ffd27a', 130, 70, 70, 0], muzzle: ['burst', '#ffb04a', 90, 6], impact: ['splash', '#ff9a3c', 120, 16, 35, 5], sound: ['', 'fire'] },
  laser: { projectile: ['beam', '#c0263f', '#ffd0d6', 80, 50, 0, 0], muzzle: ['flash', '#ff7a8a', 70, 3], impact: ['burst', '#ff5a70', 60, 4, 5, 0], sound: ['', 'zap'] },
  mines: { projectile: ['shell', '#4a4a52', '#bdbdc6', 100, 0, 0, 0], muzzle: ['ring', '#9a9aa6', 60, 0], impact: ['splash', '#ff9a3c', 110, 14, 40, 6], sound: ['', 'shadow'] },
  flamethrower: { projectile: ['fire', '#d9731f', '#ffe08a', 90, 60, 40, 0], muzzle: ['burst', '#ff9a3c', 80, 5], impact: ['burst', '#ff8a2a', 70, 5, 8, 0], sound: ['', 'fire'] },
  ram: { projectile: ['bullet', '#5a6b3a', '#d8e4b0', 100, 20, 30, 0], muzzle: ['ring', '#a6b878', 100, 6], impact: ['cross', '#c8d49a', 100, 8, 40, 8], sound: ['', 'shadow'] },
  magnet: { projectile: ['orb', '#6a3f9a', '#e6d2ff', 90, 50, 30, 0], muzzle: ['ring', '#c9a8f0', 100, 4], impact: ['ring', '#b894e6', 90, 6, 10, 0], sound: ['', 'magic'] },
};

const cache = new Map<string, FxPreset>();

/** Вид оружия на уровне 1–3: чем выше уровень, тем крупнее, ярче и сильнее отдача. */
export function weaponPreset(kind: WeaponKind, level: number): FxPreset {
  const lv = Math.max(1, Math.min(3, level));
  const key = `${kind}:${lv}`;
  const hit = cache.get(key);
  if (hit) return hit;
  const l = LOOKS[kind];
  const up = lv - 1;
  const [pk, c1, c2, size, glow, trail, spin] = l.projectile;
  const [mk, mc, msize, mpart] = l.muzzle;
  const [ik, ic, isize, ipart, ishake, ifreeze] = l.impact;
  const preset: FxPreset = {
    id: `weapon-${kind}-${lv}`,
    name: kind,
    projectile: { kind: pk, color: c1, color2: lv === 3 ? '#ffffff' : c2, size: size * (1 + 0.22 * up), glow: Math.min(100, glow + 18 * up), trail: Math.min(100, trail + 12 * up), spin },
    muzzle: { kind: mk, color: mc, size: msize * (1 + 0.25 * up), particles: mpart + 3 * up },
    impact: { kind: ik, color: ic, size: isize * (1 + 0.2 * up), particles: ipart + 3 * up, shake: ishake + 10 * up, freeze: ifreeze + 2 * up },
    sound: { shot: l.sound[0], hit: l.sound[1], volume: 60 },
    throw: { kind: '', color: '', size: 0 },
    area: { kind: '', color: '', size: 0 },
    special: { kind: '', color: '', size: 0 },
    mine: false,
  };
  cache.set(key, preset);
  return preset;
}

/** Насколько сильно отдаёт выстрел: от 0 до 1; по нему тряска поля и отдача карты. */
export function recoil(kind: WeaponKind, level: number): number {
  const base: Record<WeaponKind, number> = {
    crossbow: 0.25, shotgun: 0.8, boomerang: 0.15, iceStaff: 0.15, chainLightning: 0.3, firePots: 0.45,
    laser: 0, mines: 0.1, flamethrower: 0.05, ram: 1, magnet: 0.2,
  };
  return Math.min(1, base[kind] * (1 + 0.15 * (level - 1)));
}

/** Ступень вида: 0 обычное, 1 редкое, 2 сильное (как `weapons::tier` движка). */
export function tierOf(kind: WeaponKind): 0 | 1 | 2 {
  if (kind === 'laser' || kind === 'mines' || kind === 'ram') return 2;
  if (kind === 'chainLightning' || kind === 'firePots' || kind === 'flamethrower' || kind === 'magnet') return 1;
  return 0;
}

/** Цвет обода по ступени: бронзовый, синий, золотой. */
export const TIER_COLOR = ['#a8794a', '#3a7fd0', '#e0a81c'] as const;

/** Виды, у которых летит снаряд (`Shot`): у остальных вспышка и луч рисуются отдельно. */
export const FLIES: ReadonlySet<WeaponKind> = new Set(['crossbow', 'shotgun', 'boomerang', 'iceStaff', 'firePots']);

/** Цвет значка и эффектов вида (тот же, что у снаряда). */
export function weaponColor(kind: WeaponKind): string {
  return LOOKS[kind].projectile[1];
}
