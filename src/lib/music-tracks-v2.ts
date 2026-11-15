// Мелодии второго поколения: настоящие партии по инструментам (рифф, бас, соло,
// ударные), а не одна сетка из арпеджио. Все написаны для проекта: от жанров взяты
// только настроение, темп и устройство, нот чужих песен здесь нет.
// Запись партий и звуки: `music-notation.ts`, `music2.ts`.
//
// Слои: 0 — между волнами, 1 — идёт бой, 2 — босс или работа в беде; 3 — итог волны
// (награда), 4 — подготовка и выбор работы, 5 — победа, 6 — поражение (партии с `at`).
// Партия включается в слоях от `from` до `to` (по умолчанию 0–2). Партия из
// одного-четырёх тактов повторяется по кругу до восьми.

import type { Inst } from './music-notation';

export type TrackId2 = 'arcade' | 'symphonic' | 'hardrock' | 'ballad' | 'trance' | 'flamenco' | 'ska' | 'darktechno'  | 'eurodance' | 'synthpop' | 'cinematic' | 'adventure' | 'gothicorgan' | 'spyjazz' | 'punk' | 'bigbeat' | 'chiptune' | 'chipfight' | 'chipdark' | 'bigbeatfunk' | 'bigbeatheavy' | 'electrorock' | 'halftime' | 'industrial';

export interface Layer {
  inst: Inst;
  from?: number;
  to?: number;
  /** Партия экрана игры: 3 — итог волны, 4 — подготовка и выбор, 5 — победа, 6 — поражение. Играет только там. */
  at?: number[];
  /** Такты: по строке на такт (см. `music-notation.ts`). */
  bars: string[];
  gain?: number;
  pan?: number;
  /** Электрогитара: удвоение влево и вправо. */
  double?: boolean;
  /** Перегруз электрогитары и соло: от 3 (лёгкий) до 14 (тяжёлый). */
  drive?: number;
}

export interface TrackV2 {
  id: TrackId2;
  nameKey: string;
  bpm: number;
  /** Шагов в такте: 16 — 4/4, 14 — 7/8. */
  stepsPerBar?: number;
  /** Задержка слабых долей: 0 — ровно, 0,6 — «шаффл». */
  swing: number;
  vol: number;
  layers: Layer[];
}

// ───────────── Помощники записи ─────────────

const rep = (s: string, n: number) => Array.from({ length: n }, () => s);
const NAMES = ['C', 'C#', 'D', 'D#', 'E', 'F', 'F#', 'G', 'G#', 'A', 'A#', 'B'];
const SEMI: Record<string, number> = { C: 0, D: 2, E: 4, F: 5, G: 7, A: 9, B: 11 };

