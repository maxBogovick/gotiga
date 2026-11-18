// Формы данных «Обороны работы». Состояние и события повторяют serde-форму
// крейта `src-tauri/defence-core` (camelCase): поменялась форма там — меняется
// и здесь. Ответы сервера повторяют `src-tauri/server/src/defence.rs`.

export type Material = 'ceramic' | 'cloth' | 'metal' | 'wood' | 'resin';
export type PestKind = 'mouse' | 'moth' | 'damp' | 'sunbeam' | 'cat' | 'sunBoss' | 'fireBeam' | 'thief' | 'alpha' | 'queen';
export type Side = 'top' | 'right' | 'bottom' | 'left';
/** Временное усиление: на выбор во время волны, до её конца. */
export type Boost = 'damage' | 'armor' | 'speed' | 'reach' | 'quicker' | 'greed' | 'mending' | 'charge';
/** Событие внутри волны: нашествие, сквозняк, последний натиск. */
export type WaveEventKind = 'swarm' | 'draft' | 'rush';
export type Action = 'shot' | 'area' | 'throw' | 'shield' | 'heal' | 'slow' | 'dash';
export type Phase = 'ready' | 'fighting' | 'won' | 'lost';
export type Reward =
  | 'repair' | 'damage' | 'armor' | 'health' | 'quicker' | 'reach' | 'speed'
  | 'mending' | 'insight' | 'landPick' | 'workArmor' | 'workShield';
/** Что показано на выбор: награда или предмет «Магазина». */
/** Улучшение версии 3 (`upgrades.rs`); ключи перевода — `defenceUp3<Имя>`. */
export type Up =
  | 'hit' | 'health' | 'armor' | 'reach' | 'speed' | 'stand'
  | 'shotPierce' | 'shotRange' | 'areaWide' | 'areaKnock' | 'dashLong' | 'dashTwice'
  | 'slowWide' | 'slowLong' | 'shieldStrong'
  | 'shotStrong' | 'shotQuick' | 'shotVolley' | 'areaStrong' | 'areaQuick' | 'areaPull'
  | 'dashStrong' | 'dashQuick' | 'dashWide' | 'slowQuick' | 'slowHit' | 'slowDeep'
  | 'shieldWide' | 'shieldLong' | 'shieldQuick' | 'shieldReflect'
  | 'throwWide' | 'throwStrong' | 'throwSlow' | 'throwFar' | 'throwQuick'
  | 'healStrong' | 'healWide' | 'healLow' | 'healWork' | 'healQuick'
  | 'stickyWave' | 'stickyTrail' | 'slowingShot'
  | 'dashShield' | 'shieldHeals' | 'areaFar' | 'dashSweep' | 'dashHeals' | 'shieldKnock';
/** Тема улучшения; ключи перевода — `defenceTheme<Имя>`. */
export type Theme = 'slow' | 'area' | 'guard' | 'move' | 'range' | 'heal';
export interface UpgradeInfo {
  id: Up;
  themes: Theme[];
  /** У сочетания — две темы, которые должны быть развиты. */
  combo: [Theme, Theme] | null;
  maxRank: number;
  unlock: number;
  /** Что нужно взять раньше (пусто, когда порядок выключен в балансе). */
  requires: Up | null;
  /** Способность, к которой относится улучшение. */
  ability: Action | null;
  /** Что даёт один ранг: число и единица. */
  step: number;
  unit: 'count' | 'percent' | 'cells' | 'seconds' | 'speed';
}

/** Условие партии (`condition.rs`); ключи перевода — `defenceCond<Имя>`. */
export type Condition = 'moreMice' | 'fastBeams' | 'noLands' | 'swarm' | 'frail';
export const CONDITIONS: Condition[] = ['moreMice', 'fastBeams', 'noLands', 'swarm', 'frail'];

export type OfferKind = 'rewards' | 'shop';
export type LandKind = 'tape' | 'lamp' | 'salt' | 'screen' | 'mousetrap' | 'rug';
export type Item =
  | 'armorAll'
  | 'healthAll'
  | 'damageAll'
  | 'helperReach'
  | 'helperArmor'
  | 'heroSpeed'
  | 'heroHealth'
  | 'workShield'
  | 'workArmor'
  | 'stillGuard'
  | 'shieldLonger'
  | 'healMore'
  | 'areaWider'
  | 'slowLonger'
  | 'quicker'
  | 'extraLand'
  | 'mothNet'
  | 'mouseBane'
  | 'sponge'
  | 'curtain'
  | 'catBell'
  | 'thorns'
  | 'dustMagnet'
  | 'pierce';

