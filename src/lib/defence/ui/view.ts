// Общее для панелей «Обороны работы»: таблицы ключей перевода и малые функции
// вида. Правил игры здесь нет — они в движке (`defence-core`).

import { cardCopy } from '$lib/battles';
import type { Lang, TranslationKey } from '$lib/i18n';
import type { BattleCard } from '$lib/types/api';
import type { Action, Group, Item, LandKind, Material, PestKind, Reward, Side, SquadBonus, WeaponKind } from '$lib/defence/engine';

export const MATERIAL_KEY: Record<Material, TranslationKey> = {
  ceramic: 'defenceMaterialCeramic',
  cloth: 'defenceMaterialCloth',
  metal: 'defenceMaterialMetal',
  wood: 'defenceMaterialWood',
  resin: 'defenceMaterialResin',
};
export const PEST_KEY: Record<PestKind, TranslationKey> = {
  mouse: 'defencePestMouse',
  moth: 'defencePestMoth',
  damp: 'defencePestDamp',
  sunbeam: 'defencePestSunbeam',
  cat: 'defencePestCat',
  sunBoss: 'defencePestSunBoss',
  fireBeam: 'defencePestFireBeam',
  thief: 'defencePestThief',
  alpha: 'defencePestAlpha',
  queen: 'defencePestQueen',
};
export const PEST_TEXT_KEY: Record<PestKind, TranslationKey> = {
  mouse: 'defencePestMouseText',
  moth: 'defencePestMothText',
  damp: 'defencePestDampText',
  sunbeam: 'defencePestSunbeamText',
  cat: 'defencePestCatText',
  sunBoss: 'defencePestSunBossText',
  fireBeam: 'defencePestFireBeamText',
  thief: 'defencePestThiefText',
  alpha: 'defencePestAlphaText',
  queen: 'defencePestQueenText',
};
export const SIDE_KEY: Record<Side, TranslationKey> = {
  top: 'defenceSideTop',
  right: 'defenceSideRight',
  bottom: 'defenceSideBottom',
  left: 'defenceSideLeft',
};
export const ACTION_KEY: Record<Action, TranslationKey> = {
  shot: 'defenceActionShot',
  area: 'defenceActionArea',
  throw: 'defenceActionThrow',
  shield: 'defenceActionShield',
  heal: 'defenceActionHeal',
  slow: 'defenceActionSlow',
  dash: 'defenceActionDash',
};
export const REWARD_KEY: Record<Reward, TranslationKey> = {
  repair: 'defenceRewardRepair',
  damage: 'defenceRewardDamage',
  armor: 'defenceRewardArmor',
  health: 'defenceRewardHealth',
  quicker: 'defenceRewardQuicker',
  reach: 'defenceRewardReach',
  speed: 'defenceRewardSpeed',
  mending: 'defenceRewardMending',
  insight: 'defenceRewardInsight',
  landPick: 'defenceRewardLandPick',
  workArmor: 'defenceRewardWorkArmor',
  workShield: 'defenceRewardWorkShield',
};
export const REWARD_TEXT_KEY: Record<Reward, TranslationKey> = {
  repair: 'defenceRewardRepairText',
  damage: 'defenceRewardDamageText',
  armor: 'defenceRewardArmorText',
  health: 'defenceRewardHealthText',
  quicker: 'defenceRewardQuickerText',
  reach: 'defenceRewardReachText',
  speed: 'defenceRewardSpeedText',
  mending: 'defenceRewardMendingText',
  insight: 'defenceRewardInsightText',
  landPick: 'defenceRewardLandPickText',
  workArmor: 'defenceRewardWorkArmorText',
  workShield: 'defenceRewardWorkShieldText',
};
// Контуры значков наград, 24×24, линия 1.6.
export const REWARD_ICON: Record<Reward, string> = {
  repair: 'M14.7 6.3a4 4 0 0 0-5.4 5.2L3 17.8V21h3.2l6.3-6.3a4 4 0 0 0 5.2-5.4l-2.6 2.6-2.4-.6-.6-2.4z',
  damage: 'M14.5 17.5 3 6V3h3l11.5 11.5M13 19l6-6M16 16l4 4M19 21l2-2',
  armor: 'M12 3 4 6v6c0 4.5 3.2 7.5 8 9 4.8-1.5 8-4.5 8-9V6z',
  health: 'M12 20s-7-4.4-7-10a4 4 0 0 1 7-2.6A4 4 0 0 1 19 10c0 5.6-7 10-7 10z',
  quicker: 'M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 7v5l3 2',
  reach: 'M12 3a9 9 0 1 0 9 9M12 7a5 5 0 1 0 5 5M12 12l8-8M16 4h4v4',
  speed: 'M13 3 5 13h6l-1 8 8-10h-6z',
  mending: 'M12 5v14M5 12h14M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18z',
  insight: 'M12 3l2.5 6 6.5.5-5 4.3 1.6 6.3L12 16.5 6.4 20l1.6-6.3-5-4.3 6.5-.5z',
  landPick: 'M3 12 12 4l9 8M6 10v10h12V10',
  workArmor: 'M5 4h14v8c0 4-3 7-7 8-4-1-7-4-7-8zM9 10h6',
  workShield: 'M12 3 4 6v6c0 4.5 3.2 7.5 8 9 4.8-1.5 8-4.5 8-9V6zM12 8v8',
};
export const LAND_KEY: Record<LandKind, TranslationKey> = {
  tape: 'defenceLandTape',
  lamp: 'defenceLandLamp',
  salt: 'defenceLandSalt',
  screen: 'defenceLandScreen',
  mousetrap: 'defenceLandMousetrap',
  rug: 'defenceLandRug',
};
export const LAND_TEXT_KEY: Record<LandKind, TranslationKey> = {
  tape: 'defenceLandTapeText',
  lamp: 'defenceLandLampText',
  salt: 'defenceLandSaltText',
  screen: 'defenceLandScreenText',
  mousetrap: 'defenceLandMousetrapText',
  rug: 'defenceLandRugText',
};
export const LANDS: LandKind[] = ['tape', 'lamp', 'salt', 'screen', 'mousetrap', 'rug'];
export const LOCKED_LANDS: LandKind[] = ['mousetrap', 'rug'];