/** Сдвинуть все ноты строки на `d` полутонов (для второго голоса). */
function transpose(str: string, d: number): string {
  return str.replace(/([A-G])([#b]?)(-?\d)/g, (_m, n: string, a: string, o: string) => {
    const m = (Number(o) + 1) * 12 + SEMI[n] + (a === '#' ? 1 : a === 'b' ? -1 : 0) + d;
    return NAMES[((m % 12) + 12) % 12] + (Math.floor(m / 12) - 1);
  });
}

/** Заменить конец строки ударных «заполнением» в последней доле такта. */
const fills = (base: string, fill: string, n = 8) =>
  Array.from({ length: n }, (_, i) => (i % 4 === 3 ? base.slice(0, base.length - fill.length) + fill : base));

/** Один удар в начале каждой четвёртой доли фразы. */
const crashEvery4 = (len: number) => Array.from({ length: 4 }, (_, i) => (i === 0 ? 'x' + '.'.repeat(len - 1) : '.'.repeat(len)));

/** Арпеджио восьмыми по трём нотам. */
const arp3 = (a: string, b: string, c: string) => `${a}:2 ${b}:2 ${c}:2 ${b}:2 ${a}:2 ${b}:2 ${c}:2 ${b}:2`;
/** Арпеджио восьмыми по четырём нотам. */
const arp4 = (a: string, b: string, c: string, d: string) => `${a}:2 ${b}:2 ${c}:2 ${d}:2 ${c}:2 ${b}:2 ${c}:2 ${b}:2`;

// ───────────── Хард-рок: ми минор, 112, шаффл-намёк ─────────────

const HR_ARP: [string, string, string][] = [
  ['E3', 'B3', 'G4'], ['E3', 'B3', 'G4'], ['G3', 'D4', 'B4'], ['D3', 'A3', 'F#4'],
  ['E3', 'B3', 'G4'], ['E3', 'B3', 'G4'], ['A3', 'E4', 'C#5'], ['B3', 'F#4', 'D#5'],
];
const HR_ORGAN = ['E3+G3+B3', 'E3+G3+B3', 'G3+B3+D4', 'D3+F#3+A3', 'E3+G3+B3', 'E3+G3+B3', 'A3+E4', 'B3+F#4'];
const rr = (r: string, a: string, b: string) => `${r}pm:2 ${r}pm:2 ${r}pm:2 ${r}pm:2 ${a}pm:2 ${b}pm:2 ${r}p!:4`;
const HR_RIFF = [
  rr('E2', 'G2', 'A2'),
  'E2pm:2 E2pm:2 E2pm:2 E2pm:2 E2pm:2 G2pm:2 E2p!:2 .:2',
  rr('G2', 'A2', 'G2'),
  rr('D3', 'E3', 'D3'),
  rr('E2', 'G2', 'A2'),
  'E2pm:2 E2pm:2 E2pm:2 E2pm:2 E2pm:2 G2pm:2 E2p!:2 .:2',
  rr('A2', 'B2', 'A2'),
  'B2pm:2 B2pm:2 B2pm:2 B2pm:2 C3pm:2 B2pm:2 B2p!:2 .:2',
];
const HR_RING = [
  'E2p:6 E2p:2 G2p:4 A2p:4',
  'E2p:6 E2p:2 D3p:4 E3p:2 .:2',
  'G2p:6 G2p:2 B2p:4 D3p:4',
  'D3p:6 D3p:2 A2p:4 D3p:4',
  'E2p:6 E2p:2 G2p:4 A2p:4',
  'E2p:6 E2p:2 D3p:4 E3p:2 .:2',
  'A2p:6 A2p:2 E3p:4 A3p:4',
  'B2p:6 B2p:2 F#3p:4 B3p:4',
];
const HR_LEAD = [
  'E5:4 G5:2 A5:2 B5:6 .:2',
  'A5:2 G5:2 E5:4 D5:2 E5:2 .:4',
  'D5:2 G5:2 B5:4 A5:2 G5:2 E5:4',
  'F#5:2 A5:2 D6:6 B5:2 A5:4',
  'E5:2 G5:2 B5:4 E6:4 D6:2 B5:2',
  'A5:6 G5:2 E5:4 .:4',
  'A5:2 C6:2 E6:4 D6:2 C6:2 A5:4',
  'D#6:4 B5:4 F#5:4 B5:2 D#6:2',
];
const HR_BASS = [
  'E2:2 E2:2 E2:2 E2:2 G2:2 A2:2 E2:4',
  'E2:2 E2:2 E2:2 E2:2 E2:2 G2:2 E2:2 .:2',
  'G2:2 G2:2 G2:2 G2:2 A2:2 G2:2 G2:4',
  'D3:2 D3:2 D3:2 D3:2 E3:2 D3:2 D3:4',
  'E2:2 E2:2 E2:2 E2:2 G2:2 A2:2 E2:4',
  'E2:2 E2:2 E2:2 E2:2 E2:2 G2:2 E2:2 .:2',
  'A2:2 A2:2 A2:2 A2:2 B2:2 A2:2 A2:4',
  'B2:2 B2:2 B2:2 B2:2 C3:2 B2:2 B2:2 .:2',
];

// ───────────── Рок-баллада: ре мажор, 70 ─────────────

const BA_ARP = [
  ['D3', 'A3', 'D4', 'F#4'], ['A2', 'E3', 'A3', 'C#4'], ['B2', 'F#3', 'B3', 'D4'], ['G2', 'D3', 'G3', 'B3'],
  ['D3', 'A3', 'D4', 'F#4'], ['A2', 'E3', 'A3', 'C#4'], ['G2', 'D3', 'G3', 'B3'], ['A2', 'E3', 'A3', 'C#4'],
];
const BA_PAD = ['D3+A3+D4+F#4', 'A2+E3+A3+C#4', 'B2+F#3+B3+D4', 'G2+D3+G3+B3', 'D3+A3+D4+F#4', 'A2+E3+A3+C#4', 'G2+D3+G3+B3', 'A2+E3+A3+C#4'];
const BA_LEAD = [
  'F#5:6 A5:2 D6:8',
  'C#6:6 B5:2 A5:8',
  'B5:6 D6:2 F#6:8',
  'G6:4 F#6:4 D6:8',
  'F#5:4 A5:4 D6:4 F#6:4',
  'E6:6 C#6:2 A5:8',
  'B5:4 D6:4 G6:8',
  'E6:8 C#6:4 .:4',
];
const BA_BASS_N: [string, string][] = [['D2', 'A2'], ['A2', 'E3'], ['B2', 'F#3'], ['G2', 'D3'], ['D2', 'A2'], ['A2', 'E3'], ['G2', 'D3'], ['A2', 'E3']];
const BA_BASS = BA_BASS_N.map(([r, f]) => `${r}:8 ${r}:4 ${f}:4`);
const BA_PW = ['D3p:16', 'A2p:16', 'B2p:16', 'G2p:16', 'D3p:16', 'A2p:16', 'G2p:16', 'A2p:16'];

const CLASSIC: TrackV2[] = [
  {
    id: 'hardrock',
    nameKey: 'defenceMusicHardrock',
    bpm: 112,
    swing: 0.12,
    vol: 0.9,
    layers: [
      { inst: 'cgtr', to: 0, bars: HR_ARP.map(([a, b, c]) => arp3(a, b, c)), pan: -0.2 },
      { inst: 'organ', bars: HR_ORGAN.map((c) => `${c}:16`), gain: 0.7 },
      { inst: 'dgtr', from: 1, to: 1, bars: HR_RIFF, double: true, drive: 9 },
      { inst: 'dgtr', from: 2, bars: HR_RING, double: true, drive: 10 },
      { inst: 'lead', from: 1, bars: HR_LEAD, pan: 0.15, drive: 6, gain: 0.85 },
      { inst: 'bass', from: 1, bars: HR_BASS },
      { inst: 'kick', from: 1, bars: ['x.......x.x.....', 'x.......x.x..x..'] },
      { inst: 'snare', from: 1, bars: fills('....x.......x...', 'xxx!') },
      { inst: 'hat', from: 1, to: 1, bars: ['x.x.x.x.x.x.x.x.'] },
      { inst: 'hat', from: 2, bars: ['x.o.x.o.x.o.x.o.'] },
      { inst: 'crash', from: 2, bars: crashEvery4(16) },
    ],
  },
  {
    id: 'ballad',
    nameKey: 'defenceMusicBallad',
    bpm: 70,
    swing: 0,
    vol: 0.9,
    layers: [
      { inst: 'cgtr', to: 1, bars: BA_ARP.map(([a, b, c, d]) => arp4(a, b, c, d)), pan: -0.2 },
      { inst: 'strings', bars: BA_PAD.map((c) => `${c}:16`), gain: 0.9 },
      { inst: 'epiano', from: 1, bars: BA_LEAD, pan: 0.15 },
      { inst: 'bass', from: 1, bars: BA_BASS, gain: 0.85 },
      { inst: 'dgtr', from: 2, bars: BA_PW, double: true, drive: 8, gain: 0.8 },
      { inst: 'kick', from: 1, to: 1, bars: ['x.......x.......'], gain: 0.8 },
      { inst: 'snare', from: 1, to: 1, bars: ['........x.......'], gain: 0.55 },
      { inst: 'hat', from: 1, to: 1, bars: ['~.~.~.~.~.~.~.~.'] },
      { inst: 'kick', from: 2, bars: ['x.......x.x.....'] },
      { inst: 'snare', from: 2, bars: fills('....x.......x...', 'xxx!') },
      { inst: 'hat', from: 2, bars: ['x.x.x.x.x.x.x.x.'] },
      { inst: 'crash', from: 2, bars: crashEvery4(16) },
    ],
  },
];

// ───────────── Партии экранов игры ─────────────

interface SceneSet {
  /** Подложка; `null` — без неё (аркада). */
  pad: Inst | null;
  bassInst: Inst;
  arpInst: Inst;
  /** Четыре такта подготовки и награды: аккорды, арпеджио, корни баса. */
  chords: string[];
  arp: [string, string, string][];
  roots: string[];
  /** Награда: мелодия на четыре такта. */
  reward: { inst: Inst; bars: string[] };
  /** Победа. */
  win: { inst: Inst; lead: string[]; chords: string[]; bass: string[]; gtr?: string[] };
  /** Поражение: нисходящая мелодия, аккорды, корни. */
  lose: { inst: Inst; bell: string[]; chords: string[]; roots: string[] };
  /** Ударные: полные (рок), лёгкие или никаких. */
  drums: 'rock' | 'soft' | 'none';
}

/** Партии четырёх экранов вне боя для одной мелодии. */
function scenes(o: SceneSet): Layer[] {
  const L: Layer[] = [];
  const pad = (at: number[], chords: string[], gain: number) => {
    if (o.pad) L.push({ inst: o.pad, at, bars: chords.map((c) => `${c}:16`), gain });
  };
  // Подготовка (4): тихо и неспешно.
  pad([4], o.chords, 0.7);
  L.push({ inst: o.arpInst, at: [4], bars: o.arp.map(([a, b, c]) => arp3(a, b, c)), gain: 0.8, pan: -0.2 });
  L.push({ inst: o.bassInst, at: [4], bars: o.roots.map((r) => `${r}:8 .:8`), gain: 0.6 });
  // Итог волны (3): светлее, с мелодией и лёгким ритмом.
  pad([3], o.chords, 0.7);
  L.push({ inst: o.arpInst, at: [3], bars: o.arp.map(([a, b, c]) => arp3(a, b, c)), gain: 0.7, pan: -0.2 });
  L.push({ inst: o.reward.inst, at: [3], bars: o.reward.bars, gain: 0.95, pan: 0.15 });
  L.push({ inst: o.bassInst, at: [3], bars: o.roots.map((r) => `${r}:8 ${r}:4 ${r}:4`), gain: 0.7 });
  if (o.drums !== 'none') {
    L.push({ inst: 'kick', at: [3], bars: ['x.......x.......'], gain: 0.6 });
    L.push({ inst: 'hat', at: [3], bars: ['~.~.~.~.~.~.~.~.'] });
  }
  // Победа (5): громко, с главным ходом вверх.
  pad([5], o.win.chords, 0.8);
  L.push({ inst: o.win.inst, at: [5], bars: o.win.lead, gain: 1, pan: 0.1 });
  L.push({ inst: o.bassInst, at: [5], bars: o.win.bass, gain: 0.8 });
  if (o.win.gtr) L.push({ inst: 'dgtr', at: [5], bars: o.win.gtr, double: true, drive: 9, gain: 0.85 });
  if (o.drums !== 'none') {
    L.push({ inst: 'kick', at: [5], bars: ['x.......x.x.....'] });
    L.push({ inst: 'snare', at: [5], bars: o.drums === 'rock' ? ['....x.......x...'] : ['........x.......'], gain: o.drums === 'rock' ? 1 : 0.6 });
    L.push({ inst: 'hat', at: [5], bars: ['x.x.x.x.x.x.x.x.'] });
    L.push({ inst: 'crash', at: [5], bars: crashEvery4(16) });
  }
  // Поражение (6): медленно, вниз, редкое «сердцебиение».
  pad([6], o.lose.chords, 0.85);
  L.push({ inst: o.lose.inst, at: [6], bars: o.lose.bell, gain: 0.9 });
  L.push({ inst: o.bassInst, at: [6], bars: o.lose.roots.map((r) => `${r}:16`), gain: 0.6 });
  if (o.drums !== 'none') L.push({ inst: 'kick', at: [6], bars: ['x.x.............'], gain: 0.5 });
  return L;
}

const oct = (r: string, o: string) => `${r}:2 ${o}:2 ${r}:2 ${o}:2 ${r}:2 ${o}:2 ${r}:2 ${o}:2`;

// ───────────── Аркадная: соль минор, 140, прямоугольные волны ─────────────

const AR_ARP: [string, string, string][] = [
  ['G4', 'Bb4', 'D5'], ['Eb4', 'G4', 'Bb4'], ['D4', 'F4', 'Bb4'], ['C4', 'F4', 'A4'],
  ['G4', 'Bb4', 'D5'], ['Eb4', 'G4', 'Bb4'], ['C4', 'Eb4', 'G4'], ['D4', 'F#4', 'A4'],
];
const arpFast = (a: string, b: string, c: string) => `${a} ${b} ${c} ${b} ${a} ${b} ${c} ${b} ${a} ${b} ${c} ${b} ${a} ${b} ${c} ${b}`;
const AR_MEL = [
  'G5:2 .:2 Bb5:2 .:2 D6:4 C6:2 Bb5:2',
  'Bb5:2 .:2 G5:2 .:2 Eb5:4 G5:2 .:2',
  'F5:2 .:2 Bb5:2 .:2 D6:4 F6:2 D6:2',
  'C6:2 .:2 A5:2 .:2 F5:4 A5:2 C6:2',
  'G5:2 .:2 Bb5:2 .:2 D6:4 G6:4',
  'Eb6:2 .:2 D6:2 .:2 Bb5:4 G5:2 Bb5:2',
  'C6:2 .:2 Eb6:2 .:2 G6:4 F6:2 Eb6:2',
  'F#6:2 .:2 D6:2 .:2 A5:4 D6:4',
];
const AR_BASS: [string, string][] = [['G2', 'G3'], ['Eb2', 'Eb3'], ['Bb2', 'Bb3'], ['F2', 'F3'], ['G2', 'G3'], ['Eb2', 'Eb3'], ['C3', 'C4'], ['D3', 'D4']];

// ───────────── Симфонический метал: си минор, 128 ─────────────

const SY_ARP: [string, string, string][] = [
  ['B3', 'F#4', 'D5'], ['G3', 'D4', 'B4'], ['A3', 'F#4', 'D5'], ['A3', 'E4', 'C#5'],
  ['B3', 'F#4', 'D5'], ['G3', 'D4', 'B4'], ['G3', 'E4', 'B4'], ['A#3', 'F#4', 'C#5'],
];
const SY_PAD = ['B3+D4+F#4', 'B3+D4+G4', 'A3+D4+F#4', 'A3+C#4+E4', 'B3+D4+F#4', 'B3+D4+G4', 'G3+B3+E4', 'A#3+C#4+F#4'];
const SY_MEL = [
  'F#5:6 B5:2 A5:4 F#5:4',
  'G5:6 B5:2 D6:8',
  'A5:6 F#5:2 D5:8',
  'E5:4 G5:4 A5:4 C#6:4',
  'D6:6 B5:2 F#5:8',
  'B5:6 G5:2 D5:8',
  'E5:4 G5:4 B5:4 E6:4',
  'C#6:6 A#5:2 F#5:8',
];
const SY_ROOT = ['B2', 'G2', 'D3', 'A2', 'B2', 'G2', 'E2', 'F#2'];
const SY_CHUG = SY_ROOT.map((r) => `${r}pm:2 ${r}pm ${r}pm ${r}pm:2 ${r}pm ${r}pm ${r}pm:2 ${r}pm:2 ${r}pm:4`);

const FIRST: TrackV2[] = [
  {
    id: 'arcade',
    nameKey: 'defenceMusicArcade',
    bpm: 140,
    swing: 0,
    vol: 0.95,
    layers: [
      { inst: 'chip', to: 0, bars: AR_ARP.map(([a, b, c]) => arp3(a, b, c)), gain: 0.9, pan: -0.2 },
      { inst: 'chip', from: 1, bars: AR_ARP.map(([a, b, c]) => arpFast(a, b, c)), gain: 0.55, pan: -0.25 },
      { inst: 'chip', from: 1, bars: AR_MEL, gain: 1.1, pan: 0.15 },
      { inst: 'tri', to: 0, bars: AR_BASS.map(([r]) => `${r}:8 ${r}:8`) },
      { inst: 'tri', from: 1, bars: AR_BASS.map(([r, o]) => oct(r, o)) },
      { inst: 'kick', from: 1, to: 1, bars: ['x.......x.......'] },
      { inst: 'kick', from: 2, bars: ['x..x..x.x..x..x.'] },
      { inst: 'snare', from: 1, bars: fills('....x.......x...', 'xxx!') },
      { inst: 'hat', from: 1, to: 1, bars: ['x.x.x.x.x.x.x.x.'] },
      { inst: 'hat', from: 2, bars: ['xxxxxxxxxxxxxxxx'], gain: 0.6 },
      ...scenes({
        pad: null,
        bassInst: 'tri',
        arpInst: 'chip',
        chords: [],
        arp: [['G4', 'Bb4', 'D5'], ['Eb4', 'G4', 'Bb4'], ['D4', 'F4', 'Bb4'], ['C4', 'F4', 'A4']],
        roots: ['G2', 'Eb2', 'Bb2', 'F2'],
        reward: { inst: 'chip', bars: ['G5:2 Bb5:2 D6:4 G6:8', 'Eb5:2 G5:2 Bb5:4 Eb6:8', 'D5:2 F5:2 Bb5:4 D6:8', 'F5:2 A5:2 C6:4 F6:8'] },
        win: {
          inst: 'chip',
          lead: ['G5:2 Bb5:2 D6:2 G6:2 D6:2 G6:2 Bb6:4', 'Eb6:2 G6:2 Bb6:4 G6:8', 'D6:2 F6:2 Bb6:4 F6:2 D6:2 Bb5:4', 'G6:16'],
          chords: [],
          bass: [oct('G2', 'G3'), oct('Eb2', 'Eb3'), oct('Bb2', 'Bb3'), 'G2:16'],
        },
        lose: {
          inst: 'chip',
          bell: ['G6:8 D6:8', 'Eb6:8 Bb5:8', 'C6:8 G5:8', 'D5:16'],
          chords: [],
          roots: ['G2', 'Eb2', 'C3', 'D3'],
        },
        drums: 'rock',
      }),
    ],
  },
  {
    id: 'symphonic',
    nameKey: 'defenceMusicSymphonic',
    bpm: 128,
    swing: 0,
    vol: 0.9,
    layers: [
      { inst: 'cgtr', to: 1, bars: SY_ARP.map(([a, b, c]) => arp3(a, b, c)), pan: -0.2 },
      { inst: 'strings', to: 2, bars: SY_PAD.map((c) => `${c}:16`), gain: 0.9 },
      { inst: 'strings', from: 1, bars: SY_MEL, gain: 1.3, pan: 0.1 },
      { inst: 'lead', from: 2, bars: SY_MEL, drive: 5, gain: 0.7, pan: -0.1 },
      { inst: 'dgtr', from: 1, to: 1, bars: SY_ROOT.map((r) => `${r}pm:4 ${r}pm:4 ${r}pm:4 ${r}pm:4`), double: true, drive: 9, gain: 0.85 },
      { inst: 'dgtr', from: 2, bars: SY_CHUG, double: true, drive: 11 },
      { inst: 'bass', from: 1, to: 1, bars: SY_ROOT.map((r) => `${r}:8 ${r}:8`) },
      { inst: 'bass', from: 2, bars: SY_ROOT.map((r) => `${r}:2 ${r}:2 ${r}:2 ${r}:2 ${r}:2 ${r}:2 ${r}:2 ${r}:2`) },
      { inst: 'kick', from: 1, to: 1, bars: ['x.......x.......'] },
      { inst: 'kick', from: 2, bars: ['x.xxx.xxx.xxx.x.'], gain: 0.85 },
      { inst: 'snare', from: 1, bars: fills('....x.......x...', 'xxx!') },
      { inst: 'hat', from: 2, bars: ['.x.x.x.x.x.x.x.x'] },
      { inst: 'crash', from: 2, bars: crashEvery4(16) },
      ...scenes({
        pad: 'strings',
        bassInst: 'bass',
        arpInst: 'cgtr',
        chords: ['B3+D4+F#4', 'G3+B3+D4', 'A3+D4+F#4', 'B3+D4+F#4'],
        arp: [['B3', 'F#4', 'D5'], ['G3', 'D4', 'B4'], ['A3', 'F#4', 'D5'], ['B3', 'F#4', 'D5']],
        roots: ['B2', 'G2', 'D3', 'B2'],
        reward: { inst: 'bell', bars: ['F#5:4 B5:4 D6:8', 'D5:4 G5:4 B5:8', 'F#5:4 A5:4 D6:8', 'F#5:4 B5:4 F#6:8'] },
        win: {
          inst: 'lead',
          lead: ['B5:4 D6:4 F#6:4 D6:4', 'D6:4 G6:4 B6:8', 'A5:4 D6:4 F#6:4 A6:4', 'B6:16'],
          chords: ['B3+D4+F#4', 'G3+B3+D4', 'D3+A3+F#4', 'B3+D4+F#4'],
          bass: ['B2:4 B2:4 D3:4 F#3:4', 'G2:16', 'D3:8 A2:8', 'B2:16'],
          gtr: ['B2p:16', 'G2p:16', 'D3p:16', 'B2p:16'],
        },
        lose: {
          inst: 'bell',
          bell: ['F#6:8 D6:8', 'D6:8 B5:8', 'A5:8 F#5:8', 'F#5:16'],
          chords: ['B3+D4+F#4', 'G3+B3+D4', 'E3+G3+B3', 'F#3+A#3+C#4'],
          roots: ['B2', 'G2', 'E2', 'F#2'],
        },
        drums: 'rock',
      }),
    ],
  },
];

const byId = (id: TrackId2) => CLASSIC.find((t) => t.id === id)!;
const withScenes = (t: TrackV2, extra: Layer[]): TrackV2 => ({ ...t, layers: [...t.layers, ...extra] });

const HARDROCK = withScenes(
  byId('hardrock'),
  scenes({
    pad: 'organ',
    bassInst: 'bass',
    arpInst: 'cgtr',
    chords: ['E3+G3+B3', 'G3+B3+D4', 'D3+F#3+A3', 'E3+G3+B3'],
    arp: [HR_ARP[0], HR_ARP[2], HR_ARP[3], HR_ARP[0]],
    roots: ['E2', 'G2', 'D3', 'E2'],
    reward: { inst: 'epiano', bars: ['E5:2 G5:2 B5:4 E6:8', 'D5:2 G5:2 B5:4 D6:8', 'D5:2 F#5:2 A5:4 D6:8', 'E5:2 G5:2 B5:4 E6:8'] },
    win: {
      inst: 'lead',
      lead: ['B5:4 E6:4 G6:4 B6:4', 'A6:4 G6:4 E6:8', 'D6:4 G6:4 A6:4 B6:4', 'E6:16'],
      chords: ['E3+G3+B3', 'E3+G3+B3', 'G3+B3+D4', 'E3+G3+B3'],
      bass: ['E2:4 G2:4 A2:4 B2:4', 'E2:16', 'G2:4 A2:4 B2:4 D3:4', 'E2:16'],
      gtr: ['E2p:4 G2p:4 A2p:4 B2p:4', 'E3p:12 .:4', 'G2p:4 A2p:4 B2p:4 D3p:4', 'E3p:16'],
    },
    lose: {
      inst: 'bell',
      bell: ['B5:8 G5:8', 'G5:8 E5:8', 'E5:8 C5:8', 'D#5:16'],
      chords: ['E3+G3+B3', 'C3+E3+G3', 'A2+C3+E3', 'B2+D#3+F#3'],
      roots: ['E2', 'C3', 'A2', 'B2'],
    },
    drums: 'rock',
  }),
);

const BALLAD = withScenes(
  byId('ballad'),
  scenes({
    pad: 'strings',
    bassInst: 'bass',
    arpInst: 'cgtr',
    chords: ['D3+A3+D4+F#4', 'A2+E3+A3+C#4', 'B2+F#3+B3+D4', 'G2+D3+G3+B3'],
    arp: [['D3', 'A3', 'F#4'], ['A2', 'E3', 'C#4'], ['B2', 'F#3', 'D4'], ['G2', 'D3', 'B3']],
    roots: ['D2', 'A2', 'B2', 'G2'],
    reward: { inst: 'bell', bars: ['A5:4 D6:4 F#6:8', 'E6:4 A5:4 C#6:8', 'D6:4 F#6:4 B5:8', 'B5:4 D6:4 G6:8'] },
    win: {
      inst: 'epiano',
      lead: ['F#5:4 A5:4 D6:8', 'E6:4 A5:4 C#6:8', 'D6:4 F#6:4 B5:8', 'A5:8 D6:8'],
      chords: ['D3+A3+D4+F#4', 'A2+E3+A3+C#4', 'G2+D3+G3+B3', 'D3+A3+D4+F#4'],
      bass: ['D2:8 A2:8', 'A2:8 E3:8', 'G2:8 D3:8', 'D2:16'],
      gtr: ['D3p:16', 'A2p:16', 'G2p:16', 'D3p:16'],
    },
    lose: {
      inst: 'bell',
      bell: ['F#6:8 D6:8', 'D6:8 B5:8', 'B5:8 G5:8', 'A5:16'],
      chords: ['D3+A3+D4+F#4', 'B2+F#3+B3+D4', 'G2+D3+G3+B3', 'A2+E3+A3+C#4'],
      roots: ['D2', 'B2', 'G2', 'A2'],
    },
    drums: 'rock',
  }),
);


// ───────────── Новые мелодии: разный темп, метр рисунка и звук ─────────────

// Транс: фа-диез минор, 138, четыре четверти.
const TR_CH = ['F#3+A3+C#4', 'D3+F#3+A3', 'A3+C#4+E4', 'E3+G#3+B3', 'F#3+A3+C#4', 'D3+F#3+A3', 'E3+G#3+B3', 'C#3+E3+G#3'];
const TR_RT = ['F#2', 'D2', 'A2', 'E2', 'F#2', 'D2', 'E2', 'C#3'];
const TR_ARP: [string, string, string][] = [
  ['F#4', 'A4', 'C#5'], ['D4', 'F#4', 'A4'], ['A4', 'C#5', 'E5'], ['E4', 'G#4', 'B4'],
  ['F#4', 'A4', 'C#5'], ['D4', 'F#4', 'A4'], ['E4', 'G#4', 'B4'], ['C#4', 'E4', 'G#4'],
];
const TR_LEAD = [
  'C#6:6 .:2 A5:4 C#6:4',
  'D6:6 .:2 A5:4 F#5:4',
  'E6:6 .:2 C#6:4 A5:4',
  'E6:4 G#6:4 B6:8',
  'C#6:6 .:2 A5:4 C#6:4',
  'F#6:6 .:2 D6:4 A5:4',
  'G#6:6 .:2 E6:4 B5:4',
  'C#6:8 E6:4 G#6:4',
];

// Фламенко: ля фригийский, 126, рисунок 3+3+2.
const FL_CH = ['A2+E3+A3+C4', 'G2+D3+G3+B3', 'F2+C3+F3+A3', 'E2+B2+E3+G#3', 'A2+E3+A3+C4', 'G2+D3+G3+B3', 'F2+C3+F3+A3', 'E2+B2+E3+G#3'];
const FL_RT = ['A2', 'G2', 'F2', 'E2', 'A2', 'G2', 'F2', 'E2'];
const FL_ARP: [string, string, string][] = [
  ['A3', 'C4', 'E4'], ['G3', 'B3', 'D4'], ['F3', 'A3', 'C4'], ['E3', 'G#3', 'B3'],
  ['A3', 'C4', 'E4'], ['G3', 'B3', 'D4'], ['F3', 'A3', 'C4'], ['E3', 'G#3', 'B3'],
];
const FL_LEAD = [
  'E6:2 F6:2 E6:2 C6:2 A5:4 .:4',
  'D6:2 E6:2 D6:2 B5:2 G5:4 .:4',
  'C6:2 D6:2 C6:2 A5:2 F5:4 .:4',
  'E6:2 F6:2 G#6:2 F6:2 E6:8',
  'A6:4 G6:2 F6:2 E6:4 C6:4',
  'D6:4 C6:2 B5:2 G5:4 B5:4',
  'C6:4 A5:2 C6:2 F6:4 E6:4',
  'E6:2 F6:2 G#6:2 B6:2 E6:8',
];

// Ска: до мажор, 160, гитара на слабые доли, бас шагами.
const SK_CH = ['C4+E4+G4', 'A3+C4+E4', 'F3+A3+C4', 'G3+B3+D4', 'C4+E4+G4', 'A3+C4+E4', 'D4+F4+A4', 'G3+B3+D4'];
const SK_WALK = [
  'C3:4 E3:4 G3:4 E3:4', 'A2:4 C3:4 E3:4 C3:4', 'F2:4 A2:4 C3:4 A2:4', 'G2:4 B2:4 D3:4 B2:4',
  'C3:4 E3:4 G3:4 E3:4', 'A2:4 C3:4 E3:4 C3:4', 'D3:4 F3:4 A3:4 F3:4', 'G2:4 B2:4 D3:4 B2:4',
];
const SK_ROOT = ['C3', 'A2', 'F2', 'G2', 'C3', 'A2', 'D3', 'G2'];
const SK_LEAD = [
  'E5:2 G5:2 C6:4 B5:2 G5:2 E5:4',
  'C6:2 B5:2 A5:4 E5:4 .:4',
  'A5:2 C6:2 F6:4 E6:2 C6:2 A5:4',
  'B5:2 D6:2 G6:4 F6:2 D6:2 B5:4',
  'G5:2 C6:2 E6:4 D6:2 C6:2 G5:4',
  'E6:2 D6:2 C6:4 A5:4 .:4',
  'F6:2 E6:2 D6:4 A5:2 D6:2 F6:4',
  'D6:2 B5:2 G5:4 D5:4 .:4',
];

const pads = (xs: string[]) => xs.map((c) => `${c}:16`);
const calmArp = (xs: [string, string, string][]) => xs.map(([a, b, c]) => arpFast(a, b, c));

const TRANCE = withScenes(
  {
    id: 'trance', nameKey: 'defenceMusicTrance', bpm: 138, swing: 0, vol: 0.9,
    layers: [
      { inst: 'strings', bars: pads(TR_CH), gain: 0.8 },
      { inst: 'chip', bars: calmArp(TR_ARP), gain: 0.4, pan: 0.2 },
      { inst: 'bass', from: 1, bars: TR_RT.map((r) => `.:2 ${r}:2 .:2 ${r}:2 .:2 ${r}:2 .:2 ${r}:2`), gain: 0.95 },
      { inst: 'lead', from: 1, bars: TR_LEAD, drive: 4, gain: 0.8, pan: -0.1 },
      { inst: 'kick', from: 1, bars: ['x...x...x...x...'] },
      { inst: 'snare', from: 1, bars: ['....x.......x...'], gain: 0.8 },
      { inst: 'hat', from: 1, bars: ['..o...o...o...o.'] },
      { inst: 'hat', from: 2, bars: ['x~x~x~x~x~x~x~x~'], gain: 0.6 },
      { inst: 'lead', from: 2, bars: TR_LEAD.map((b) => transpose(b, 12)), drive: 4, gain: 0.45, pan: 0.2 },
      { inst: 'snare', from: 2, bars: ['....x...x...xxxx'], gain: 0.7 },
      { inst: 'crash', from: 2, bars: crashEvery4(16) },
    ],
  },
  scenes({
    pad: 'strings', bassInst: 'bass', arpInst: 'bell',
    chords: TR_CH.slice(0, 4), arp: TR_ARP.slice(0, 4), roots: ['F#2', 'D3', 'A2', 'E3'],
    reward: { inst: 'epiano', bars: ['C#6:4 A5:4 F#6:8', 'D6:4 A5:4 F#6:8', 'E6:4 C#6:4 A6:8', 'G#6:4 E6:4 B6:8'] },
    win: {
      inst: 'lead',
      lead: ['C#6:4 F#6:4 A6:4 C#7:4', 'D7:4 C#7:4 A6:8', 'E6:4 A6:4 C#7:4 E7:4', 'F#7:16'],
      chords: ['F#3+A3+C#4', 'D3+F#3+A3', 'A3+C#4+E4', 'F#3+A3+C#4'],
      bass: ['F#2:4 F#2:4 A2:4 C#3:4', 'D2:16', 'A2:4 B2:4 C#3:4 E3:4', 'F#2:16'],
    },
    lose: {
      inst: 'bell', bell: ['C#6:8 A5:8', 'A5:8 F#5:8', 'F#5:8 D5:8', 'C#5:16'],
      chords: ['F#3+A3+C#4', 'D3+F#3+A3', 'B2+D3+F#3', 'C#3+E3+G#3'], roots: ['F#2', 'D3', 'B2', 'C#3'],
    },
    drums: 'rock',
  }),
);

const FLAMENCO = withScenes(
  {
    id: 'flamenco', nameKey: 'defenceMusicFlamenco', bpm: 126, swing: 0, vol: 0.9,
    layers: [
      { inst: 'cgtr', to: 0, bars: calmArp(FL_ARP), pan: -0.2 },
      { inst: 'strings', bars: pads(FL_CH), gain: 0.55 },
      { inst: 'cgtr', from: 1, bars: FL_CH.map((c) => `${c}!:1 .:5 ${c}:1 .:5 ${c}:1 .:1 ${c}~:1 .:1`), pan: -0.25 },
      { inst: 'cgtr', from: 1, bars: FL_ARP.map(([a, b, c]) => arp3(a, b, c)), pan: 0.3, gain: 0.7 },
      { inst: 'bass', from: 1, bars: FL_RT.map((r) => `${r}:2 .:4 ${r}:2 .:4 ${r}:2 ${r}:2`) },
      { inst: 'lead', from: 1, bars: FL_LEAD, drive: 2, gain: 0.85, pan: 0.1 },
      { inst: 'kick', from: 1, bars: ['x.....x.....x.x.'] },
      { inst: 'tom', from: 1, bars: ['..x...x.....o.x.', '..x...x...x.o...'] },
      { inst: 'hat', from: 1, bars: ['x.x.x.x.x.x.x.x.'], gain: 0.7 },
      { inst: 'snare', from: 2, bars: ['....x.......x...'] },
      { inst: 'dgtr', from: 2, bars: FL_RT.map((r) => `${r}pm:2 ${r}pm:2 ${r}p!:2 .:4 ${r}pm:2 ${r}p!:2 .:2`), double: true, drive: 7, gain: 0.6 },
      { inst: 'crash', from: 2, bars: crashEvery4(16) },
    ],
  },
  scenes({
    pad: 'strings', bassInst: 'bass', arpInst: 'cgtr',
    chords: FL_CH.slice(0, 4), arp: FL_ARP.slice(0, 4), roots: FL_RT.slice(0, 4),
    reward: { inst: 'epiano', bars: ['E6:2 F6:2 E6:4 C6:8', 'D6:2 E6:2 D6:4 B5:8', 'C6:2 D6:2 C6:4 A5:8', 'E6:2 F6:2 G#6:4 E6:8'] },
    win: {
      inst: 'lead',
      lead: ['A5:4 C6:4 E6:4 A6:4', 'G6:4 B6:4 D7:4 B6:4', 'F6:4 A6:4 C7:4 A6:4', 'A6:16'],
      chords: ['A2+E3+A3+C4', 'G2+D3+G3+B3', 'F2+C3+F3+A3', 'A2+E3+A3+C4'],
      bass: ['A2:4 A2:4 C3:4 E3:4', 'G2:16', 'F2:4 F2:4 A2:4 C3:4', 'A2:16'],
    },
    lose: {
      inst: 'bell', bell: ['E6:8 C6:8', 'D6:8 B5:8', 'C6:8 A5:8', 'G#5:16'],
      chords: ['A2+E3+A3+C4', 'G2+D3+G3+B3', 'F2+C3+F3+A3', 'E2+B2+E3+G#3'], roots: ['A2', 'G2', 'F2', 'E2'],
    },
    drums: 'soft',
  }),
);

const upbeat = (c: string) => `.:2 ${c}:1 .:3 ${c}:1 .:3 ${c}:1 .:3 ${c}:1 .:1`;

const SKA = withScenes(
  {
    id: 'ska', nameKey: 'defenceMusicSka', bpm: 160, swing: 0, vol: 0.9,
    layers: [
      { inst: 'cgtr', bars: SK_CH.map(upbeat), pan: -0.25 },
      { inst: 'bass', bars: SK_WALK, gain: 0.9 },
      { inst: 'organ', from: 1, bars: SK_CH.map((c) => `${c}:2 .:2 ${c}:2 .:2 ${c}:2 .:2 ${c}:2 .:2`), gain: 0.35, pan: 0.2 },
      { inst: 'lead', from: 1, bars: SK_LEAD, gain: 0.75, pan: 0.15 },
      { inst: 'kick', from: 1, to: 1, bars: ['x.......x.......'] },
      { inst: 'snare', from: 1, bars: ['....x.......x...'] },
      { inst: 'hat', from: 1, bars: ['x.x.x.x.x.x.x.x.'] },
      { inst: 'kick', from: 2, bars: ['x...x...x...x...'] },
      { inst: 'dgtr', from: 2, bars: SK_ROOT.map((r) => upbeat(`${r}pm`)), double: true, drive: 6, gain: 0.7 },
      { inst: 'crash', from: 2, bars: crashEvery4(16) },
    ],
  },
  scenes({
    pad: 'organ', bassInst: 'bass', arpInst: 'epiano',
    chords: SK_CH.slice(0, 4), arp: [['C4', 'E4', 'G4'], ['A3', 'C4', 'E4'], ['F3', 'A3', 'C4'], ['G3', 'B3', 'D4']], roots: ['C3', 'A2', 'F2', 'G2'],
    reward: { inst: 'bell', bars: ['E6:2 G6:2 C7:4 G6:8', 'C6:2 E6:2 A6:4 E6:8', 'A5:2 C6:2 F6:4 C6:8', 'B5:2 D6:2 G6:4 D6:8'] },
    win: {
      inst: 'lead',
      lead: ['C6:4 E6:4 G6:4 C7:4', 'B6:4 A6:4 E6:8', 'F6:4 A6:4 C7:4 A6:4', 'C7:16'],
      chords: ['C4+E4+G4', 'A3+C4+E4', 'F3+A3+C4', 'C4+E4+G4'],
      bass: ['C3:4 E3:4 G3:4 E3:4', 'A2:4 C3:4 E3:4 C3:4', 'F2:4 A2:4 C3:4 A2:4', 'C3:16'],
    },
    lose: {
      inst: 'bell', bell: ['G6:8 E6:8', 'E6:8 C6:8', 'C6:8 A5:8', 'G5:16'],
      chords: ['C4+E4+G4', 'A3+C4+E4', 'D3+F3+A3', 'G3+B3+D4'], roots: ['C3', 'A2', 'D3', 'G2'],
    },
    drums: 'rock',
  }),
);


// Тёмное техно: ми фригийский, 130, четыре четверти, давящий бас.
const KB_CH = ['E3+G3+B3', 'E3+G3+B3', 'F3+A3+C4', 'E3+G3+B3', 'E3+G3+B3', 'E3+G3+B3', 'F3+A3+C4', 'D3+F3+A3'];
const KB_RT = ['E2', 'E2', 'F2', 'E2', 'E2', 'E2', 'F2', 'D2'];
const KB_LEAD = [
  'E5:3 .:1 E5:2 F5:2 E5:2 B4:2 .:4',
  'E5:3 .:1 G5:2 F5:2 E5:4 .:4',
  'F5:3 .:1 F5:2 G5:2 F5:2 C5:2 .:4',
  'E5:3 .:1 B5:2 A5:2 G5:4 E5:4',
  'E5:3 .:1 E5:2 F5:2 G5:2 B5:2 .:4',
  'B5:3 .:1 A5:2 G5:2 F5:4 E5:4',
  'F5:3 .:1 A5:2 C6:2 B5:4 A5:4',
  'D5:3 .:1 F5:2 A5:2 B5:2 E5:2 .:4',
];

// Евродэнс: ре минор, 124, синкопированные клавиши и бас восьмыми.
const EU_CH = ['D4+F4+A4', 'Bb3+D4+F4', 'A3+C4+F4', 'G3+C4+E4', 'D4+F4+A4', 'Bb3+D4+F4', 'G3+C4+E4', 'D4+F4+A4'];
const EU_RT = ['D3', 'Bb2', 'F2', 'C3', 'D3', 'Bb2', 'C3', 'D3'];
const EU_OC = ['D4', 'Bb3', 'F3', 'C4', 'D4', 'Bb3', 'C4', 'D4'];
const EU_ARP: [string, string, string][] = [
  ['D5', 'F5', 'A5'], ['Bb4', 'D5', 'F5'], ['A4', 'C5', 'F5'], ['G4', 'C5', 'E5'],
  ['D5', 'F5', 'A5'], ['Bb4', 'D5', 'F5'], ['G4', 'C5', 'E5'], ['D5', 'F5', 'A5'],
];
const EU_LEAD = [
  'A5:2 A5:2 D6:4 C6:2 A5:2 F5:4',
  'Bb5:2 Bb5:2 D6:4 C6:2 Bb5:2 F5:4',
  'A5:2 A5:2 C6:4 A5:2 F5:2 C5:4',
  'G5:2 G5:2 C6:4 E6:4 D6:2 C6:2',
  'A5:2 A5:2 D6:4 F6:2 E6:2 D6:4',
  'D6:2 D6:2 F6:4 E6:2 D6:2 Bb5:4',
  'C6:2 C6:2 E6:4 D6:2 C6:2 G5:4',
  'D6:8 A5:4 F5:4',
];

const DARKTECHNO = withScenes(
  {
    id: 'darktechno', nameKey: 'defenceMusicDarktechno', bpm: 130, swing: 0, vol: 0.9,
    layers: [
      { inst: 'strings', bars: pads(KB_CH), gain: 0.7 },
      { inst: 'tom', to: 0, bars: ['x.......x.......'], gain: 0.5 },
      { inst: 'bell', to: 0, bars: KB_RT.map((r) => `${transpose(r, 24)}:4 .:12`), gain: 0.6, pan: 0.2 },
      { inst: 'bass', from: 1, bars: KB_RT.map((r) => `${r}:1 ${r}:1 ${transpose(r, 12)}:1 ${r}:1 ${r}:1 ${r}:1 ${transpose(r, 12)}:1 ${r}:1 ${r}:1 ${r}:1 ${transpose(r, 12)}:1 ${r}:1 ${r}:1 ${transpose(r, 12)}:1 ${r}:1 ${r}:1`), gain: 0.95 },
      { inst: 'strings', from: 1, bars: KB_CH.map((c) => `${c}!:2 .:1 ${c}:2 .:1 ${c}:2 .:8`), gain: 0.8, pan: -0.2 },
      { inst: 'lead', from: 1, bars: KB_LEAD, drive: 8, gain: 0.85, pan: 0.1 },
      { inst: 'kick', from: 1, bars: ['x...x...x...x...'] },
      { inst: 'snare', from: 1, bars: ['....x.......x...'] },
      { inst: 'hat', from: 1, bars: ['..x...x...x...x.'] },
      { inst: 'tom', from: 1, bars: ['................', '..............xx'], gain: 0.8 },
      { inst: 'dgtr', from: 2, bars: KB_RT.map((r) => `${r}pm:2 ${r}pm:1 ${r}pm:1 .:2 ${r}pm:1 ${r}pm:1 ${r}pm:2 ${r}pm:1 ${r}pm:1 .:2 ${r}p!:2`), double: true, drive: 12, gain: 0.75 },
      { inst: 'hat', from: 2, bars: ['x~x~x~x~x~x~x~x~'], gain: 0.6 },
      { inst: 'crash', from: 2, bars: crashEvery4(16) },
    ],
  },
  scenes({
    pad: 'strings', bassInst: 'bass', arpInst: 'cgtr',
    chords: KB_CH.slice(0, 4), arp: [['E3', 'B3', 'G4'], ['E3', 'B3', 'G4'], ['F3', 'C4', 'A4'], ['E3', 'B3', 'G4']], roots: ['E2', 'E2', 'F2', 'E2'],
    reward: { inst: 'epiano', bars: ['B5:2 E6:2 G6:4 B6:8', 'B5:2 E6:2 G6:4 E6:8', 'C6:2 F6:2 A6:4 C7:8', 'B5:2 E6:2 G6:4 E6:8'] },
    win: {
      inst: 'lead',
      lead: ['E5:4 G5:4 B5:4 E6:4', 'F6:4 E6:4 B5:8', 'E6:4 G6:4 F6:4 E6:4', 'E6:16'],
      chords: ['E3+G3+B3', 'E3+G3+B3', 'F3+A3+C4', 'E3+G3+B3'],
      bass: ['E2:4 E2:4 G2:4 B2:4', 'E2:16', 'F2:4 F2:4 A2:4 C3:4', 'E2:16'],
      gtr: ['E2p:4 E2p:4 G2p:4 B2p:4', 'E2p:16', 'F2p:4 F2p:4 A2p:4 C3p:4', 'E2p:16'],
    },
    lose: {
      inst: 'bell', bell: ['B5:8 G5:8', 'F5:8 C5:8', 'E5:8 B4:8', 'E5:16'],
      chords: ['E3+G3+B3', 'F3+A3+C4', 'D3+F3+A3', 'E3+G#3+B3'], roots: ['E2', 'F2', 'D2', 'E2'],
    },
    drums: 'rock',
  }),
);

const EURODANCE = withScenes(
  {
    id: 'eurodance', nameKey: 'defenceMusicEurodance', bpm: 124, swing: 0, vol: 0.9,
    layers: [
      { inst: 'strings', bars: pads(EU_CH), gain: 0.5 },
      { inst: 'bell', to: 0, bars: calmArp(EU_ARP), gain: 0.5, pan: 0.2 },
      { inst: 'epiano', bars: EU_CH.map((c) => `${c}:1 .:2 ${c}:1 .:2 ${c}:1 .:1 ${c}:1 .:2 ${c}:1 .:2 ${c}:1 .:1`), gain: 0.7, pan: -0.2 },
      { inst: 'bass', from: 1, bars: EU_RT.map((r, i) => `${r}:2 ${r}:2 ${EU_OC[i]}:2 ${r}:2 ${r}:2 ${r}:2 ${EU_OC[i]}:2 ${r}:2`), gain: 0.95 },
      { inst: 'lead', from: 1, bars: EU_LEAD, drive: 2, gain: 0.8, pan: 0.1 },
      { inst: 'kick', from: 1, bars: ['x...x...x...x...'] },
      { inst: 'snare', from: 1, bars: ['....x.......x...'], gain: 0.9 },
      { inst: 'hat', from: 1, bars: ['x.x.x.x.x.x.x.x.'] },
      { inst: 'tom', from: 1, bars: ['................', '................', '................', '..........x.x.xx'], gain: 0.8 },
      { inst: 'strings', from: 2, bars: EU_CH.map((c) => `${c}!:2 .:2 ${c}:2 .:2 ${c}:2 .:2 ${c}:2 .:2`), gain: 0.6 },
      { inst: 'bell', from: 2, bars: EU_LEAD.map((b) => transpose(b, 12)), gain: 0.45, pan: 0.25 },
      { inst: 'snare', from: 2, bars: ['....x...x...xxxx'], gain: 0.7 },
      { inst: 'crash', from: 2, bars: crashEvery4(16) },
    ],
  },
  scenes({
    pad: 'strings', bassInst: 'bass', arpInst: 'bell',
    chords: EU_CH.slice(0, 4), arp: EU_ARP.slice(0, 4), roots: EU_RT.slice(0, 4),
    reward: { inst: 'epiano', bars: ['A5:2 D6:2 F6:4 A6:8', 'Bb5:2 D6:2 F6:4 Bb6:8', 'A5:2 C6:2 F6:4 A6:8', 'G5:2 C6:2 E6:4 G6:8'] },
    win: {
      inst: 'lead',
      lead: ['A5:4 D6:4 F6:4 A6:4', 'Bb6:4 A6:4 F6:8', 'G6:4 A6:4 C7:4 A6:4', 'D7:16'],
      chords: ['D4+F4+A4', 'Bb3+D4+F4', 'A3+C4+F4', 'D4+F4+A4'],
      bass: ['D3:4 D3:4 F3:4 A3:4', 'Bb2:16', 'F2:4 F2:4 A2:4 C3:4', 'D3:16'],
    },
    lose: {
      inst: 'bell', bell: ['A6:8 F6:8', 'F6:8 D6:8', 'D6:8 Bb5:8', 'A5:16'],
      chords: ['D4+F4+A4', 'Bb3+D4+F4', 'G3+Bb3+D4', 'A3+C#4+E4'], roots: ['D3', 'Bb2', 'G2', 'A2'],
    },
    drums: 'rock',
  }),
);


// Синти-поп: си минор, 168, быстрое арпеджио в мелодии и ровный бас.
const SP_CH = ['B3+D4+F#4', 'G3+B3+D4', 'D4+F#4+A4', 'A3+C#4+E4', 'B3+D4+F#4', 'G3+B3+D4', 'A3+C#4+E4', 'D4+F#4+A4'];
const SP_RT = ['B2', 'G2', 'D3', 'A2', 'B2', 'G2', 'A2', 'D3'];
const SP_ARP: [string, string, string][] = [
  ['B4', 'D5', 'F#5'], ['G4', 'B4', 'D5'], ['D5', 'F#5', 'A5'], ['A4', 'C#5', 'E5'],
  ['B4', 'D5', 'F#5'], ['G4', 'B4', 'D5'], ['A4', 'C#5', 'E5'], ['D5', 'F#5', 'A5'],
];
const SP_LEAD = [
  'F#5:2 B5:2 D6:2 B5:2 F#5:2 B5:2 D6:4',
  'D5:2 G5:2 B5:2 G5:2 D5:2 G5:2 B5:4',
  'F#5:2 A5:2 D6:2 A5:2 F#5:2 A5:2 D6:4',
  'E5:2 A5:2 C#6:2 A5:2 E5:2 C#6:2 E6:4',
  'B5:2 D6:2 F#6:2 D6:2 B5:2 D6:2 F#6:4',
  'B5:2 D6:2 G6:2 D6:2 B5:2 G5:2 B5:4',
  'C#6:2 E6:2 A6:2 E6:2 C#6:2 E6:2 A6:4',
  'D6:6 A5:2 F#5:4 A5:4',
];

// Кинематографичный пульс: ля минор, 112, долгие ноты и там-там.
const CN_CH = ['A2+E3+A3+C4', 'A2+E3+A3+C4', 'F2+C3+F3+A3', 'F2+C3+F3+A3', 'C3+G3+C4+E4', 'G2+D3+G3+B3', 'A2+E3+A3+C4', 'E2+B2+E3+G#3'];
const CN_RT = ['A2', 'A2', 'F2', 'F2', 'C3', 'G2', 'A2', 'E2'];
const CN_LEAD = [
  'E5:8 A5:4 C6:4', 'B5:8 A5:8', 'A5:8 C6:4 F6:4', 'E6:8 C6:8',
  'G5:8 C6:4 E6:4', 'D6:8 B5:4 G5:4', 'A5:6 C6:2 E6:8', 'G#5:8 B5:4 E6:4',
];

const SYNTHPOP = withScenes(
  {
    id: 'synthpop', nameKey: 'defenceMusicSynthpop', bpm: 168, swing: 0, vol: 0.9,
    layers: [
      { inst: 'strings', bars: pads(SP_CH), gain: 0.6 },
      { inst: 'bell', to: 0, bars: calmArp(SP_ARP), gain: 0.5, pan: 0.2 },
      { inst: 'bass', from: 1, bars: SP_RT.map((r) => `${r}:2 ${r}:2 ${r}:2 ${r}:1 ${r}:1 ${r}:2 ${r}:2 ${r}:2 ${r}:2`), gain: 0.9 },
      { inst: 'lead', from: 1, bars: SP_LEAD, drive: 2, gain: 0.8, pan: 0.1 },
      { inst: 'epiano', from: 1, bars: SP_ARP.map(([a, b, c]) => arpFast(a, b, c)), gain: 0.45, pan: -0.25 },
      { inst: 'kick', from: 1, bars: ['x.....x.x.....x.', 'x.....x.x.x...x.'] },
      { inst: 'snare', from: 1, bars: ['....x.......x...'] },
      { inst: 'hat', from: 1, bars: ['x.x.x.x.x.x.x.x.'] },
      { inst: 'dgtr', from: 2, bars: SP_RT.map((r) => `${r}pm:2 ${r}pm:2 ${r}pm:2 ${r}pm:2 ${r}pm:2 ${r}pm:2 ${r}p!:2 ${r}pm:2`), double: true, drive: 6, gain: 0.6 },
      { inst: 'lead', from: 2, bars: SP_LEAD.map((b) => transpose(b, 12)), drive: 2, gain: 0.35, pan: -0.2 },
      { inst: 'crash', from: 2, bars: crashEvery4(16) },
    ],
  },
  scenes({
    pad: 'strings', bassInst: 'bass', arpInst: 'epiano',
    chords: ['B3+D4+F#4', 'G3+B3+D4', 'D4+F#4+A4', 'A3+C#4+E4'],
    arp: [['B3', 'D4', 'F#4'], ['G3', 'B3', 'D4'], ['D4', 'F#4', 'A4'], ['A3', 'C#4', 'E4']], roots: ['B2', 'G2', 'D3', 'A2'],
    reward: { inst: 'bell', bars: ['F#5:2 B5:2 D6:4 F#6:8', 'G5:2 B5:2 D6:4 G6:8', 'F#5:2 A5:2 D6:4 F#6:8', 'E5:2 A5:2 C#6:4 E6:8'] },
    win: {
      inst: 'lead',
      lead: ['F#5:2 B5:2 D6:2 F#6:2 D6:2 B5:2 F#5:4', 'G5:2 B5:2 D6:2 G6:2 F#6:2 D6:2 B5:4', 'F#5:2 A5:2 D6:2 F#6:2 A6:2 F#6:2 D6:4', 'D6:16'],
      chords: ['B3+D4+F#4', 'G3+B3+D4', 'A3+C#4+E4', 'D4+F#4+A4'],
      bass: ['B2:4 B2:4 D3:4 F#3:4', 'G2:4 G2:4 B2:4 D3:4', 'A2:4 A2:4 C#3:4 E3:4', 'D3:16'],
      gtr: ['B2p:16', 'G2p:16', 'A2p:16', 'D3p:16'],
    },
    lose: {
      inst: 'bell', bell: ['F#6:8 D6:8', 'D6:8 B5:8', 'B5:8 G5:8', 'A5:16'],
      chords: ['B3+D4+F#4', 'G3+B3+D4', 'E3+G3+B3', 'F#3+A#3+C#4'], roots: ['B2', 'G2', 'E3', 'F#2'],
    },
    drums: 'rock',
  }),
);

const CINEMATIC = withScenes(
  {
    id: 'cinematic', nameKey: 'defenceMusicCinematic', bpm: 112, swing: 0, vol: 0.9,
    layers: [
      { inst: 'strings', bars: pads(CN_CH), gain: 0.8 },
      { inst: 'bell', to: 0, bars: CN_RT.map((r) => `${transpose(r, 24)}:4 .:12`), gain: 0.55, pan: 0.2 },
      { inst: 'bass', from: 1, bars: CN_RT.map((r) => `${r}!:2 ${r}:2 ${r}:2 ${r}:2 ${r}!:2 ${r}:2 ${r}:2 ${r}:2`), gain: 0.9 },
      { inst: 'tom', from: 1, bars: ['x..x..x.x..x..x.', 'o..x..x.o..x..xx'], gain: 0.9 },
      { inst: 'kick', from: 1, bars: ['x.......x.......'] },
      { inst: 'lead', from: 1, bars: CN_LEAD, drive: 3, gain: 0.7, pan: 0.1 },
      { inst: 'dgtr', from: 2, bars: CN_RT.map((r) => `${r}pm:2 ${r}pm:2 ${r}pm:2 ${r}pm:2 ${r}pm:2 ${r}pm:2 ${r}pm:2 ${r}p!:2`), double: true, drive: 10, gain: 0.6 },
      { inst: 'snare', from: 2, bars: ['....x.......x...'] },
      { inst: 'hat', from: 2, bars: ['x.x.x.x.x.x.x.x.'], gain: 0.6 },
      { inst: 'crash', from: 2, bars: crashEvery4(16) },
    ],
  },
  scenes({
    pad: 'strings', bassInst: 'bass', arpInst: 'bell',
    chords: ['A2+E3+A3+C4', 'F2+C3+F3+A3', 'C3+G3+C4+E4', 'G2+D3+G3+B3'],
    arp: [['A3', 'C4', 'E4'], ['F3', 'A3', 'C4'], ['C4', 'E4', 'G4'], ['G3', 'B3', 'D4']], roots: ['A2', 'F2', 'C3', 'G2'],
    reward: { inst: 'epiano', bars: ['E5:4 A5:4 C6:8', 'F5:4 A5:4 C6:8', 'G5:4 C6:4 E6:8', 'G5:4 B5:4 D6:8'] },
    win: {
      inst: 'lead',
      lead: ['A5:4 C6:4 E6:8', 'F6:4 E6:4 C6:8', 'G6:4 E6:4 C6:4 E6:4', 'A6:16'],
      chords: ['A2+E3+A3+C4', 'F2+C3+F3+A3', 'C3+G3+C4+E4', 'A2+E3+A3+C4'],
      bass: ['A2:8 E3:8', 'F2:8 C3:8', 'C3:8 G3:8', 'A2:16'],
      gtr: ['A2p:16', 'F2p:16', 'C3p:16', 'A2p:16'],
    },
    lose: {
      inst: 'bell', bell: ['E6:8 C6:8', 'C6:8 A5:8', 'A5:8 F5:8', 'E5:16'],
      chords: ['A2+E3+A3+C4', 'F2+C3+F3+A3', 'D3+A3+D4+F4', 'E2+B2+E3+G#3'], roots: ['A2', 'F2', 'D3', 'E2'],
    },
    drums: 'rock',
  }),
);


// Приключенческий фолк: соль мажор, 126, тройной шаффл, длинные мелодии с точками.
const AD_CH = ['G3+B3+D4', 'E3+G3+B3', 'C3+E3+G3', 'D3+F#3+A3', 'G3+B3+D4', 'B2+D3+F#3', 'C3+E3+G3', 'D3+F#3+A3'];
const AD_RT = ['G2', 'E2', 'C3', 'D3', 'G2', 'B2', 'C3', 'D3'];
const AD_FI = ['D3', 'B2', 'G2', 'A2', 'D3', 'F#3', 'G2', 'A2'];
const AD_ARP: [string, string, string][] = [
  ['G3', 'B3', 'D4'], ['E3', 'G3', 'B3'], ['C4', 'E4', 'G4'], ['D4', 'F#4', 'A4'],
  ['G3', 'B3', 'D4'], ['B3', 'D4', 'F#4'], ['C4', 'E4', 'G4'], ['D4', 'F#4', 'A4'],
];
const AD_LEAD = [
  'D5:4 G5:6 B5:2 D6:4', 'E6:6 D6:2 B5:4 G5:4', 'E5:4 G5:6 C6:2 E6:4', 'D6:6 C#6:2 A5:4 F#5:4',
  'B5:4 D6:6 G6:2 B6:4', 'A6:6 F#6:2 D6:4 B5:4', 'C6:4 E6:6 G6:2 E6:4', 'F#6:6 E6:2 D6:4 .:4',
];

// Готический орган: ре минор, 152, бегущие шестнадцатые на органе.
const GO_CH = ['D3+F3+A3', 'D3+F3+A3', 'Bb2+D3+F3', 'A2+C#3+E3', 'D3+F3+A3', 'G2+Bb2+D3', 'A2+C#3+E3', 'D3+F3+A3'];
const GO_RT = ['D3', 'D3', 'Bb2', 'A2', 'D3', 'G2', 'A2', 'D3'];
const GO_RUN = [
  'D5 F5 A5 F5 D5 F5 A5 D6 C6 A5 F5 A5 C6 A5 F5 D5',
  'D5 F5 A5 F5 D5 F5 A5 D6 E6 D6 C6 A5 F5 A5 D6 .',
  'Bb4 D5 F5 D5 Bb4 D5 F5 Bb5 A5 F5 D5 F5 A5 F5 D5 Bb4',
  'A4 C#5 E5 C#5 A4 C#5 E5 A5 G5 E5 C#5 E5 G5 E5 C#5 A4',
  'F5 A5 D6 A5 F5 A5 D6 F6 E6 D6 A5 D6 E6 D6 A5 F5',
  'G5 Bb5 D6 Bb5 G5 Bb5 D6 G6 F6 D6 Bb5 D6 F6 D6 Bb5 G5',
  'A5 C#6 E6 C#6 A5 C#6 E6 A6 G6 E6 C#6 E6 G6 E6 C#6 A5',
  'D6:2 A5:2 F5:2 A5:2 D6:8',
];
const GO_LEAD = ['A5:8 D6:8', 'E6:4 D6:4 C6:8', 'D6:8 F6:8', 'E6:12 C#6:4', 'F6:8 A6:8', 'G6:4 F6:4 D6:8', 'E6:8 A6:8', 'D6:16'];

// Шпионский джаз: ля минор, 144, шаффл, бас шагами.
const SJ_CH = ['A2+C3+E3+G3', 'A2+C3+E3+G3', 'D3+F3+A3+C4', 'E3+G#3+B3+D4', 'A2+C3+E3+G3', 'F3+A3+C4+Eb4', 'D3+F3+A3+C4', 'E3+G#3+B3+D4'];
const SJ_WALK = [
  'A2:4 C3:4 E3:4 G#2:4', 'A2:4 E3:4 C3:4 B2:4', 'D3:4 F3:4 A3:4 D#3:4', 'E3:4 G#3:4 B3:4 Bb2:4',
  'A2:4 C3:4 E3:4 G#2:4', 'F2:4 A2:4 C3:4 E3:4', 'D3:4 F3:4 A3:4 C#3:4', 'E3:4 G#3:4 B3:4 D3:4',
];
const SJ_LEAD = [
  'A5:2 C6:2 E6:2 G6:2 F#6:2 E6:2 C6:4', 'A5:6 .:2 E6:2 D6:2 C6:2 .:2',
  'D6:2 F6:2 A6:2 G6:2 F6:2 E6:2 D6:4', 'E6:4 G#6:2 B6:2 D7:4 .:4',
  'C6:2 E6:2 A6:2 G#6:2 A6:2 E6:2 C6:4', 'A5:2 C6:2 Eb6:2 F6:2 Eb6:2 C6:2 A5:4',
  'F6:2 A6:2 D7:2 C7:2 A6:2 F6:2 D6:4', 'B5:2 D6:2 G#5:2 B5:4 E6:6',
];

// Панк-рок: ми мажор, 188, ровные восьмые и крик-припев.
const PK_CH = ['E3+B3+E4', 'A2+E3+A3', 'B2+F#3+B3', 'A2+E3+A3', 'E3+B3+E4', 'A2+E3+A3', 'B2+F#3+B3', 'B2+F#3+B3'];
const PK_RT = ['E2', 'A2', 'B2', 'A2', 'E2', 'A2', 'B2', 'B2'];
const PK_LEAD = [
  'B5:2 B5:2 B5:2 E6:2 B5:4 G#5:4', 'A5:2 A5:2 A5:2 C#6:2 A5:4 E5:4',
  'B5:2 B5:2 B5:2 D#6:2 B5:4 F#5:4', 'E6:4 C#6:4 A5:8',
  'B5:2 B5:2 E6:2 G#6:2 E6:4 B5:4', 'C#6:2 C#6:2 E6:2 A6:2 E6:4 C#6:4',
  'D#6:2 D#6:2 F#6:2 B6:2 F#6:4 D#6:4', 'F#6:8 B5:4 .:4',
];

// Биг-бит: фа минор, 128, ломаный бит и кислотная линия баса.
const acid = (r: string, o: string, t: string, te: string, f: string) =>
  `${r}:1 ${r}:1 .:1 ${o}:1 ${r}:1 .:1 ${t}:1 ${r}:1 .:1 ${o}:1 ${r}:1 ${te}:1 ${r}:1 .:1 ${f}:1 .:1`;
const BB_ACID = [
  acid('F2', 'F3', 'Ab2', 'Eb3', 'C3'), acid('F2', 'F3', 'Ab2', 'Eb3', 'C3'),
  acid('Db2', 'Db3', 'F2', 'C3', 'Ab2'), acid('Db2', 'Db3', 'F2', 'C3', 'Ab2'),
  acid('F2', 'F3', 'Ab2', 'Eb3', 'C3'), acid('F2', 'F3', 'Ab2', 'Eb3', 'C3'),
  acid('Eb2', 'Eb3', 'G2', 'D3', 'Bb2'), acid('C3', 'C4', 'E3', 'Bb3', 'G3'),
];
const BB_CH = ['F3+Ab3+C4', 'F3+Ab3+C4', 'Db3+F3+Ab3', 'Db3+F3+Ab3', 'F3+Ab3+C4', 'F3+Ab3+C4', 'Eb3+G3+Bb3', 'C3+E3+G3'];
const BB_RT = ['F2', 'F2', 'Db2', 'Db2', 'F2', 'F2', 'Eb2', 'C3'];
const BB_SIREN = [
  'C6:4 Ab5:4 C6:4 Ab5:4', 'C6:4 Ab5:4 C6:4 Eb6:4', 'Db6:4 Ab5:4 Db6:4 Ab5:4', 'F6:8 Db6:8',
  'C6:4 Ab5:4 C6:4 Ab5:4', 'C6:4 Ab5:4 F6:4 Eb6:4', 'Bb5:4 G5:4 Bb5:4 G5:4', 'C6:4 E6:4 G6:8',
];

const ADVENTURE = withScenes(
  {
    id: 'adventure', nameKey: 'defenceMusicAdventure', bpm: 126, swing: 0.55, vol: 0.9,
    layers: [
      { inst: 'strings', bars: pads(AD_CH), gain: 0.5 },
      { inst: 'cgtr', to: 0, bars: AD_ARP.map(([a, b, c]) => arp3(a, b, c)), pan: -0.2 },
      { inst: 'cgtr', from: 1, bars: AD_CH.map((c) => `${c}!:4 ${c}~:2 ${c}:2 ${c}!:4 ${c}~:2 ${c}:2`), pan: -0.25 },
      { inst: 'bass', from: 1, bars: AD_RT.map((r, i) => `${r}:4 ${AD_FI[i]}:4 ${r}:2 ${AD_FI[i]}:2 ${transpose(r, 12)}:4`), gain: 0.9 },
      { inst: 'lead', from: 1, bars: AD_LEAD, gain: 0.75, pan: 0.15 },
      { inst: 'kick', from: 1, bars: ['x.......x.......'], gain: 0.8 },
      { inst: 'tom', from: 1, bars: ['x.....x.x.x.....', 'x.....x.x.x...x.'], gain: 0.8 },
      { inst: 'hat', from: 1, bars: ['~.~.~.~.~.~.~.~.'] },
      { inst: 'snare', from: 2, bars: ['....x.......x...'] },
      { inst: 'dgtr', from: 2, bars: AD_RT.map((r) => `${r}p!:4 ${r}pm:2 ${r}pm:2 ${r}p!:4 ${r}pm:2 ${r}pm:2`), double: true, drive: 5, gain: 0.55 },
      { inst: 'crash', from: 2, bars: crashEvery4(16) },
    ],
  },
  scenes({
    pad: 'strings', bassInst: 'bass', arpInst: 'cgtr',
    chords: AD_CH.slice(0, 4), arp: AD_ARP.slice(0, 4), roots: ['G2', 'E2', 'C3', 'D3'],
    reward: { inst: 'epiano', bars: ['D5:2 G5:2 B5:4 D6:8', 'E5:2 G5:2 B5:4 E6:8', 'E5:2 G5:2 C6:4 E6:8', 'F#5:2 A5:2 D6:4 F#6:8'] },
    win: {
      inst: 'lead',
      lead: ['G5:4 B5:4 D6:4 G6:4', 'E6:4 D6:4 B5:8', 'C6:4 E6:4 G6:4 E6:4', 'G6:16'],
      chords: ['G3+B3+D4', 'E3+G3+B3', 'C3+E3+G3', 'G3+B3+D4'],
      bass: ['G2:4 G2:4 B2:4 D3:4', 'E2:16', 'C3:4 C3:4 E3:4 G3:4', 'G2:16'],
    },
    lose: {
      inst: 'bell', bell: ['D6:8 B5:8', 'B5:8 G5:8', 'G5:8 E5:8', 'D5:16'],
      chords: ['G3+B3+D4', 'E3+G3+B3', 'A2+C3+E3', 'D3+F#3+A3'], roots: ['G2', 'E2', 'A2', 'D3'],
    },
    drums: 'soft',
  }),
);

const GOTHICORGAN = withScenes(
  {
    id: 'gothicorgan', nameKey: 'defenceMusicGothicorgan', bpm: 152, swing: 0, vol: 0.9,
    layers: [
      { inst: 'strings', bars: pads(GO_CH), gain: 0.55 },
      { inst: 'organ', bars: GO_RUN, gain: 0.6 },
      { inst: 'bass', from: 1, bars: GO_RT.map((r) => `${r}:2 ${r}:2 ${r}:2 ${r}:2 ${r}:2 ${r}:2 ${r}:2 ${r}:2`), gain: 0.9 },
      { inst: 'lead', from: 1, bars: GO_LEAD, drive: 5, gain: 0.7, pan: 0.15 },
      { inst: 'kick', from: 1, bars: ['x..x..x...x.x...'] },
      { inst: 'snare', from: 1, bars: ['....x.......x...'] },
      { inst: 'hat', from: 1, bars: ['x.x.x.x.x.x.x.x.'] },
      { inst: 'dgtr', from: 2, bars: GO_RT.map((r) => `${r}pm:2 ${r}pm:2 ${r}pm:2 ${r}pm:2 ${r}pm:2 ${r}pm:2 ${r}p!:2 ${r}pm:2`), double: true, drive: 10, gain: 0.65 },
      { inst: 'crash', from: 2, bars: crashEvery4(16) },
    ],
  },
  scenes({
    pad: 'organ', bassInst: 'bass', arpInst: 'bell',
    chords: ['D3+F3+A3', 'Bb2+D3+F3', 'G2+Bb2+D3', 'A2+C#3+E3'],
    arp: [['D4', 'F4', 'A4'], ['Bb3', 'D4', 'F4'], ['G3', 'Bb3', 'D4'], ['A3', 'C#4', 'E4']], roots: ['D3', 'Bb2', 'G2', 'A2'],
    reward: { inst: 'bell', bars: ['A5:2 D6:2 F6:4 A6:8', 'Bb5:2 D6:2 F6:4 Bb6:8', 'G5:2 Bb5:2 D6:4 G6:8', 'A5:2 C#6:2 E6:4 A6:8'] },
    win: {
      inst: 'lead',
      lead: ['D6:4 F6:4 A6:4 D7:4', 'C7:4 Bb6:4 A6:8', 'Bb6:4 A6:4 G6:4 F6:4', 'D6:16'],
      chords: ['D3+F3+A3', 'Bb2+D3+F3', 'A2+C#3+E3', 'D3+F3+A3'],
      bass: ['D3:4 D3:4 F3:4 A3:4', 'Bb2:16', 'A2:8 E3:8', 'D3:16'],
      gtr: ['D3p:16', 'Bb2p:16', 'A2p:16', 'D3p:16'],
    },
    lose: {
      inst: 'bell', bell: ['A6:8 F6:8', 'F6:8 D6:8', 'D6:8 Bb5:8', 'A5:16'],
      chords: ['D3+F3+A3', 'Bb2+D3+F3', 'G2+Bb2+D3', 'A2+C#3+E3'], roots: ['D3', 'Bb2', 'G2', 'A2'],
    },
    drums: 'rock',
  }),
);

const SPYJAZZ = withScenes(
  {
    id: 'spyjazz', nameKey: 'defenceMusicSpyjazz', bpm: 144, swing: 0.6, vol: 0.9,
    layers: [
      { inst: 'strings', to: 0, bars: pads(SJ_CH), gain: 0.5 },
      { inst: 'bass', bars: SJ_WALK, gain: 0.9 },
      { inst: 'epiano', bars: SJ_CH.map((c) => `${c}:6 ${c}~:4 .:6`), gain: 0.55, pan: -0.2 },
      { inst: 'lead', from: 1, bars: SJ_LEAD, drive: 3, gain: 0.75, pan: 0.15 },
      { inst: 'hat', from: 1, bars: ['x...x.x.x...x.x.'], gain: 0.8 },
      { inst: 'kick', from: 1, bars: ['x...x...x...x...'], gain: 0.4 },
      { inst: 'snare', from: 1, bars: ['................', '..........~.....'], gain: 0.7 },
      { inst: 'strings', from: 2, bars: SJ_CH.map((c) => `${c}!:2 .:6 ${c}!:2 .:6`), gain: 0.7 },
      { inst: 'snare', from: 2, bars: ['....x.......x...'] },
      { inst: 'crash', from: 2, bars: crashEvery4(16) },
    ],
  },
  scenes({
    pad: 'strings', bassInst: 'bass', arpInst: 'bell',
    chords: ['A2+C3+E3+G3', 'D3+F3+A3+C4', 'E3+G#3+B3+D4', 'A2+C3+E3+G3'],
    arp: [['A3', 'E4', 'G4'], ['D4', 'A4', 'C5'], ['E4', 'B4', 'D5'], ['A3', 'E4', 'G4']], roots: ['A2', 'D3', 'E3', 'A2'],
    reward: { inst: 'bell', bars: ['E5:2 A5:2 C6:4 E6:8', 'F5:2 A5:2 D6:4 F6:8', 'G#5:2 B5:2 D6:4 G#6:8', 'E5:2 A5:2 C6:4 A6:8'] },
    win: {
      inst: 'lead',
      lead: ['A5:2 C6:2 E6:2 A6:2 G6:2 E6:2 C6:4', 'D6:2 F6:2 A6:2 D7:2 C7:2 A6:2 F6:4', 'E6:2 G#6:2 B6:2 D7:2 B6:2 G#6:2 E6:4', 'A6:16'],
      chords: ['A2+C3+E3+G3', 'D3+F3+A3+C4', 'E3+G#3+B3+D4', 'A2+C3+E3+G3'],
      bass: ['A2:4 C3:4 E3:4 G#2:4', 'D3:4 F3:4 A3:4 D#3:4', 'E3:4 G#3:4 B3:4 Bb2:4', 'A2:16'],
    },
    lose: {
      inst: 'bell', bell: ['E6:8 C6:8', 'C6:8 A5:8', 'A5:8 F5:8', 'G#5:16'],
      chords: ['A2+C3+E3+G3', 'F3+A3+C4+Eb4', 'D3+F3+A3+C4', 'E3+G#3+B3+D4'], roots: ['A2', 'F2', 'D3', 'E3'],
    },
    drums: 'soft',
  }),
);

const PUNK = withScenes(
  {
    id: 'punk', nameKey: 'defenceMusicPunk', bpm: 188, swing: 0, vol: 0.9,
    layers: [
      { inst: 'cgtr', to: 0, bars: PK_CH.map((c) => `${c}:4 ${c}~:4 ${c}:4 ${c}~:4`), pan: -0.2 },
      { inst: 'bass', to: 0, bars: PK_RT.map((r) => `${r}:8 ${r}:8`), gain: 0.7 },
      { inst: 'dgtr', from: 1, bars: PK_RT.map((r) => `${r}p!:2 ${r}p:2 ${r}p:2 ${r}p:2 ${r}p!:2 ${r}p:2 ${r}p:2 ${r}p:2`), double: true, drive: 8 },
      { inst: 'bass', from: 1, bars: PK_RT.map((r) => `${r}:2 ${r}:2 ${r}:2 ${r}:2 ${r}:2 ${r}:2 ${r}:2 ${r}:2`), gain: 0.95 },
      { inst: 'lead', from: 1, bars: PK_LEAD, drive: 6, gain: 0.75, pan: 0.15 },
      { inst: 'kick', from: 1, bars: ['x.....x.x.....x.'] },
      { inst: 'snare', from: 1, bars: ['....x.......x...'] },
      { inst: 'hat', from: 1, bars: ['x.x.x.x.x.x.x.x.'] },
      { inst: 'kick', from: 2, bars: ['xxxxxxxxxxxxxxxx'], gain: 0.7 },
      { inst: 'crash', from: 2, bars: ['x.......x.......'] },
    ],
  },
  scenes({
    pad: 'strings', bassInst: 'bass', arpInst: 'cgtr',
    chords: ['E3+B3+E4', 'A2+E3+A3', 'B2+F#3+B3', 'A2+E3+A3'],
    arp: [['E3', 'B3', 'G#4'], ['A2', 'E3', 'C#4'], ['B2', 'F#3', 'D#4'], ['A2', 'E3', 'C#4']], roots: ['E2', 'A2', 'B2', 'A2'],
    reward: { inst: 'bell', bars: ['B5:2 E6:2 G#6:4 B6:8', 'A5:2 C#6:2 E6:4 A6:8', 'B5:2 D#6:2 F#6:4 B6:8', 'A5:2 C#6:2 E6:4 A6:8'] },
    win: {
      inst: 'lead',
      lead: ['E5:4 G#5:4 B5:4 E6:4', 'A5:4 C#6:4 E6:4 A6:4', 'B5:4 D#6:4 F#6:4 B6:4', 'E6:16'],
      chords: ['E3+B3+E4', 'A2+E3+A3', 'B2+F#3+B3', 'E3+B3+E4'],
      bass: ['E2:4 E2:4 G#2:4 B2:4', 'A2:16', 'B2:16', 'E2:16'],
      gtr: ['E2p:4 E2p:4 G#2p:4 B2p:4', 'A2p:16', 'B2p:16', 'E2p:16'],
    },
    lose: {
      inst: 'bell', bell: ['B5:8 G#5:8', 'A5:8 E5:8', 'F#5:8 D#5:8', 'E5:16'],
      chords: ['E3+B3+E4', 'A2+E3+A3', 'C#3+G#3+C#4', 'B2+F#3+B3'], roots: ['E2', 'A2', 'C#3', 'B2'],
    },
    drums: 'rock',
  }),
);

const BIGBEAT = withScenes(
  {
    id: 'bigbeat', nameKey: 'defenceMusicBigbeat', bpm: 128, swing: 0, vol: 0.9,
    layers: [
      { inst: 'strings', bars: pads(BB_CH), gain: 0.6 },
      { inst: 'bell', to: 0, bars: calmArp(BB_CH.map((c) => { const [a, b, d] = c.split('+'); return [transpose(a, 12), transpose(b, 12), transpose(d, 12)] as [string, string, string]; })), gain: 0.5, pan: 0.2 },
      { inst: 'lead', from: 1, bars: BB_ACID, drive: 12, gain: 0.7 },
      { inst: 'bass', from: 1, bars: BB_RT.map((r) => `${r}:6 .:2 ${r}:4 .:4`), gain: 0.9 },
      { inst: 'epiano', from: 1, bars: BB_CH.map((c) => `${c}:1 .:2 ${c}:1 .:4 ${c}:1 .:3 ${c}:2 .:2`), gain: 0.5, pan: -0.2 },
      { inst: 'kick', from: 1, bars: ['x.....x...x.....', 'x.....x.x.......'] },
      { inst: 'snare', from: 1, bars: ['....x.......x...', '....x..~...~x..x'] },
      { inst: 'hat', from: 1, bars: ['x.xxx.x.x.xxx.x.', 'x.x.x.x.x.x.x.xo'] },
      { inst: 'tom', from: 1, bars: ['................', '................', '................', '............x.xx'], gain: 0.8 },
      { inst: 'lead', from: 2, bars: BB_SIREN, drive: 4, gain: 0.5, pan: 0.25 },
      { inst: 'crash', from: 2, bars: crashEvery4(16) },
    ],
  },
  scenes({
    pad: 'strings', bassInst: 'bass', arpInst: 'bell',
    chords: ['F3+Ab3+C4', 'F3+Ab3+C4', 'Db3+F3+Ab3', 'C3+E3+G3'],
    arp: [['F4', 'Ab4', 'C5'], ['F4', 'Ab4', 'C5'], ['Db4', 'F4', 'Ab4'], ['C4', 'E4', 'G4']], roots: ['F2', 'F2', 'Db2', 'C3'],
    reward: { inst: 'epiano', bars: ['C5:2 F5:2 Ab5:4 C6:8', 'Ab5:2 C6:2 F6:4 Ab6:8', 'Ab5:2 Db6:2 F6:4 Ab6:8', 'G5:2 C6:2 E6:4 G6:8'] },
    win: {
      inst: 'lead',
      lead: ['F5:4 Ab5:4 C6:4 F6:4', 'Eb6:4 C6:4 Ab5:8', 'Db6:4 F6:4 Ab6:4 F6:4', 'F6:16'],
      chords: ['F3+Ab3+C4', 'F3+Ab3+C4', 'Db3+F3+Ab3', 'F3+Ab3+C4'],
      bass: ['F2:4 F2:4 Ab2:4 C3:4', 'F2:16', 'Db2:4 Db2:4 F2:4 Ab2:4', 'F2:16'],
      gtr: ['F2p:16', 'F2p:16', 'Db2p:16', 'F2p:16'],
    },
    lose: {
      inst: 'bell', bell: ['C6:8 Ab5:8', 'Ab5:8 F5:8', 'F5:8 Db5:8', 'C5:16'],
      chords: ['F3+Ab3+C4', 'Db3+F3+Ab3', 'Bb2+Db3+F3', 'C3+E3+G3'], roots: ['F2', 'Db2', 'Bb2', 'C3'],
    },
    drums: 'rock',
  }),
);


// ───────────── Три мелодии в духе Brotato: бас вперёд, без писка ─────────────
// Что общего: низкий бас (сам бас и «рычащий» слой октавой выше), плотная бочка,
// мелодия держится в средней области (до ля пятой октавы), короткий рифф вместо
// напева, высоких колокольчиков и тонких звуков нет; бой строится слоями.

/** Рычащий слой: те же ноты баса октавой выше с перегрузом. */
const growl = (bars: string[]) => bars.map((b) => transpose(b, 12));

// Электро-рок: ре минор, 140, катящийся бас.
const ER_CH = ['D3+F3+A3', 'D3+F3+A3', 'Bb2+D3+F3', 'C3+E3+G3', 'D3+F3+A3', 'D3+F3+A3', 'G2+Bb2+D3', 'A2+C#3+E3'];
const ER_RT = ['D2', 'D2', 'Bb2', 'C3', 'D2', 'D2', 'G2', 'A2'];
const ER_BASS = ER_RT.map((r) => { const o = transpose(r, 12); return `${r}:1 ${r}:1 ${o}:2 ${r}:1 ${r}:1 ${o}:2 ${r}:1 ${r}:1 ${o}:2 ${r}:1 ${r}:1 ${r}:2`; });
const ER_LEAD = [
  'A4:3 .:1 D5:2 F5:2 A5:4 G5:2 .:2', 'F5:3 .:1 E5:2 D5:2 A4:4 .:4',
  'Bb4:3 .:1 D5:2 F5:2 A5:4 F5:2 .:2', 'G5:3 .:1 E5:2 C5:2 G4:4 .:4',
  'A4:3 .:1 D5:2 F5:2 A5:4 C6:2 .:2', 'A5:3 .:1 G5:2 F5:2 D5:4 .:4',
  'Bb4:3 .:1 D5:2 G5:2 Bb5:4 A5:2 .:2', 'C#5:2 E5:2 A5:4 G5:2 E5:2 C#5:4',
];

// Тяжёлый хаф-тайм: до минор, 150, удар только на третью долю.
const HT_CH = ['C3+Eb3+G3', 'C3+Eb3+G3', 'Ab2+C3+Eb3', 'Bb2+D3+F3', 'C3+Eb3+G3', 'C3+Eb3+G3', 'F2+Ab2+C3', 'G2+B2+D3'];
const HT_RT = ['C2', 'C2', 'Ab2', 'Bb2', 'C2', 'C2', 'F2', 'G2'];
const HT_BASS = HT_RT.map((r) => `${r}:6 .:2 ${r}:2 .:2 ${r}:2 ${transpose(r, 12)}:2`);
const HT_LEAD = [
  'G4:6 .:2 C5:4 Eb5:4', 'D5:6 .:2 C5:4 G4:4', 'Ab4:6 .:2 C5:4 Eb5:4', 'D5:6 .:2 F5:4 D5:4',
  'G4:6 .:2 C5:4 Eb5:4', 'G5:6 .:2 Eb5:4 C5:4', 'Ab4:6 .:2 C5:4 F5:4', 'D5:4 G5:4 B5:4 D5:4',
];

// Индастриал-электро: соль минор, 132, толчки 3+3+2.
const IN_CH = ['G3+Bb3+D4', 'G3+Bb3+D4', 'Eb3+G3+Bb3', 'F3+A3+C4', 'G3+Bb3+D4', 'G3+Bb3+D4', 'C3+Eb3+G3', 'D3+F#3+A3'];
const IN_RT = ['G2', 'G2', 'Eb2', 'F2', 'G2', 'G2', 'C3', 'D3'];
const IN_BASS = IN_RT.map((r) => `${r}:3 ${r}:3 ${r}:2 ${r}:3 ${r}:3 ${r}:2`);
const IN_ARP: [string, string, string][] = [
  ['G3', 'Bb3', 'D4'], ['G3', 'Bb3', 'D4'], ['Eb3', 'G3', 'Bb3'], ['F3', 'A3', 'C4'],
  ['G3', 'Bb3', 'D4'], ['G3', 'Bb3', 'D4'], ['C3', 'Eb3', 'G3'], ['D3', 'F#3', 'A3'],
];
const IN_LEAD = [
  'D5:3 .:3 D5:2 F5:3 .:3 D5:2', 'G5:3 .:3 F5:2 D5:3 .:3 Bb4:2',
  'Eb5:3 .:3 Eb5:2 G5:3 .:3 Eb5:2', 'F5:3 .:3 F5:2 A5:3 .:3 C6:2',
  'D5:3 .:3 D5:2 F5:3 .:3 D5:2', 'G5:3 .:3 F5:2 D5:3 .:3 Bb4:2',
  'C5:3 .:3 Eb5:2 G5:3 .:3 Eb5:2', 'F#5:3 .:3 A5:2 D5:8',
];

const ELECTROROCK = withScenes(
  {
    id: 'electrorock', nameKey: 'defenceMusicElectrorock', bpm: 140, swing: 0, vol: 0.9,
    layers: [
      { inst: 'strings', bars: pads(ER_CH), gain: 0.65 },
      { inst: 'bass', to: 0, bars: ER_RT.map((r) => `${r}:8 .:8`), gain: 0.9 },
      { inst: 'epiano', to: 0, bars: ER_CH.map((c) => { const [a, b, d] = c.split('+'); return arp3(a, b, d); }), gain: 0.45, pan: -0.2 },
      { inst: 'bass', from: 1, bars: ER_BASS, gain: 1 },
      { inst: 'lead', from: 1, bars: growl(ER_BASS), drive: 10, gain: 0.5 },
      { inst: 'strings', from: 1, bars: ER_CH.map((c) => `${c}!:2 .:6 ${c}:2 .:6`), gain: 0.6, pan: -0.2 },
      { inst: 'lead', from: 1, bars: ER_LEAD, drive: 6, gain: 0.65, pan: 0.15 },
      { inst: 'kick', from: 1, bars: ['!...x...!...x...'] },
      { inst: 'snare', from: 1, bars: ['....!.......!...'] },
      { inst: 'hat', from: 1, bars: ['..x...x...x...x.'], gain: 0.5 },
      { inst: 'tom', from: 1, bars: ['................', '................', '................', '............x.xx'], gain: 0.8 },
      { inst: 'dgtr', from: 2, bars: growl(ER_BASS).map((b) => b.replace(/(\d):/g, '$1pm:')), double: true, drive: 11, gain: 0.65 },
      { inst: 'crash', from: 2, bars: crashEvery4(16) },
    ],
  },
  scenes({
    pad: 'strings', bassInst: 'bass', arpInst: 'epiano',
    chords: ['D3+F3+A3', 'D3+F3+A3', 'Bb2+D3+F3', 'C3+E3+G3'],
    arp: [['D3', 'A3', 'F4'], ['D3', 'A3', 'F4'], ['Bb2', 'F3', 'D4'], ['C3', 'G3', 'E4']], roots: ['D2', 'D2', 'Bb2', 'C3'],
    reward: { inst: 'epiano', bars: ['A4:2 D5:2 F5:4 A5:8', 'A4:2 D5:2 F5:4 D5:8', 'Bb4:2 D5:2 F5:4 Bb5:8', 'G4:2 C5:2 E5:4 G5:8'] },
    win: {
      inst: 'lead',
      lead: ['D5:4 F5:4 A5:4 D6:4', 'C6:4 A5:4 F5:8', 'Bb4:4 D5:4 F5:4 G5:4', 'D5:16'],
      chords: ['D3+F3+A3', 'D3+F3+A3', 'Bb2+D3+F3', 'D3+F3+A3'],
      bass: ['D2:4 D2:4 F2:4 A2:4', 'D2:16', 'Bb2:4 Bb2:4 D3:4 F3:4', 'D2:16'],
      gtr: ['D3p:16', 'D3p:16', 'Bb2p:16', 'D3p:16'],
    },
    lose: {
      inst: 'epiano', bell: ['A4:8 F4:8', 'F4:8 D4:8', 'D4:8 Bb3:8', 'A3:16'],
      chords: ['D3+F3+A3', 'Bb2+D3+F3', 'G2+Bb2+D3', 'A2+C#3+E3'], roots: ['D2', 'Bb2', 'G2', 'A2'],
    },
    drums: 'rock',
  }),
);

const HALFTIME = withScenes(
  {
    id: 'halftime', nameKey: 'defenceMusicHalftime', bpm: 150, swing: 0, vol: 0.9,
    layers: [
      { inst: 'strings', bars: pads(HT_CH), gain: 0.7 },
      { inst: 'bass', to: 0, bars: HT_RT.map((r) => `${r}:12 .:4`), gain: 0.9 },
      { inst: 'epiano', to: 0, bars: HT_CH.map((c) => { const [a, b, d] = c.split('+'); return arp3(a, b, d); }), gain: 0.45, pan: -0.2 },
      { inst: 'bass', from: 1, bars: HT_BASS, gain: 1 },
      { inst: 'lead', from: 1, bars: growl(HT_BASS), drive: 12, gain: 0.5 },
      { inst: 'lead', from: 1, bars: HT_LEAD, drive: 8, gain: 0.6, pan: 0.15 },
      { inst: 'kick', from: 1, bars: ['!.........x.....', '!.........x..x..'] },
      { inst: 'snare', from: 1, bars: ['........!.......'] },
      { inst: 'hat', from: 1, bars: ['x.x.x.x.x.x.x.x.'], gain: 0.45 },
      { inst: 'tom', from: 1, bars: ['..............o.', '..............o.', '..............o.', '............xoxo'], gain: 0.8 },
      { inst: 'dgtr', from: 2, bars: growl(HT_BASS).map((b) => b.replace(/(\d):/g, '$1pm:')), double: true, drive: 11, gain: 0.65 },
      { inst: 'snare', from: 2, bars: ['....x...x...x...'], gain: 0.6 },
      { inst: 'crash', from: 2, bars: crashEvery4(16) },
    ],
  },
  scenes({
    pad: 'strings', bassInst: 'bass', arpInst: 'epiano',
    chords: ['C3+Eb3+G3', 'Ab2+C3+Eb3', 'Bb2+D3+F3', 'G2+B2+D3'],
    arp: [['C3', 'G3', 'Eb4'], ['Ab2', 'Eb3', 'C4'], ['Bb2', 'F3', 'D4'], ['G2', 'D3', 'B3']], roots: ['C2', 'Ab2', 'Bb2', 'G2'],
    reward: { inst: 'epiano', bars: ['G4:2 C5:2 Eb5:4 G5:8', 'Ab4:2 C5:2 Eb5:4 Ab5:8', 'Bb4:2 D5:2 F5:4 Bb5:8', 'G4:2 B4:2 D5:4 G5:8'] },
    win: {
      inst: 'lead',
      lead: ['C5:4 Eb5:4 G5:4 C6:4', 'Bb5:4 G5:4 Eb5:8', 'Ab4:4 C5:4 Eb5:4 Ab5:4', 'C5:16'],
      chords: ['C3+Eb3+G3', 'C3+Eb3+G3', 'Ab2+C3+Eb3', 'C3+Eb3+G3'],
      bass: ['C2:4 C2:4 Eb2:4 G2:4', 'C2:16', 'Ab2:4 Ab2:4 C3:4 Eb3:4', 'C2:16'],
      gtr: ['C3p:16', 'C3p:16', 'Ab2p:16', 'C3p:16'],
    },
    lose: {
      inst: 'epiano', bell: ['G4:8 Eb4:8', 'Eb4:8 C4:8', 'C4:8 Ab3:8', 'G3:16'],
      chords: ['C3+Eb3+G3', 'Ab2+C3+Eb3', 'F2+Ab2+C3', 'G2+B2+D3'], roots: ['C2', 'Ab2', 'F2', 'G2'],
    },
    drums: 'rock',
  }),
);

const INDUSTRIAL = withScenes(
  {
    id: 'industrial', nameKey: 'defenceMusicIndustrial', bpm: 132, swing: 0, vol: 0.9,
    layers: [
      { inst: 'strings', bars: pads(IN_CH), gain: 0.65 },
      { inst: 'bass', to: 0, bars: IN_RT.map((r) => `${r}:8 .:8`), gain: 0.9 },
      { inst: 'tom', to: 0, bars: ['x.......x.......'], gain: 0.5 },
      { inst: 'bass', from: 1, bars: IN_BASS, gain: 1 },
      { inst: 'lead', from: 1, bars: growl(IN_BASS), drive: 10, gain: 0.5 },
      { inst: 'lead', from: 1, bars: IN_ARP.map(([a, b, c]) => arpFast(a, b, c)), drive: 3, gain: 0.35, pan: -0.25 },
      { inst: 'lead', from: 1, bars: IN_LEAD, drive: 8, gain: 0.65, pan: 0.15 },
      { inst: 'kick', from: 1, bars: ['!..x..x.x..x..x.'] },
      { inst: 'snare', from: 1, bars: ['....!.......!...'] },
      { inst: 'hat', from: 1, bars: ['~x~x~x~x~x~x~x~x'], gain: 0.45 },
      { inst: 'dgtr', from: 2, bars: growl(IN_BASS).map((b) => b.replace(/(\d):/g, '$1pm:')), double: true, drive: 12, gain: 0.65 },
      { inst: 'tom', from: 2, bars: ['x..x..x.x..x..x.'], gain: 0.7 },
      { inst: 'crash', from: 2, bars: crashEvery4(16) },
    ],
  },
  scenes({
    pad: 'strings', bassInst: 'bass', arpInst: 'epiano',
    chords: ['G3+Bb3+D4', 'G3+Bb3+D4', 'Eb3+G3+Bb3', 'F3+A3+C4'],
    arp: [['G3', 'Bb3', 'D4'], ['G3', 'Bb3', 'D4'], ['Eb3', 'G3', 'Bb3'], ['F3', 'A3', 'C4']], roots: ['G2', 'G2', 'Eb2', 'F2'],
    reward: { inst: 'epiano', bars: ['D5:2 G5:2 Bb5:4 G5:8', 'D5:2 G5:2 Bb5:4 D5:8', 'Eb5:2 G5:2 Bb5:4 G5:8', 'F5:2 A5:2 C6:4 A5:8'] },
    win: {
      inst: 'lead',
      lead: ['G4:4 Bb4:4 D5:4 G5:4', 'F5:4 D5:4 Bb4:8', 'Eb5:4 G5:4 Bb5:4 G5:4', 'G5:16'],
      chords: ['G3+Bb3+D4', 'G3+Bb3+D4', 'Eb3+G3+Bb3', 'G3+Bb3+D4'],
      bass: ['G2:4 G2:4 Bb2:4 D3:4', 'G2:16', 'Eb2:4 Eb2:4 G2:4 Bb2:4', 'G2:16'],
      gtr: ['G2p:16', 'G2p:16', 'Eb3p:16', 'G2p:16'],
    },
    lose: {
      inst: 'epiano', bell: ['D5:8 Bb4:8', 'Bb4:8 G4:8', 'G4:8 Eb4:8', 'D4:16'],
      chords: ['G3+Bb3+D4', 'Eb3+G3+Bb3', 'C3+Eb3+G3', 'D3+F#3+A3'], roots: ['G2', 'Eb2', 'C3', 'D3'],
    },
    drums: 'rock',
  }),
);


// ───────────── Чиптюн и биг-бит: варианты ─────────────

// Чиптюн, бодрый: до мажор, 144, подпрыгивающий бас.
const BR_CH = ['C4+E4+G4', 'G3+B3+D4', 'A3+C4+E4', 'F3+A3+C4', 'C4+E4+G4', 'G3+B3+D4', 'F3+A3+C4', 'G3+B3+D4'];
const BR_RT = ['C3', 'G2', 'A2', 'F2', 'C3', 'G2', 'F2', 'G2'];
const BR_OC = ['C4', 'G3', 'A3', 'F3', 'C4', 'G3', 'F3', 'G3'];
const BR_FI = ['G3', 'D3', 'E3', 'C3', 'G3', 'D3', 'C3', 'D3'];
const BR_ARP: [string, string, string][] = [
  ['C5', 'E5', 'G5'], ['B4', 'D5', 'G5'], ['C5', 'E5', 'A5'], ['C5', 'F5', 'A5'],
  ['C5', 'E5', 'G5'], ['B4', 'D5', 'G5'], ['C5', 'F5', 'A5'], ['B4', 'D5', 'G5'],
];
const BR_LEAD = [
  'E6:2 G6:2 .:2 E6:2 C6:2 .:2 D6:2 E6:2', 'D6:2 B5:2 .:2 D6:2 G5:4 .:4',
  'C6:2 E6:2 .:2 C6:2 A5:2 .:2 C6:2 E6:2', 'F6:2 A6:2 .:2 F6:2 C6:4 .:4',
  'G6:2 E6:2 C6:2 E6:2 G6:4 E6:4', 'D6:2 G6:2 B6:2 G6:2 D6:4 .:4',
  'A5:2 C6:2 F6:2 C6:2 A5:2 C6:2 F6:2 A6:2', 'G6:2 F6:2 D6:2 B5:2 G5:2 B5:2 D6:4',
];

// Чиптюн, боевой: ля минор, 168, быстрые арпеджио и прыгающий бас.
const CF_CH = ['A3+C4+E4', 'F3+A3+C4', 'C4+E4+G4', 'G3+B3+D4', 'A3+C4+E4', 'F3+A3+C4', 'G3+B3+D4', 'E3+G#3+B3'];
const CF_RT = ['A2', 'F2', 'C3', 'G2', 'A2', 'F2', 'G2', 'E2'];
const CF_ARP: [string, string, string][] = [
  ['A4', 'C5', 'E5'], ['F4', 'A4', 'C5'], ['C5', 'E5', 'G5'], ['G4', 'B4', 'D5'],
  ['A4', 'C5', 'E5'], ['F4', 'A4', 'C5'], ['G4', 'B4', 'D5'], ['E4', 'G#4', 'B4'],
];
const CF_LEAD = [
  'A5:2 C6:2 E6:4 D6:2 C6:2 A5:4', 'A5:2 C6:2 F6:4 E6:2 C6:2 A5:4',
  'G5:2 C6:2 E6:4 D6:2 C6:2 G5:4', 'G5:2 B5:2 D6:4 C6:2 B5:2 G5:4',
  'E6:4 D6:2 C6:2 A5:4 C6:4', 'C6:4 A5:2 C6:2 F6:4 E6:4',
  'D6:4 B5:2 D6:2 G6:4 F6:4', 'E6:2 G#6:2 B5:4 G#5:4 E5:4',
];

// Чиптюн, тёмный: ми минор, 126, медленные арпеджио и мрачный бас.
const CD_CH = ['E3+G3+B3', 'C3+E3+G3', 'A3+C4+E4', 'B3+D#4+F#4', 'E3+G3+B3', 'C3+E3+G3', 'D4+F#4+A4', 'B3+D#4+F#4'];
const CD_RT = ['E2', 'C3', 'A2', 'B2', 'E2', 'C3', 'D3', 'B2'];
const CD_FI = ['B2', 'G2', 'E3', 'F#3', 'B2', 'G2', 'A2', 'F#3'];
const CD_ARP: [string, string, string][] = [
  ['E4', 'G4', 'B4'], ['C4', 'E4', 'G4'], ['A3', 'C4', 'E4'], ['B3', 'D#4', 'F#4'],
  ['E4', 'G4', 'B4'], ['C4', 'E4', 'G4'], ['D4', 'F#4', 'A4'], ['B3', 'D#4', 'F#4'],
];
const CD_LEAD = [
  'B5:6 .:2 G5:4 E5:4', 'E5:4 G5:4 C6:4 B5:4', 'A5:6 C6:2 B5:4 A5:4', 'D#6:4 F#6:4 B5:8',
  'E6:6 .:2 D6:4 B5:4', 'C6:4 E6:4 G6:4 E6:4', 'F#6:6 D6:2 A5:4 F#5:4', 'D#6:4 B5:4 F#5:8',
];

// Биг-бит, фанковый: ми минор, 118, ломаный бит, бас с паузами и духовые удары.
const BF_CH = ['E3+G3+B3+D4', 'E3+G3+B3+D4', 'A2+C#3+E3+G3', 'A2+C#3+E3+G3', 'E3+G3+B3+D4', 'E3+G3+B3+D4', 'D3+F#3+A3', 'B2+D#3+F#3+A3'];
const BF_RT = ['E2', 'E2', 'A2', 'A2', 'E2', 'E2', 'D3', 'B2'];
const BF_BASS = BF_RT.map((r) => { const o = transpose(r, 12); return `${r}:2 .:1 ${r}:1 .:1 ${r}:1 ${o}:2 .:1 ${r}:1 ${r}:2 .:1 ${o}:1 ${r}:1 .:1`; });
const BF_LEAD = [
  'E5:2 G5:2 .:2 A5:2 G5:2 E5:2 .:2 D5:2', 'E5:2 G5:2 .:2 B5:2 A5:6 .:2',
  'A5:2 C#6:2 .:2 E6:2 D6:2 C#6:2 A5:4', 'A5:2 C#6:2 .:2 E6:2 C#6:8',
  'E5:2 G5:2 .:2 A5:2 B5:2 A5:2 G5:4', 'E6:2 D6:2 B5:2 A5:2 G5:4 E5:4',
  'D5:2 F#5:2 .:2 A5:2 F#5:2 D5:2 A4:4', 'D#5:2 F#5:2 B5:4 A5:2 F#5:2 D#5:4',
];

// Биг-бит, тяжёлый: до-диез минор, 134, гитарный рифф и тяжёлая бочка.
const BH_CH = ['C#3+E3+G#3', 'C#3+E3+G#3', 'A2+C#3+E3', 'B2+D#3+F#3', 'C#3+E3+G#3', 'C#3+E3+G#3', 'E3+G#3+B3', 'B2+D#3+F#3'];
const BH_RT = ['C#2', 'C#2', 'A2', 'B2', 'C#2', 'C#2', 'E2', 'B2'];
const BH_BASS = BH_RT.map((r) => `${r}:2 ${r}:1 .:1 ${r}:2 .:2 ${r}:1 .:1 ${transpose(r, 12)}:2 ${r}:2 .:2`);
const BH_LEAD = [
  'G#4:3 .:1 C#5:2 E5:2 G#5:4 F#5:2 .:2', 'E5:3 .:1 D#5:2 C#5:2 G#4:4 .:4',
  'A4:3 .:1 C#5:2 E5:2 A5:4 G#5:2 .:2', 'F#5:3 .:1 D#5:2 B4:2 F#4:4 .:4',
  'G#4:3 .:1 C#5:2 E5:2 G#5:4 B5:2 .:2', 'A5:3 .:1 G#5:2 E5:2 C#5:4 .:4',
  'G#4:3 .:1 B4:2 E5:2 G#5:4 F#5:2 .:2', 'D#5:2 F#5:2 B5:4 A5:2 F#5:2 D#5:4',
];
const pm = (bars: string[]) => bars.map((b) => b.replace(/(\d):/g, '$1pm:'));

const CHIPTUNE = withScenes(
  {
    id: 'chiptune', nameKey: 'defenceMusicChiptune', bpm: 144, swing: 0.2, vol: 0.9,
    layers: [
      { inst: 'tri', bars: BR_RT.map((r, i) => `${r}:2 .:2 ${BR_OC[i]}:2 .:2 ${r}:2 .:2 ${BR_FI[i]}:2 ${BR_OC[i]}:2`), gain: 0.95 },
      { inst: 'organ', bars: BR_CH.map((c) => `.:2 ${c}:2 .:2 ${c}:2 .:2 ${c}:2 .:2 ${c}:2`), gain: 0.3, pan: -0.2 },
      { inst: 'bell', to: 0, bars: calmArp(BR_ARP), gain: 0.5, pan: 0.2 },
      { inst: 'chip', from: 1, bars: BR_LEAD, gain: 0.8, pan: 0.1 },
      { inst: 'kick', from: 1, bars: ['x.......x.x.....', 'x.......x.x..x..'] },
      { inst: 'snare', from: 1, bars: ['....x.......x..x'] },
      { inst: 'hat', from: 1, bars: ['x.x.x.x.x.x.x.x.'] },
      { inst: 'dgtr', from: 2, bars: BR_RT.map((r) => `${r}pm:2 ${r}pm:2 ${r}pm:2 ${r}pm:2 ${r}pm:2 ${r}pm:2 ${r}p!:2 ${r}pm:2`), double: true, drive: 7, gain: 0.55 },
      { inst: 'chip', from: 2, bars: BR_LEAD.map((b) => transpose(b, 12)), gain: 0.3, pan: -0.2 },
      { inst: 'crash', from: 2, bars: crashEvery4(16) },
    ],
  },
  scenes({
    pad: 'organ', bassInst: 'tri', arpInst: 'chip',
    chords: BR_CH.slice(0, 4), arp: [['C4', 'E4', 'G4'], ['G3', 'B3', 'D4'], ['A3', 'C4', 'E4'], ['F3', 'A3', 'C4']], roots: ['C3', 'G2', 'A2', 'F2'],
    reward: { inst: 'bell', bars: ['E6:2 G6:2 C7:4 G6:8', 'D6:2 G6:2 B6:4 G6:8', 'C6:2 E6:2 A6:4 E6:8', 'C6:2 F6:2 A6:4 F6:8'] },
    win: {
      inst: 'chip',
      lead: ['C6:2 E6:2 G6:2 C7:2 B6:2 G6:2 E6:4', 'D6:2 G6:2 B6:4 A6:2 G6:2 D6:4', 'C6:2 E6:2 A6:2 C7:2 A6:2 F6:2 C6:4', 'C7:16'],
      chords: ['C4+E4+G4', 'G3+B3+D4', 'F3+A3+C4', 'C4+E4+G4'],
      bass: ['C3:4 E3:4 G3:4 E3:4', 'G2:4 B2:4 D3:4 B2:4', 'F2:4 A2:4 C3:4 A2:4', 'C3:16'],
    },
    lose: {
      inst: 'bell', bell: ['G6:8 E6:8', 'D6:8 B5:8', 'C6:8 A5:8', 'G5:16'],
      chords: ['C4+E4+G4', 'G3+B3+D4', 'D3+F3+A3', 'E3+G#3+B3'], roots: ['C3', 'G2', 'D3', 'E3'],
    },
    drums: 'rock',
  }),
);

const CHIPFIGHT = withScenes(
  {
    id: 'chipfight', nameKey: 'defenceMusicChipfight', bpm: 168, swing: 0, vol: 0.9,
    layers: [
      { inst: 'organ', bars: CF_CH.map((c) => `${c}:16`), gain: 0.35 },
      { inst: 'chip', to: 0, bars: calmArp(CF_ARP), gain: 0.3, pan: 0.2 },
      { inst: 'tri', to: 0, bars: CF_RT.map((r) => `${r}:8 .:8`), gain: 0.9 },
      { inst: 'tri', from: 1, bars: CF_RT.map((r) => `${r}:1 ${r}:1 ${transpose(r, 12)}:1 ${r}:1 ${r}:1 ${r}:1 ${transpose(r, 12)}:1 ${r}:1 ${r}:1 ${r}:1 ${transpose(r, 12)}:1 ${r}:1 ${r}:1 ${transpose(r, 12)}:1 ${r}:1 ${r}:1`), gain: 1 },
      { inst: 'chip', from: 1, bars: calmArp(CF_ARP), gain: 0.3, pan: -0.25 },
      { inst: 'chip', from: 1, bars: CF_LEAD, gain: 0.8, pan: 0.1 },
      { inst: 'kick', from: 1, bars: ['x.x...x.x.x...x.'] },
      { inst: 'snare', from: 1, bars: ['....x.......x...'] },
      { inst: 'hat', from: 1, bars: ['x~x~x~x~x~x~x~x~'], gain: 0.6 },
      { inst: 'dgtr', from: 2, bars: pm(CF_RT.map((r) => `${transpose(r, 12)}:2 ${transpose(r, 12)}:2 ${transpose(r, 12)}:2 ${transpose(r, 12)}:2 ${transpose(r, 12)}:2 ${transpose(r, 12)}:2 ${transpose(r, 12)}:2 ${transpose(r, 12)}:2`)), double: true, drive: 8, gain: 0.55 },
      { inst: 'crash', from: 2, bars: crashEvery4(16) },
    ],
  },
  scenes({
    pad: 'organ', bassInst: 'tri', arpInst: 'chip',
    chords: CF_CH.slice(0, 4), arp: CF_ARP.slice(0, 4), roots: CF_RT.slice(0, 4),
    reward: { inst: 'epiano', bars: ['E5:2 A5:2 C6:4 E6:8', 'F5:2 A5:2 C6:4 F6:8', 'G5:2 C6:2 E6:4 G6:8', 'G5:2 B5:2 D6:4 G6:8'] },
    win: {
      inst: 'chip',
      lead: ['A5:2 C6:2 E6:2 A6:2 G6:2 E6:2 C6:4', 'A5:2 C6:2 F6:2 A6:2 G6:2 F6:2 C6:4', 'G5:2 C6:2 E6:2 G6:2 E6:2 C6:2 G5:4', 'A5:16'],
      chords: ['A3+C4+E4', 'F3+A3+C4', 'C4+E4+G4', 'A3+C4+E4'],
      bass: ['A2:4 A2:4 C3:4 E3:4', 'F2:4 F2:4 A2:4 C3:4', 'C3:4 C3:4 E3:4 G3:4', 'A2:16'],
    },
    lose: {
      inst: 'epiano', bell: ['E5:8 C5:8', 'C5:8 A4:8', 'A4:8 F4:8', 'E4:16'],
      chords: ['A3+C4+E4', 'F3+A3+C4', 'D3+F3+A3', 'E3+G#3+B3'], roots: ['A2', 'F2', 'D3', 'E2'],
    },
    drums: 'rock',
  }),
);

const CHIPDARK = withScenes(
  {
    id: 'chipdark', nameKey: 'defenceMusicChipdark', bpm: 126, swing: 0, vol: 0.9,
    layers: [
      { inst: 'organ', bars: CD_CH.map((c) => `${c}:16`), gain: 0.35 },
      { inst: 'chip', bars: CD_ARP.map(([a, b, c]) => arp3(a, b, c)), gain: 0.3, pan: -0.2 },
      { inst: 'tri', bars: CD_RT.map((r, i) => `${r}:2 ${r}:2 ${CD_FI[i]}:2 ${r}:2 ${r}:2 ${r}:2 ${CD_FI[i]}:2 ${transpose(r, 12)}:2`), gain: 0.95 },
      { inst: 'chip', from: 1, bars: CD_LEAD, gain: 0.75, pan: 0.1 },
      { inst: 'kick', from: 1, bars: ['x.......x.x.....'] },
      { inst: 'snare', from: 1, bars: ['....x.......x...'] },
      { inst: 'hat', from: 1, bars: ['x.x.x.x.x.x.x.x.'], gain: 0.6 },
      { inst: 'tom', from: 1, bars: ['................', '................', '................', '............x.xx'], gain: 0.8 },
      { inst: 'dgtr', from: 2, bars: pm(CD_RT.map((r) => `${r}:2 ${r}:2 ${r}:2 ${r}:2 ${r}:2 ${r}:2 ${r}:2 ${r}:2`)), double: true, drive: 9, gain: 0.6 },
      { inst: 'crash', from: 2, bars: crashEvery4(16) },
    ],
  },
  scenes({
    pad: 'organ', bassInst: 'tri', arpInst: 'chip',
    chords: CD_CH.slice(0, 4), arp: CD_ARP.slice(0, 4), roots: CD_RT.slice(0, 4),
    reward: { inst: 'epiano', bars: ['B4:2 E5:2 G5:4 B5:8', 'C5:2 E5:2 G5:4 C6:8', 'A4:2 C5:2 E5:4 A5:8', 'B4:2 D#5:2 F#5:4 B5:8'] },
    win: {
      inst: 'chip',
      lead: ['E5:4 G5:4 B5:4 E6:4', 'E6:4 D6:4 C6:8', 'A5:4 C6:4 E6:4 C6:4', 'E6:16'],
      chords: ['E3+G3+B3', 'C3+E3+G3', 'A3+C4+E4', 'E3+G3+B3'],
      bass: ['E2:4 E2:4 G2:4 B2:4', 'C3:16', 'A2:4 A2:4 C3:4 E3:4', 'E2:16'],
    },
    lose: {
      inst: 'epiano', bell: ['B4:8 G4:8', 'G4:8 E4:8', 'E4:8 C4:8', 'D#4:16'],
      chords: ['E3+G3+B3', 'C3+E3+G3', 'A3+C4+E4', 'B3+D#4+F#4'], roots: ['E2', 'C3', 'A2', 'B2'],
    },
    drums: 'rock',
  }),
);

const BIGBEATFUNK = withScenes(
  {
    id: 'bigbeatfunk', nameKey: 'defenceMusicBigbeatfunk', bpm: 118, swing: 0, vol: 0.9,
    layers: [
      { inst: 'strings', bars: pads(BF_CH), gain: 0.6 },
      { inst: 'epiano', to: 0, bars: BF_CH.map((c) => { const [a, b, d] = c.split('+'); return arp3(a, b, d); }), gain: 0.45, pan: -0.2 },
      { inst: 'bass', to: 0, bars: BF_RT.map((r) => `${r}:8 .:8`), gain: 0.9 },
      { inst: 'bass', from: 1, bars: BF_BASS, gain: 1 },
      { inst: 'lead', from: 1, bars: growl(BF_BASS), drive: 10, gain: 0.45 },
      { inst: 'strings', from: 1, bars: BF_CH.map((c) => `${c}!:1 .:2 ${c}:1 .:4 ${c}!:1 .:3 ${c}:1 .:3`), gain: 0.7, pan: -0.2 },
      { inst: 'lead', from: 1, bars: BF_LEAD, drive: 4, gain: 0.65, pan: 0.15 },
      { inst: 'kick', from: 1, bars: ['!.....x...x..x..', '!..x..x...x.....'] },
      { inst: 'snare', from: 1, bars: ['....!..~.~..x...', '....!.......x..~'] },
      { inst: 'hat', from: 1, bars: ['x~x~x~x~x~x~x~x~'], gain: 0.5 },
      { inst: 'dgtr', from: 2, bars: pm(growl(BF_BASS)), double: true, drive: 9, gain: 0.6 },
      { inst: 'snare', from: 2, bars: ['............xxxx'], gain: 0.7 },
      { inst: 'crash', from: 2, bars: crashEvery4(16) },
    ],
  },
  scenes({
    pad: 'strings', bassInst: 'bass', arpInst: 'epiano',
    chords: ['E3+G3+B3+D4', 'E3+G3+B3+D4', 'A2+C#3+E3+G3', 'A2+C#3+E3+G3'],
    arp: [['E4', 'B4', 'D5'], ['E4', 'B4', 'D5'], ['A3', 'E4', 'G4'], ['A3', 'E4', 'G4']], roots: ['E2', 'E2', 'A2', 'A2'],
    reward: { inst: 'epiano', bars: ['B4:2 E5:2 G5:4 B5:8', 'B4:2 E5:2 G5:4 D5:8', 'C#5:2 E5:2 A5:4 C#6:8', 'C#5:2 E5:2 G5:4 A5:8'] },
    win: {
      inst: 'lead',
      lead: ['E5:4 G5:4 B5:4 E6:4', 'D6:4 B5:4 G5:8', 'A5:4 C#6:4 E6:4 C#6:4', 'E6:16'],
      chords: ['E3+G3+B3+D4', 'E3+G3+B3+D4', 'A2+C#3+E3+G3', 'E3+G3+B3+D4'],
      bass: ['E2:4 E2:4 G2:4 B2:4', 'E2:16', 'A2:4 A2:4 C#3:4 E3:4', 'E2:16'],
      gtr: ['E2p:16', 'E2p:16', 'A2p:16', 'E2p:16'],
    },
    lose: {
      inst: 'epiano', bell: ['B4:8 G4:8', 'G4:8 E4:8', 'E4:8 C#4:8', 'D#4:16'],
      chords: ['E3+G3+B3+D4', 'A2+C#3+E3+G3', 'D3+F#3+A3', 'B2+D#3+F#3+A3'], roots: ['E2', 'A2', 'D3', 'B2'],
    },
    drums: 'rock',
  }),
);

const BIGBEATHEAVY = withScenes(
  {
    id: 'bigbeatheavy', nameKey: 'defenceMusicBigbeatheavy', bpm: 134, swing: 0, vol: 0.9,
    layers: [
      { inst: 'strings', bars: pads(BH_CH), gain: 0.65 },
      { inst: 'bass', to: 0, bars: BH_RT.map((r) => `${r}:8 .:8`), gain: 0.9 },
      { inst: 'tom', to: 0, bars: ['x.......x.......'], gain: 0.5 },
      { inst: 'bass', from: 1, bars: BH_BASS, gain: 1 },
      { inst: 'dgtr', from: 1, bars: pm(growl(BH_BASS)), double: true, drive: 11, gain: 0.7 },
      { inst: 'lead', from: 1, bars: BH_LEAD, drive: 8, gain: 0.6, pan: 0.15 },
      { inst: 'kick', from: 1, bars: ['!..!..!...!...!.', '!..!..!...!..!..'] },
      { inst: 'snare', from: 1, bars: ['....!.......!...'] },
      { inst: 'hat', from: 1, bars: ['..o...o...o...o.'], gain: 0.5 },
      { inst: 'tom', from: 1, bars: ['................', '................', '................', '............xoxo'], gain: 0.8 },
      { inst: 'snare', from: 2, bars: ['....x...x...xxxx'], gain: 0.7 },
      { inst: 'hat', from: 2, bars: ['x~x~x~x~x~x~x~x~'], gain: 0.5 },
      { inst: 'crash', from: 2, bars: crashEvery4(16) },
    ],
  },
  scenes({
    pad: 'strings', bassInst: 'bass', arpInst: 'epiano',
    chords: ['C#3+E3+G#3', 'C#3+E3+G#3', 'A2+C#3+E3', 'B2+D#3+F#3'],
    arp: [['C#4', 'G#4', 'E5'], ['C#4', 'G#4', 'E5'], ['A3', 'E4', 'C#5'], ['B3', 'F#4', 'D#5']], roots: ['C#2', 'C#2', 'A2', 'B2'],
    reward: { inst: 'epiano', bars: ['G#4:2 C#5:2 E5:4 G#5:8', 'G#4:2 C#5:2 E5:4 C#5:8', 'A4:2 C#5:2 E5:4 A5:8', 'B4:2 D#5:2 F#5:4 B5:8'] },
    win: {
      inst: 'lead',
      lead: ['C#5:4 E5:4 G#5:4 C#6:4', 'B5:4 G#5:4 E5:8', 'A4:4 C#5:4 E5:4 A5:4', 'C#5:16'],
      chords: ['C#3+E3+G#3', 'C#3+E3+G#3', 'A2+C#3+E3', 'C#3+E3+G#3'],
      bass: ['C#2:4 C#2:4 E2:4 G#2:4', 'C#2:16', 'A2:4 A2:4 C#3:4 E3:4', 'C#2:16'],
      gtr: ['C#3p:16', 'C#3p:16', 'A2p:16', 'C#3p:16'],
    },
    lose: {
      inst: 'epiano', bell: ['G#4:8 E4:8', 'E4:8 C#4:8', 'C#4:8 A3:8', 'G#3:16'],
      chords: ['C#3+E3+G#3', 'A2+C#3+E3', 'F#2+A2+C#3', 'G#2+C3+D#3'], roots: ['C#2', 'A2', 'F#2', 'G#2'],
    },
    drums: 'rock',
  }),
);

/** Порядок в выборе. */
export const TRACKS_V2: TrackV2[] = [ELECTROROCK, HALFTIME, INDUSTRIAL, BIGBEAT, BIGBEATFUNK, BIGBEATHEAVY, CHIPTUNE, CHIPFIGHT, CHIPDARK, ADVENTURE, GOTHICORGAN, PUNK, SPYJAZZ, ...FIRST, HARDROCK, BALLAD, SYNTHPOP, CINEMATIC, TRANCE, FLAMENCO, SKA, DARKTECHNO, EURODANCE];