export interface CardStats {
  power: number;
  health: number;
  armor: number;
  ward: number;
  reach: number;
  step: number;
  verbs: string[];
}

export interface Member extends CardStats {
  level: number;
  /** Слотов оружия у карты; нет — общее число `weapons.slots`. */
  weaponSlots?: number;
}

export interface Fighter {
  slot: number;
  x: number;
  y: number;
  hp: number;
  maxHp: number;
  hit: number;
  radius: number;
  speed: number;
  armor: number;
  actions: [Action, Action, Action];
  ready: [number, number, number];
  still: number;
  shield: number;
  fallen: boolean;
  card: Member;
  points: number;
  cut: [number, number, number];
  power: [number, number, number];
  /** Очко в этой паузе уже возвращали. */
  retaken?: boolean;
  /** Улучшения по порядку взятия; ранг — сколько раз встречается. */
  ups?: Up[];
  /** Улучшения на выбор сейчас. */
  menu?: Up[];
  /** Убраны из предложений до конца партии. */
  banned?: Up[];
  /** Оружие в слотах; нет, пока слоты пусты. */
  weapons?: HeldWeapon[];
}

export type Target = { kind: 'work' } | { kind: 'fighter'; id: number } | { kind: 'land'; id: number } | { kind: 'dust'; id: number } | { kind: 'weapon'; id: number };

export interface Pest {
  id: number;
  kind: PestKind;
  x: number;
  y: number;
  hp: number;
  maxHp: number;
  target: Target;
  slowLeft: number;
  /** У луча солнца — окно, из которого он светит. */
  wx: number;
  wy: number;
  blocked: number;
  life: number;
  /** Шагов до удара, пока вредитель замахивается; нет или 0 — не замахивается. */
  windup?: number;
  /** Сколько пыли унёс вор. */
  loot?: number;
  /** Разновидность мыши или моли: 1 шустрая (мельче), 2 крупная; нет или 0 — обычная. */
  variant?: number;
}

/** Пыль на полу: её подбирает карта, подойдя; через `left` шагов она пропадает. */
/** Оружие (`weapons.rs`): арбалет, дробовик. */
export type WeaponKind =
  | 'crossbow' | 'shotgun' | 'boomerang' | 'iceStaff' | 'chainLightning' | 'firePots'
  | 'laser' | 'mines' | 'flamethrower' | 'ram' | 'magnet';
/** Итог оружия одного вида за все партии читателя (профиль). */
export interface WeaponStat { kind: WeaponKind; damage: number; kills: number; fired: number; taken: number; games: number; bestDamage: number; bestKills: number }
/** Итог оружия одного вида за партию. */
export interface WeaponTally { kind: WeaponKind; damage: number; kills: number; fired: number; taken: number }
/** Горящая лужа от огненных горшков. */
export interface WeaponFire { id: number; x: number; y: number; r: number; left: number; every: number; damage: number; slot: number }
/** Мина на полу. */
export interface WeaponMine { id: number; x: number; y: number; left: number; damage: number; area: number; slot: number }
/** Оружие в слоте карты. */
export interface HeldWeapon {
  kind: WeaponKind;
  level: number;
  charges: number;
  /** Сколько зарядов у нового такого оружия. */
  full?: number;
  /** Куплено в «Магазине»: заряды не тратятся. */
  bought?: boolean;
  wait?: number;
  /** Сколько пыли заплачено за купленное. */
  paid?: number;
  /** Уровни на эту волну от такого же оружия с пола. */
  lent?: number;
}
/** Числа оружия для одной карты (`weapons::numbers`): урон идёт от удара карты. */
export interface WeaponNumbers {
  kind: WeaponKind;
  /** Урон одного удара по одной цели; 0 — урона нет (магнит). */
  hit: number;
  /** Ударов за выстрел. */
  count: number;
  /** Шагов между выстрелами. */
  period: number;
  /** Урон в секунду по одной цели, без пробивания, прыжков, лужи и нагрева. */
  perSecond: number;
}
export interface CardWeaponNumbers { offers: WeaponNumbers[]; held: WeaponNumbers[] }
/** Оружие на полу. */
export interface WeaponDrop {
  id: number;
  x: number;
  y: number;
  kind: WeaponKind;
  level: number;
  charges: number;
  left: number;
  /** Шагов, пока подобрать нельзя. */
  hold?: number;
}

export interface DustPile {
  id: number;
  x: number;
  y: number;
  amount: number;
  left: number;
}

