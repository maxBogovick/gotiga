// Формы данных «Обороны работы». Состояние и события повторяют serde-форму
// крейта `src-tauri/defence-core` (camelCase): поменялась форма там — меняется
// и здесь. Ответы сервера повторяют `src-tauri/server/src/defence.rs`.

export type Material = 'ceramic' | 'cloth' | 'metal' | 'wood' | 'resin';
export type PestKind = 'mouse' | 'moth' | 'damp' | 'sunbeam' | 'cat' | 'sunBoss' | 'fireBeam';
export type Side = 'top' | 'right' | 'bottom' | 'left';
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
  | 'slowWide' | 'slowLong' | 'shieldStrong' | 'stickyWave' | 'stickyTrail' | 'slowingShot';
/** Тема улучшения; ключи перевода — `defenceTheme<Имя>`. */
export type Theme = 'slow' | 'area' | 'guard' | 'move' | 'range';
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

/** Эффект способности (дерево версии 2); ключи перевода — `defenceFx<Имя>`. */
export type Fx =
  | 'shotPierce' | 'areaKnock' | 'throwSlow' | 'shieldReflect' | 'healLow' | 'slowBrittle' | 'dashTwice'
  | 'shotRicochet' | 'shotHeavy' | 'areaWide' | 'areaStun' | 'throwWide' | 'throwHeavy'
  | 'shieldLong' | 'shieldStrong' | 'healWork' | 'healWide' | 'slowWide' | 'slowLong' | 'dashLong' | 'dashQuick';

export type Upgrade =
  | { kind: 'hit' | 'health' | 'armor' | 'reach' | 'speed' | 'stillGuard' }
  | { kind: 'faster' | 'stronger'; slot: number }
  | { kind: 'fx'; slot: Fx }
  | { kind: 'vs' };
export type DefenceTree = [Upgrade[], Upgrade[], Upgrade[]];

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
  /** В состоянии всегда: своё дерево автора или черновик движка. */
  tree: DefenceTree;
  /** Два финала четвёртой ступени каждой ветки: есть — дерево версии 2. */
  finishes?: [Upgrade[], Upgrade[], Upgrade[]];
  /** Улучшения версии 3: пул вместо дерева. */
  pool?: boolean;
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
  taken: [number, number, number];
  points: number;
  /** Общие усиления за очки в этой партии; в старых партиях поля нет. */
  boosts?: number;
  cut: [number, number, number];
  power: [number, number, number];
  /** Какой финал взят в каждой ветке: 0 — никакой, 1 или 2 (дерево версии 2). */
  finish?: [number, number, number];
  /** Очко в этой паузе уже возвращали. */
  retaken?: boolean;
  /** Улучшения версии 3 по порядку взятия; ранг — сколько раз встречается. */
  ups?: Up[];
  /** Улучшения на выбор сейчас. */
  menu?: Up[];
}

export type Target = { kind: 'work' } | { kind: 'fighter'; id: number } | { kind: 'land'; id: number };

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
}

export interface Shot {
  id: number;
  x: number;
  y: number;
  area: number;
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
  shots: Shot[];
  spawns: { at: number; kind: PestKind; side: Side }[];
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
  /** Стороны ближайших лучей по порядку. */
  queue: Side[];
}

export type Who =
  | { kind: 'work' }
  | { kind: 'fighter'; id: number }
  | { kind: 'pest'; id: number }
  | { kind: 'land'; id: number }
  | { kind: 'puddle' };

