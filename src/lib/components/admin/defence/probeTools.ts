// Проба ботом для админки: три размера отряда сразу и слова вместо ключей урона.
import { get } from 'svelte/store';
import { t } from '$lib/i18n';
import { api } from '$lib/api';
import type { BalanceNumbers, DefenceProbe, Group, PestKind } from '$lib/defence/types';
import { PEST_KEY } from '$lib/defence/ui/view';

export type CheckRow = { n: number; won: number; total: number; avg: number; waves: number; /** Сколько партий дошло до волны 1, 2, … */ reached: number[] };

/** Бот играет отрядами из 1, 2 и 3 карт одновременно; ничего не сохраняется. */
export async function runChecks(req: { hard: boolean; level: number; seeds?: number; balance?: BalanceNumbers; waves?: Group[][] }): Promise<CheckRow[]> {
  const list = await Promise.all(
    [1, 2, 3].map(async (n) => {
      const p = await api.adminDefenceProbe({ hard: req.hard, level: req.level, seeds: req.seeds ?? 10, squadSize: n, balance: req.balance, waves: req.waves });
      return { n, p };
    }),
  );
  return list.map(({ n, p }) => ({
    n,
    won: p.won,
    total: p.runs.length,
    avg: Math.round((p.runs.reduce((a, r) => a + r.cleared, 0) / Math.max(1, p.runs.length)) * 10) / 10,
    waves: p.reached.length,
    reached: p.reached,
  }));
}

/** Кто нанёс урон работе, словами. */
export function harmWord(key: string): string {
  const tt = get(t);
  const kind = (Object.keys(PEST_KEY) as PestKind[]).find((k) => k.toLowerCase() === key);
  if (kind) return tt(PEST_KEY[kind]);
  if (key === 'puddles') return tt('adminDefenceHarmPuddles');
  if (key === 'fire') return tt('adminDefenceHarmFire');
  return tt('adminDefenceHarmOther');
}

export function harmTotals(p: DefenceProbe): [string, number][] {
  const sum = new Map<string, number>();
  for (const r of p.runs) for (const [k, v] of r.harm) sum.set(k, (sum.get(k) ?? 0) + v);
  return [...sum.entries()].sort((a, b) => b[1] - a[1]);
}