export interface Shot {
  id: number;
  /** Чья способность: место карты в отряде. */
  slot: number;
  x: number;
  y: number;
  vx: number;
  vy: number;
  area: number;
  /** Код оружия и уровня; нет — выстрел не из оружия (`weaponfx.decodeWeapon`). */
  weapon?: number;
}

/** Вид снаряда в полёте, вспышки и попадания: только картинка и звук страницы (§ 32). */
export type FxProjectileKind = 'orb' | 'bolt' | 'lightning' | 'blade' | 'fire' | 'ice' | 'shadow' | 'sparks' | 'shell' | 'bullet' | 'beam' | 'rocket' | 'pellet';
export type FxMuzzleKind = 'flash' | 'burst' | 'ring' | 'none';
export type FxImpactKind = 'burst' | 'ring' | 'splash' | 'cross' | 'none';

export interface FxPreset {
  id: string;
  name: string;
  projectile: { kind: FxProjectileKind; color: string; color2: string; size: number; glow: number; trail: number; spin: number };
  muzzle: { kind: FxMuzzleKind; color: string; size: number; particles: number };
  impact: { kind: FxImpactKind; color: string; size: number; particles: number; shake: number; freeze: number };
  /** Готовый звук, путь к своему файлу или пусто; громкость 0–100. */
  sound: { shot: string; hit: string; volume: number };
  /** Бросок (вид снаряда), удар по площади и особая (вид попадания): пусто и 0 — как у пресета. */
  throw: FxAbility;
  area: FxAbility;
  special: FxAbility;
  /** Сохранён автором в «Мои виды»; остальные живут, пока их кто-то берёт. */
  mine: boolean;
}

export interface FxAbility {
  kind: string;
  color: string;
  size: number;
}

export interface Land {
  id: number;
  kind: LandKind;
  cx: number;
  cy: number;
  hp: number;
  uses: number;
}

export interface Puddle {
  x: number;
  y: number;
  left: number;
}

export interface Group {
  at: number;
  kind: PestKind;
  count: number;
  side: Side;
  /** Скорость вредителей группы, проценты от обычной. */
  speed: number;
}

/** Бонус за состав (`team.rs`) и места карт, которым он достался. */
export type SquadBonus = 'sameRace' | 'nearAndFar' | 'threeRaces' | 'shieldAndHeal' | 'twinHelpers';
export interface ActiveBonus {
  kind: SquadBonus;
  slots: number[];
}

/** Итог партии (`stats.rs`): по местам отряда и общий. Порядок способностей в `used` — shot, area, throw, shield, heal, slow, dash. */
export interface Tally {
  blows: number[];
  abilities: number[];
  kills: number[];
  taken: number[];
  used: number[][];
  land: number;
  killed: [PestKind, number][];
  healed: number;
  workLost: number;
  reflections: number;
}