export type DefenceEvent =
  | { type: 'waveBegun'; wave: number }
  | { type: 'spawned'; id: number; pest: PestKind; side: Side }
  | { type: 'hit'; by: Who; to: Who; amount: number; x: number; y: number; ability: boolean }
  | { type: 'healed'; slot: number; amount: number }
  | { type: 'pestDown'; id: number; pest: PestKind; x: number; y: number; dust: number }
  | { type: 'fell'; slot: number }
  | { type: 'switched'; slot: number }
  | { type: 'acted'; slot: number; action: Action; x: number; y: number }
  | { type: 'workMarked'; marks: number }
  | { type: 'waveCleared'; wave: number; dust: number }
  | { type: 'rewardTaken'; reward: Reward }
  | { type: 'bought'; item: Item; price: number }
  | { type: 'upgraded'; slot: number; branch: number; upgrade: Upgrade }
  | { type: 'finished'; slot: number; branch: number; upgrade: Upgrade }
  | { type: 'retaken'; slot: number; branch: number; price: number }
  | { type: 'picked'; slot: number; up: Up; rank: number }
  | { type: 'moreOptions'; of: OfferKind; price: number }
  | { type: 'removed'; of: OfferKind; index: number }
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
  | { type: 'upgrade'; slot: number; branch: number }
  | { type: 'boost'; slot: number }
  | { type: 'finish'; slot: number; branch: number; pick: number }
  | { type: 'retake'; slot: number; branch: number }
  | { type: 'pick'; slot: number; index: number }
  | { type: 'free'; slot: number; up: Up }
  | { type: 'take'; slot: number; up: Up }
  | { type: 'moreUpgrades'; slot: number }
  | { type: 'moreOptions'; of: OfferKind }
  | { type: 'remove'; of: OfferKind; index: number }
  | { type: 'sell'; index: number }
  | { type: 'place'; land: LandKind; cx: number; cy: number };

/** Цены и пороги из движка (`shop::catalog`). */
export interface Catalog {
  items: Record<Item, number>;
  heal: number;
  repair: number;
  repairStep: number;
  repairAmount: number;
  replace: number;
  /** С какого уровня обороны открыта ступень ветки. */
  stepLevel: number[];
  /** То же для дерева версии 2. */
  stepLevelV2?: number[];
  /** Цена «Вернуть очко» и на сколько растёт. */
  retake?: number;
  retakeStep?: number;
  /** «Другие варианты»: первая цена и рост за нажатие; сколько вариантов можно убрать; доля цены при продаже. */
  more?: number;
  moreStep?: number;
  removeMax?: number;
  sellPercent?: number;
  /** Улучшения версии 3: темы, сочетания, наибольший ранг, уровень открытия. */
  upgrades?: UpgradeInfo[];
  boostMax: number;
  boostPercent: number;
  /** Очко карты тратится на любое открытое улучшение, а не на одно из трёх. */
  pickAny?: boolean;
}

export interface DefenceWaveLog {
  changes: { at: number; held: number; pressed: number; aimX: number; aimY: number; auto: boolean }[];
  steps: number;
}

// ── Ответы сервера ──────────────────────────────────────────────────────

export type Unlock = { kind: 'land'; key: LandKind } | { kind: 'item'; key: Item };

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
  guestCards: string[];
  ownCards: string[];
  levels: DefenceCardLevel[];
  unlocked: Unlock[];
  current: DefenceRun | null;
  images: Partial<Record<string, string>>;
  dailyDustCap: number;
  dustRoom: number;
  /** Побитые вредители человека: вид и число. У гостя пусто. */
  bestiary?: [string, number][];
}

export interface DefenceSettings {
  enabled: boolean;
  dailyDustCap: number;
  guestWaves: number;
  guestCards: string[];
  waves: Group[][];
  images: Record<string, string>;
  /** Дерево версии 2 для карт без дерева, исправленного автором. */
  treeV2?: boolean;
  /** Улучшения версии 3 для тех же карт; важнее treeV2. */
  treeV3?: boolean;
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

export interface AdminDefenceTree {
  cardId: string;
  slug: string;
  titleRu: string;
  titleEn: string;
  saved: boolean;
  tree: DefenceTree;
  actions: [Action, Action, Action];
}

/** Запись журнала правок: что было и что стало в одном разделе. */
export interface DefenceChange {
  id: number;
  section: 'settings' | 'waves' | 'pictures' | 'work' | 'tree';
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