/** Ключи предметов: `defenceItem<Имя>` и `defenceItem<Имя>Text`. */
export const itemKey = (i: Item) => `defenceItem${i[0].toUpperCase()}${i.slice(1)}` as TranslationKey;
export const itemTextKey = (i: Item) => `${itemKey(i)}Text` as TranslationKey;
export const weaponKey = (w: WeaponKind) => `defenceWeapon${w[0].toUpperCase()}${w.slice(1)}` as TranslationKey;
export const TIER_KEY = ['defenceTierCommon', 'defenceTierRare', 'defenceTierStrong'] as const satisfies readonly TranslationKey[];
export const weaponTextKey = (w: WeaponKind) => `${weaponKey(w)}Text` as TranslationKey;

/** Цвет заполнения здоровья: от зелёного к красному. */
export function hpColor(hp: number, maxHp: number) {
  const share = Math.max(0, Math.min(1, hp / maxHp));
  return `hsl(${Math.round(6 + 112 * share)} 62% ${share > 0.35 ? 42 : 46}%)`;
}

/** Вкладки экрана «Подготовка». */
export type PrepTab = 'shop' | 'arms' | 'upgrades' | 'lands' | 'services';

/** Название карты на языке `l`. В разметке: `cardTitle(c, $lang)`. */
export function cardTitle(c: BattleCard | undefined, l: Lang) {
  return c ? cardCopy(c, l).title : '';
}

/** «Мышь × 3 — сверху»: группа вредителей следующей волны. В разметке: `groupLine(g, $t)`. */
export function groupLine(g: Group, tt: (key: TranslationKey) => string) {
  return `${tt(PEST_KEY[g.kind])} × ${g.count} — ${tt(SIDE_KEY[g.side])}`;
}

/** Хард: у группы нет стороны выхода и времени — строка только про вид и число. */
export function kindLine(g: Group, tt: (key: TranslationKey) => string) {
  return `${tt(PEST_KEY[g.kind])} × ${g.count}`;
}

/** Хард: группы волны сведены по виду вредителя (сколько каждого выйдет за волну). */
export function byKind(groups: Group[]): Group[] {
  const total = new Map<Group['kind'], Group>();
  for (const g of groups) {
    const have = total.get(g.kind);
    if (have) have.count += g.count;
    else total.set(g.kind, { ...g, at: 0 });
  }
  return [...total.values()];
}

/** Бонусы за состав: название и условие словами. */
export const BONUS_KEY: Record<SquadBonus, TranslationKey> = {
  sameRace: 'defenceBonusSameRace',
  nearAndFar: 'defenceBonusNearAndFar',
  threeRaces: 'defenceBonusThreeRaces',
  shieldAndHeal: 'defenceBonusShieldAndHeal',
  twinHelpers: 'defenceBonusTwinHelpers',
};
export const BONUS_TEXT_KEY: Record<SquadBonus, TranslationKey> = {
  sameRace: 'defenceBonusSameRaceText',
  nearAndFar: 'defenceBonusNearAndFarText',
  threeRaces: 'defenceBonusThreeRacesText',
  shieldAndHeal: 'defenceBonusShieldAndHealText',
  twinHelpers: 'defenceBonusTwinHelpersText',
};

/** Опасные этой работе: у кого урон по её материалу выше обычного (`PestKind::against`). */
export const DANGER: Record<Material, TranslationKey[]> = {
  cloth: ['defenceDangerMothCloth', 'defenceDangerDampCloth', 'defenceDangerSunbeamCloth'],
  wood: ['defenceDangerMouseWood', 'defenceDangerDampWood'],
  ceramic: ['defenceDangerCatCeramic'],
  metal: ['defenceDangerDampMetal'],
  resin: ['defenceDangerSunbeamResin'],
};