export interface DefenceState {
  /** Совместная партия: экономика каждого места (`Econ` движка); у одиночной нет. */
  players?: { dust: number; offer: string[]; [k: string]: unknown }[];
  /** Числа баланса партии: у одиночной в состоянии, у совместной приходят отдельным сообщением. */
  balance?: unknown;
  /** Протокол боя включён у этой партии: страница шлёт кадры и отпечатки состояния. */
  trace?: boolean;
  /** Итог партии; в старых партиях поля нет. */
  stats?: Tally;
  /** Свободные очки отряда на любое открытое улучшение (версия 3). */
  freePoints?: number;
  /** Бесконечные волны и условие партии; в старых партиях полей нет. */
  endless?: boolean;
  condition?: Condition | null;
  /** Действующие бонусы за состав; пусто — бонусов нет. */
  bonuses?: ActiveBonus[];
  tick: number;
  wave: number;
  /** Сколько раз возвращали очко дерева: каждый следующий дороже. */
  retakes?: number;
  /** Сколько раз в этой паузе нажимали «Другие варианты». */
  moreUsed?: number;
  /** Убранные за партию варианты. */
  bannedRewards?: Reward[];
  bannedItems?: Item[];
  waves: number;
  phase: Phase;
  /** Размер комнаты в клетках; нет — обычная 16 × 10. */
  room?: { cols: number; rows: number; low?: boolean };
  /** Хард: на каком шаге кончается идущая волна (в спокойном нет). */
  waveEnd?: number;
  /** Хард: за сколько шагов до выхода группы показано место, и какая по счёту волна с боссом. */
  spawnWarn?: number;
  bossEvery?: number;
  /** Хард: на каком шаге волны выходит босс. */
  bossAt?: number;
  work: {
    hp: number;
    maxHp: number;
    armor: number;
    material: Material;
    marks: number;
    /** Огонь от лучей босса, 0–3; гасит управляемая карта у работы с мышью на ней. */
    fire: number;
    /** Шагов тушения до следующей ступени (из `QUENCH_STEPS`). */
    quench: number;
  };
  squad: Fighter[];
  control: number;
  pests: Pest[];
  /** Нет, пока на полу нет пыли. */
  drops?: DustPile[];
  /** Оружие на полу; нет, пока на полу его нет. */
  weaponDrops?: WeaponDrop[];
  /** Что сделало оружие каждого вида за партию (для итога); нет, пока оружия не было. */
  weaponTally?: WeaponTally[];
  /** Горящие лужи и мины на полу. */
  fires?: WeaponFire[];
  mines?: WeaponMine[];
  /** Заряд особой способности 0..100; нет, пока он нулевой. */
  charge?: number;
  /** Опыт волны и сколько его нужно до следующего выбора усиления. */
  xp?: number;
  xpNeed?: number;
  /** Усиления на выбор: пока есть, игра ждёт выбора. */
  boostOffer?: Boost[];
  /** Предложения, которые ждут своей очереди после открытого. */
  boostQueued?: number;
  /** Взятые в этой волне. */
  boosts?: Boost[];
  /** Звёзды за каждую пройденную волну партии (0–3). */
  ratings?: number[];
  /** Событие этой волны: `stage` 0 ждёт, 1 предупреждено, 2 прошло. */
  waveEvent?: { kind: WaveEventKind; at: number; side: Side; stage: number };
  shots: Shot[];
  /** `x`, `y` — место выхода (хард), `warn` — первый в группе: перед ним место подсвечивается. */
  spawns: { at: number; kind: PestKind; side: Side; x?: number; y?: number; warn?: boolean }[];
  /** Награды на выбор после волны; пока не пусто, волна не начинается. */
  offer: Reward[];
  quick: number;
  /** Взятые награды по порядку. */
  rewards: Reward[];
  hard: boolean;
  dust: number;
  dustEarned: number;
  bought: Item[];
  /** Предметы «Магазина» на выбор после волны. */
  shop: Item[];
  repairs: number;
  lands: Land[];
  landPicks: number;
  puddles: Puddle[];
  workShield: number;
  unlockedItems: Item[];
  unlockedLands: LandKind[];
  unlockedWeapons?: WeaponKind[];
  /** Босс идущей волны, пока он жив. */
  boss: Boss | null;
  /** Босс этой волны уже вышел. */
  bossCalled: boolean;
  /** Какой босс в конце идущей или следующей волны. */
  bossNext: PestKind | null;
}

export interface Boss {
  id: number;
  kind: PestKind;
  /** 0 — больше двух третей здоровья, 1 — больше трети, 2 — меньше. */
  phase: number;
  /** Шагов до ближайшего луча. */
  nextBeam: number;
  nextSummon: number;
  /** Сколько тысячных босс прошёл по периметру. */
  walk: number;
}

export type Who =
  | { kind: 'work' }
  | { kind: 'fighter'; id: number }
  | { kind: 'pest'; id: number }
  | { kind: 'land'; id: number }
  | { kind: 'puddle' };

