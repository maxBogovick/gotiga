// Подсказка о бонусах состава по тому, что видно по картам: раса и дальность.
// Это не правило: действующие бонусы считает движок (`team::active`). Щит с лечением
// и одинаковые помощники по картам отсюда не видны, их показывает «Подготовка» в партии.
import type { BattleCard } from '$lib/types/api';
import type { SquadBonus } from '$lib/defence/engine';

const ranged = (c: BattleCard) => (c.reach ?? 1) >= 2;

export const isRanged = ranged;

export function bonusesFor(cards: BattleCard[]): { kind: SquadBonus; on: boolean }[] {
  const races = cards.map((c) => c.raceId ?? '');
  const n = cards.length;
  return [
    { kind: 'sameRace', on: races.some((r) => r && races.filter((x) => x === r).length >= 2) },
    { kind: 'nearAndFar', on: cards.some((c) => !ranged(c)) && cards.some(ranged) },
    { kind: 'threeRaces', on: n >= 3 && races.every((r) => r) && new Set(races).size === n },
  ];
}
