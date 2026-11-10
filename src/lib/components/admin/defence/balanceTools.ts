// Числа баланса в форме: разворот группами ↔ плоский вид по путям, показ в
// понятных единицах (секунды, клетки), разбор введённого, сравнение.

import type { BalanceField, BalanceNumbers } from '$lib/defence/types';

export const STEPS_PER_SECOND = 30;

/** `{ boss: { beamLife: 300 } }` → `{ 'boss.beamLife': 300 }`. */
export function flatten(n: BalanceNumbers): Record<string, number> {
  const out: Record<string, number> = {};
  for (const [group, body] of Object.entries(n ?? {})) {
    if (!body || typeof body !== 'object') continue;
    for (const [key, v] of Object.entries(body)) if (typeof v === 'number') out[`${group}.${key}`] = v;
  }
  return out;
}

/** Обратно: плоский вид → группы, как ждёт сервер. */
export function nest(flat: Record<string, number>): BalanceNumbers {
  const out: BalanceNumbers = {};
  for (const [path, v] of Object.entries(flat)) {
    const [group, key] = path.split('.');
    (out[group] ??= {})[key] = v;
  }
  return out;
}

/** Все числа по умолчанию, плоско. */
export function defaultsOf(fields: BalanceField[]): Record<string, number> {
  return Object.fromEntries(fields.map((f) => [f.path, f.default]));
}

/** Число из набора, дополненное умолчаниями: чего в наборе нет — по умолчанию. */
export function withDefaults(fields: BalanceField[], n: BalanceNumbers): Record<string, number> {
  return { ...defaultsOf(fields), ...flatten(n) };
}

/** Во что переводится единица при показе: делитель и число знаков после запятой. */
function scaleOf(f: BalanceField): { div: number; digits: number } {
  if (f.unit === 'steps') return { div: STEPS_PER_SECOND, digits: 2 };
  if (f.unit === 'milli') return { div: 1000, digits: 2 };
  return { div: 1, digits: 0 };
}

/** Число в показываемой единице: шаги — секунды, тысячные клетки — клетки. */
export function toShown(f: BalanceField, raw: number): number {
  const { div, digits } = scaleOf(f);
  return div === 1 ? raw : Number((raw / div).toFixed(digits));
}

/** Введённое в показываемой единице → число движка, в жёстких пределах. */
export function fromShown(f: BalanceField, shown: number): number {
  const { div } = scaleOf(f);
  const raw = Math.round(shown * div);
  return Math.min(f.hard[1], Math.max(f.hard[0], raw));
}

/** Подпись единицы: секунды, клетки и т. п. по ключу перевода. */
export function unitKey(f: BalanceField): string {
  return `adminBalUnit_${f.unit}`;
}

/** Строка «10 с», «1,5 кл.», «150 %» для списков и сравнения. */
export function shownText(f: BalanceField, raw: number, unit: string): string {
  return `${toShown(f, raw)}${unit ? ' ' + unit : ''}`;
}

export function outOfRange(f: BalanceField, raw: number): boolean {
  return raw < f.soft[0] || raw > f.soft[1];
}

/** Пути чисел, которые различаются у двух наборов. */
export function changedPaths(fields: BalanceField[], a: Record<string, number>, b: Record<string, number>): string[] {
  return fields.filter((f) => (a[f.path] ?? f.default) !== (b[f.path] ?? f.default)).map((f) => f.path);
}

/** Вредители в таблице «вредитель × свойство» и её столбцы; пути — `pests.<вредитель><Свойство>`. */
export const PEST_ROWS = ['mouse', 'moth', 'damp', 'sunbeam', 'cat', 'sunBoss', 'fireBeam'] as const;
export const PEST_COLS = ['Hp', 'Armor', 'Speed', 'Hit', 'Period', 'Range', 'Radius', 'Knockback'] as const;
export const matrixPath = (row: string, col: string) => `pests.${row}${col}`;
export const MATRIX_PATHS: ReadonlySet<string> = new Set(PEST_ROWS.flatMap((r) => PEST_COLS.map((c) => matrixPath(r, c))));

/**
 * Числа, которые сильнее всего двигали результат бота: каждое число поднимали в
 * 1,5 раза и смотрели, сколько волн проходит отряд из 1 и 3 карт (8 партий).
 * Бот — не человек, список показывает, где искать, а не какое значение верно.
 */
export const MAIN_NUMBERS = [
  'boss.period1',
  'rewards.offerSize',
  'pests.mouseSpeed',
  'boss.paceSolo',
  'pests.sunbeamBlock',
  'boss.queue',
  'abilities.shotSpeed',
  'boss.summonEvery',
  'economy.repairAmount',
  'heroes.hitPerPower',
  'pests.entrySpread',
  'pests.mouseHp',
  'pests.mothPeriod',
  'pests.mothHp',
] as const;