export type DefenceEvent =
  | { type: 'weaponFired'; slot: number; kind: WeaponKind; level: number; x: number; y: number; tx: number; ty: number }
  | { type: 'weaponDropped'; id: number; kind: WeaponKind; level: number; x: number; y: number }
  | { type: 'weaponTaken'; slot: number; kind: WeaponKind; level: number; id: number }
  | { type: 'weaponLost'; id: number }
  | { type: 'weaponStolen'; id: number; kind: WeaponKind; x: number; y: number }
  | { type: 'weaponSpent'; slot: number; kind: WeaponKind }
  /** Разбор расчёта для протокола боя: приходит, только когда у партии включён протокол; страница его не читает. */
  | { type: 'calc' }
  | { type: 'waveBegun'; wave: number }
  | { type: 'spawned'; id: number; pest: PestKind; side: Side }
  /** Хард: через `steps` шагов в этом месте выйдет группа. Страница рисует место из `spawns` состояния, событие не читает. */
  | { type: 'spawnWarned'; kind: PestKind; x: number; y: number; steps: number }
  | { type: 'windup'; id: number; x: number; y: number }
  | { type: 'stolen'; id: number; amount: number; x: number; y: number }
  | { type: 'streak'; n: number }
  | { type: 'waveRated'; wave: number; stars: number; flags: [boolean, boolean, boolean] }
  | { type: 'waveEventWarned'; kind: WaveEventKind; side: Side; steps: number }
  | { type: 'waveEventBegun'; kind: WaveEventKind; side: Side }
  | { type: 'boostOffered'; options: Boost[] }
  | { type: 'boostLapsed'; count: number; dust: number }
  | { type: 'boostTaken'; boost: Boost }
  | { type: 'special'; slot: number; x: number; y: number; radius: number }
  | { type: 'dropped'; id: number; x: number; y: number; amount: number }
  | { type: 'collected'; slot: number; amount: number; x: number; y: number }
  | { type: 'hit'; by: Who; to: Who; amount: number; x: number; y: number; ability: boolean }
  | { type: 'shotFx'; kind: 'chain' | 'ricochet' | 'split' | 'blast' | 'return'; x: number; y: number; x2: number; y2: number }
  | { type: 'healed'; slot: number; amount: number }
  | { type: 'pestDown'; id: number; pest: PestKind; x: number; y: number; dust: number }
  | { type: 'fell'; slot: number }
  | { type: 'switched'; slot: number }
  | { type: 'acted'; slot: number; action: Action; x: number; y: number }
  | { type: 'workMarked'; marks: number }
  | { type: 'waveCleared'; wave: number; dust: number }
  | { type: 'rewardTaken'; reward: Reward }
  | { type: 'bought'; item: Item; price: number }
  | { type: 'retaken'; slot: number; price: number }
  | { type: 'picked'; slot: number; up: Up; rank: number }
  | { type: 'moreOptions'; of: OfferKind; price: number }
  | { type: 'removed'; of: OfferKind; index: number }
  | { type: 'removedUpgrade'; slot: number; up: Up }
  | { type: 'sold'; item: Item; refund: number }
  | { type: 'placed'; land: LandKind; cx: number; cy: number }
  | { type: 'repaired'; amount: number; price: number }
  | { type: 'squadHealed'; price: number }
  | { type: 'replaced'; slot: number; price: number }
  | { type: 'puddleMade'; x: number; y: number }
  | { type: 'lampBroken'; id: number }
  | { type: 'trapped'; id: number }
  | { type: 'bossAppears'; id: number; x: number; y: number }
  | { type: 'bossBeam'; id: number; side: Side; x: number; y: number }
  | { type: 'reflected'; slot: number; x: number; y: number; bx: number; by: number }
  | { type: 'bossPhase'; phase: number }
  | { type: 'workBurning' }
  | { type: 'workExtinguished' }
  | { type: 'fireLevel'; level: number }
  | { type: 'won' }
  | { type: 'lost' };

export type DefenceCommand =
  | { type: 'reward'; index: number }
  | { type: 'buy'; index: number }
  | { type: 'heal' }
  | { type: 'repair' }
  | { type: 'retake'; slot: number }
  | { type: 'pick'; slot: number; index: number }
  | { type: 'free'; slot: number; up: Up }
  | { type: 'take'; slot: number; up: Up }
  | { type: 'moreUpgrades'; slot: number }
  | { type: 'removeUpgrade'; slot: number; index: number }
  | { type: 'moreOptions'; of: OfferKind }
  | { type: 'remove'; of: OfferKind; index: number }
  | { type: 'sell'; index: number }
  | { type: 'buyWeapon'; kind: WeaponKind; slot: number; replace?: number }
  | { type: 'sellWeapon'; slot: number; index: number }
  | { type: 'discardWeapon'; slot: number; index: number }
  | { type: 'place'; land: LandKind; cx: number; cy: number }
  /** Совместная партия: передать пыль другому месту (только между волнами). */
  | { type: 'gift'; to: number; amount: number };

/** Оружие в «Магазине»: цена, закрыто ли печатью, с какой волны (с нуля) в продаже. */
export interface WeaponOffer { kind: WeaponKind; price: number; sealed: boolean; /** 0 обычное, 1 редкое, 2 сильное. */ tier: number; from: number }

/** Цены и пороги из движка (`shop::catalog`). */
export interface Catalog {
  weapons: WeaponOffer[];
  weaponsOn: boolean;
  weaponSlots: number;
  items: Record<Item, number>;
  heal: number;
  repair: number;
  repairStep: number;
  repairAmount: number;
  replace: number;
  /** Цена «Вернуть очко» и на сколько растёт. */
  retake?: number;
  retakeStep?: number;
  /** «Другие варианты»: первая цена и рост за нажатие; сколько вариантов можно убрать; доля цены при продаже. */
  more?: number;
  moreStep?: number;
  removeMax?: number;
  sellPercent?: number;
  /** Улучшения: темы, сочетания, наибольший ранг, уровень открытия. */
  upgrades?: UpgradeInfo[];
  /** Очко карты тратится на любое открытое улучшение, а не на одно из трёх. */
  pickAny?: boolean;
}

export interface DefenceWaveLog {
  changes: { at: number; held: number; pressed: number; aimX: number; aimY: number; auto: boolean; drop?: number }[];
  steps: number;
}

// ── Ответы сервера ──────────────────────────────────────────────────────

export type Unlock = { kind: 'land'; key: LandKind } | { kind: 'item'; key: Item } | { kind: 'weapon'; key: WeaponKind };

export interface DefenceRun {
  id: string;
  figurineId: string;
  hard: boolean;
  guest: boolean;
  status: 'active' | 'won' | 'lost';
  state: DefenceState;
  /** Номера карт по местам; null — карта выдана. */
  squad: (string | null)[];
  squadSlugs: string[];
  paidDust: number | null;
  unlocked: Unlock | null;
  /** [место, новый уровень] */
  levelUps: [number, number][];
  mismatch: boolean;
}

export interface DefenceWork {
  figurineId: string;
  health: number;
  armor: number;
  material: Material;
  won: boolean;
  wonHard: boolean;
  /** Лучший результат в бесконечных волнах: сколько волн пройдено. */
  bestEndless?: number | null;
  /** Лучшее число звёзд за одну партию на обычных волнах. */
  bestStars?: number | null;
  /** Хард: лучшее число звёзд за партию и сколько волн пройдено дальше всего. */
  bestHardStars?: number | null;
  bestHardWaves?: number | null;
}

export interface DefenceCardLevel {
  cardId: string;
  xp: number;
  level: number;
  nextXp: number | null;
}

export interface DefenceHome {
  enabled: boolean;
  works: DefenceWork[];
  guest: boolean;
  guestWaves: number;
  /** Хард открыт на любой работе (настройка в админке). */
  hardOpen?: boolean;
  /** «Вместе» включено: в мастере есть вход в совместную партию. */
  coopOpen?: boolean;
  /** Масштаб комнаты в процентах (100 — во всю сцену). */
  cameraZoom?: number;
  /** Сила тряски поля в процентах (0 — нет, 100 — полная). */
  shakePercent?: number;
  guestCards: string[];
  ownCards: string[];
  levels: DefenceCardLevel[];
  unlocked: Unlock[];
  current: DefenceRun | null;
  images: Partial<Record<string, string>>;
  fxPresets?: FxPreset[];
  cardFx?: Record<string, string>;
  raceFx?: Record<string, string>;
  /** Сборки выстрела, назначенные картам, и кому какая (слаг → id). */
  shotBuilds?: ShotBuildDef[];
  cardShot?: Record<string, string>;
  dailyDustCap: number;
  dustRoom: number;
  /** Побитые вредители человека: вид и число. У гостя пусто. */
  bestiary?: [string, number][];
  /** Оружие читателя для профиля: любимое первым; у гостя пусто. */
  weaponStats?: WeaponStat[];
  /** Прошлый выбор в мастере начала партии (вошедший игрок). */
  lastChoice?: DefenceLastChoice | null;
}

/** Что игрок выбрал в мастере в прошлый раз. */
export interface DefenceLastChoice {
  figurineId: string | null;
  hard: boolean;
  endless: boolean;
  condition: string | null;
  squadSize: number;
  cardIds: string[];
}

export interface DefenceSettings {
  enabled: boolean;
  dailyDustCap: number;
  guestWaves: number;
  cameraZoom: number;
  shakePercent?: number;
  guestCards: string[];
  waves: Group[][];
  images: Record<string, string>;
  fxPresets: FxPreset[];
  cardFx: Record<string, string>;
  raceFx: Record<string, string>;
  shotBuilds: ShotBuildDef[];
  cardShot: Record<string, string>;
  /** Слотов оружия по слагу карты (1–4); нет — общее число. */
  cardWeaponSlots?: Record<string, number>;
  /** Протокол боя: партии, начатые при включённой настройке, пишут расчёты в базу. */
  protocol: boolean;
  /** Хард открыт сразу, без победы на спокойном. */
  hardOpen?: boolean;
  /** Рубильник «Вместе»: совместные партии. */
  coopEnabled?: boolean;
}

/** Сборка выстрела: числа выстрела (правила боя), вид снаряда и динамика (картинка). */
export interface ShotBuildDef {
  id: string;
  name: string;
  numbers: Record<string, number>;
  kind: string;
  color: string;
  color2: string;
  dynamics: Record<string, number>;
}

export interface AdminDefenceWork {
  figurineId: string;
  name: string;
  slug: string | null;
  materialText: string | null;
  dimensions: string | null;
  saved: boolean;
  enabled: boolean;
  health: number;
  armor: number;
  material: Material;
}

/** Запись журнала правок: что было и что стало в одном разделе. */
export interface DefenceChange {
  id: number;
  /** `tree` — только у прежних записей: дерево улучшений версий 1 и 2 убрано. */
  section: 'settings' | 'waves' | 'pictures' | 'work' | 'tree' | 'effects' | 'shots' | 'weapons';
  /** Работа или карта; у общих разделов пусто. */
  subject: string;
  author: string;
  createdAt: string;
  before: unknown;
  after: unknown;
}

export interface DefenceProbe {
  squad: string[];
  won: number;
  reached: number[];
  runs: {
    seed: number;
    won: boolean;
    cleared: number;
    waves: {
      wave: number;
      seconds: number;
      workHp: number;
      lost: boolean;
      /** Секунд боя с боссом (0 — босса не было), отражений луча, высший уровень огня. */
      bossSeconds?: number;
      reflections?: number;
      firePeak?: number;
    }[];
    harm: [string, number][];
  }[];
}

// ── Баланс: числа режима, история, наборы (раздел «Баланс» в админке) ──────

export type BalanceUnit = 'steps' | 'milli' | 'percent' | 'count' | 'health' | 'dust' | 'level';

/** Описание одного числа: путь `boss.beamLife`, значение по умолчанию, единица и диапазоны. */
export interface BalanceField {
  path: string;
  default: number;
  unit: BalanceUnit;
  /** Разумный диапазон: за ним форма предупреждает, но сохраняет. */
  soft: [number, number];
  /** Жёсткий предел: за ним число не сохраняется. */
  hard: [number, number];
  note: string;
}

/** Числа по группам, как их хранит сервер: `{ boss: { beamLife: 300 } }`. */
export type BalanceNumbers = Record<string, Record<string, number>>;

export interface BalanceHistoryRow {
  id: number;
  note: string;
  author: string;
  changed: number;
  createdAt: string;
}

export interface BalancePreset {
  /** Встроенные: `light`, `normal`, `strict`; свои — номер. */
  id: string;
  name: string;
  builtin: boolean;
  balance: BalanceNumbers;
}

export interface BalanceView {
  balance: BalanceNumbers;
  fields: BalanceField[];
  currentId: number | null;
  history: BalanceHistoryRow[];
  presets: BalancePreset[];
}

export interface BalanceSaveResult {
  saved: BalanceNumbers;
  id: number;
  unknown: string[];
  clamped: { path: string; from: number; to: number }[];
  warnings: { path: string; value: number; soft: [number, number] }[];
}

// ── Протокол боя (`defence_core::protocol`, `defence_core::audit`) ──────────

/** Что страница присылает вместе с записью нажатий, когда у партии включён протокол. */
export interface PageStats {
  frames: number;
  avgMs: number;
  p95Ms: number;
  slowFrames: number;
  wasm: string;
  /** Отпечаток состояния раз в секунду волны (десятичные строки). */
  hashes: string[];
}

export interface ProtocolRun {
  runId: string;
  status: string;
  hard: boolean;
  guest: boolean;
  waveNo: number;
  startedAt: string;
  records: number;
  errors: number | null;
  warns: number | null;
}

export interface ProtocolFinding {
  code: string;
  sev: 'warn' | 'error';
  wave: number;
  tick: number;
  msg: string;
}

export interface ProtocolAudit {
  findings: ProtocolFinding[];
  totals: [string, number][];
  checked: [string, number][];
  /** Всего ошибок и замечаний; `findings` хранит только первые из каждого кода. */
  errorCount: number;
  warnCount: number;
}

export interface AnalysisVerdict {
  level: 'ok' | 'warn' | 'bad';
  errors: number;
  warns: number;
  records: number;
  outcome: 'won' | 'lost' | 'unfinished';
  wavesPlayed: number;
  checks: number;
}
export interface AnalysisInsight {
  code: string;
  tone: 'bad' | 'warn' | 'info';
  wave: number | null;
  slot: number | null;
  kind: string | null;
  n: number;
  m: number;
}
export interface AnalysisWave {
  wave: number;
  seconds: number;
  workStart: number;
  workEnd: number;
  workMax: number;
  workDamage: number;
  workDamageBy: { kind: string; amount: number }[];
  spawned: number;
  killed: number;
  killedBy: { kind: string; count: number }[];
  dust: number;
  falls: number;
  stars: number | null;
  result: string;
  boss: boolean;
  firePeak: number;
  reflections: number;
  event: string | null;
  boosts: string[];
  boostsLapsed: number;
}
export interface AnalysisCard {
  slot: number;
  level: number;
  damageBlows: number;
  damageAbilities: number;
  damageShots: number;
  damageSpecial: number;
  damageOther: number;
  damageTaken: number;
  healed: number;
  falls: number;
  share: number;
}
export interface AnalysisPest {
  kind: string;
  spawned: number;
  killed: number;
  workDamage: number;
}
export interface AnalysisPoint {
  wave: number;
  tick: number;
  work: number;
  workMax: number;
  dust: number;
  pests: number;
  squad: number[];
  fire: number;
}
export interface AnalysisStep {
  wave: number;
  kind: string;
  name: string;
  slot: number | null;
  rank: number | null;
  price: number | null;
}
export interface AnalysisExplained {
  code: string;
  sev: 'error' | 'warn';
  count: number;
  titleRu: string;
  titleEn: string;
  meaningRu: string;
  meaningEn: string;
  wave: number;
  tick: number;
  message: string;
}
/** Разбор партии для человека (`defence-core/src/analysis.rs`). */
export interface RunAnalysis {
  verdict: AnalysisVerdict;
  insights: AnalysisInsight[];
  waves: AnalysisWave[];
  cards: AnalysisCard[];
  pests: AnalysisPest[];
  timeline: AnalysisPoint[];
  steps: AnalysisStep[];
  explained: AnalysisExplained[];
  page: { frames: number; avgMs: number; p95Ms: number; slowFrames: number; mismatch: boolean } | null;
}

export interface ProtocolReport {
  runId: string;
  records: number;
  unreadable: number;
  report: ProtocolAudit;
  analysis: RunAnalysis;
}

/** Запись протокола как её отдаёт сервер: `kind` и `data` по виду, `id` для постраничного чтения. */
export interface ProtocolRecord {
  id: number;
  wave: number;
  tick: number;
  kind: string;
  data?: Record<string, unknown>;
}

export interface ProtocolRecords {
  items: ProtocolRecord[];
  next: number | null;
}

export interface ProtocolRecordsQuery {
  wave?: number;
  kind?: string;
  tickFrom?: number;
  tickTo?: number;
  after?: number;
  limit?: number;
}

export interface BatchResult {
  name: string;
  seed: number;
  profile: string;
  level: number;
  hard: boolean;
  won: boolean;
  waves: number;
  records: number;
  errors: number;
  warns: number;
  taken: string[];
}

export interface BatchSummary {
  games: number;
  wins: number;
  records: number;
  totals: [string, number][];
  checked: [string, number][];
  findings: [string, ProtocolFinding][];
  results: BatchResult[];
  upgrades: { up: string; games: number; wins: number }[];
  neverTaken: string[];
  neverBought: string[];
}

export interface OneByOneProbe {
  up: string;
  rank: number;
  ok: boolean;
  note: string;
}

export interface OneByOneCheck {
  name: string;
  ok: boolean;
  note: string;
}

export interface ProtocolOneByOne {
  upgrades: OneByOneProbe[];
  items: OneByOneCheck[];
  rewards: OneByOneCheck[];
  boosts: OneByOneCheck[];
  weapons: OneByOneCheck[];
  failed: number;
}

// ── «Вместе»: совместные партии (§ 32, `TASKS-DEFENCE-MULTIPLAYER.md`) ───────

/** Открытая партия в списке: ещё не начата, есть свободные места. */
export interface CoopRoomSummary {
  id: string;
  work: string;
  hard: boolean;
  taken: number;
  seats: number;
  locked: boolean;
  organizer: string;
}

export interface CoopSeat {
  seat: number;
  /** Непрозрачная метка человека в партии: по ней страница находит свои места, когда номера сдвигаются. */
  key: string;
  /** Место, которое держит это: у своего — оно же; у второго на экране — место хозяина экрана. */
  owner: number;
  name: string;
  card: string;
  ready: boolean;
  connected: boolean;
  local: boolean;
  guest: boolean;
}

/** Описание партии от сервера: места, организатор, фаза. */
export interface CoopLobby {
  id: string;
  code: string;
  phase: 'lobby' | 'playing' | 'won' | 'lost';
  hard: boolean;
  work: string;
  organizer: number;
  seats: CoopSeat[];
  paused: string | null;
  locked: boolean;
  /** Места этого соединения (только в первом сообщении) и метка человека (`youKey`). */
  you?: number[];
  youKey?: string;
}
