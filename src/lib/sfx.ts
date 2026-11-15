// Короткие звуки и вибрация забега и «Обороны работы». Файлов нет: звук
// собирается из тонов Web Audio, поэтому он весит ноль байт и не требует
// загрузки. Включён по умолчанию, тихий; выбор игрока один на оба режима и
// хранится в `gotiga_run_sound` ('0' — выключен).

import { webPublicUrl } from '$lib/api';

const KEY = 'gotiga_run_sound';

let enabled: boolean | null = null;
let ctx: AudioContext | null = null;

export function soundOn(): boolean {
  if (enabled === null) {
    try {
      enabled = localStorage.getItem(KEY) !== '0';
    } catch {
      enabled = true;
    }
  }
  return enabled;
}

export function setSound(on: boolean) {
  enabled = on;
  try {
    localStorage.setItem(KEY, on ? '1' : '0');
  } catch {
    // Хранилище закрыто — выбор живёт до перезагрузки.
  }
}

/** Не чаще раза в `ms` на один звук: частые удары не сливаются в шум. */
const lastAt = new Map<string, number>();
function every(name: string, ms: number): boolean {
  const now = typeof performance !== 'undefined' ? performance.now() : 0;
  if (now - (lastAt.get(name) ?? -1e9) < ms) return false;
  lastAt.set(name, now);
  return true;
}
const jitter = () => 0.92 + Math.random() * 0.16;

type Tone = { from: number; to?: number; at?: number; dur: number; gain: number; type?: OscillatorType };

function play(tones: Tone[]) {
  if (!soundOn() || typeof window === 'undefined') return;
  try {
    ctx ??= new AudioContext();
    if (ctx.state === 'suspended') void ctx.resume();
    const now = ctx.currentTime;
    for (const tone of tones) {
      const start = now + (tone.at ?? 0);
      const osc = ctx.createOscillator();
      const amp = ctx.createGain();
      osc.type = tone.type ?? 'sine';
      osc.frequency.setValueAtTime(tone.from, start);
      if (tone.to) osc.frequency.exponentialRampToValueAtTime(tone.to, start + tone.dur);
      amp.gain.setValueAtTime(0.0001, start);
      amp.gain.exponentialRampToValueAtTime(tone.gain, start + 0.008);
      amp.gain.exponentialRampToValueAtTime(0.0001, start + tone.dur);
      osc.connect(amp).connect(ctx.destination);
      osc.start(start);
      osc.stop(start + tone.dur + 0.02);
    }
  } catch {
    // Звук недоступен (нет устройства или запрет браузера): игра идёт без него.
  }
}

function buzz(ms: number) {
  if (!soundOn()) return;
  try {
    navigator.vibrate?.(ms);
  } catch {
    // Вибрации нет — ничего не делаем.
  }
}

/** Звуки выстрела и попадания по названию из пресета «Эффектов ударов». */
const SHOT_TONES: Record<string, Tone[]> = {
  magic: [{ from: 420, to: 1100, dur: 0.14, gain: 0.04, type: 'sine' }, { from: 840, to: 1500, at: 0.04, dur: 0.12, gain: 0.02, type: 'triangle' }],
  arrow: [{ from: 900, to: 260, dur: 0.08, gain: 0.03, type: 'sawtooth' }, { from: 200, at: 0.02, dur: 0.05, gain: 0.02, type: 'triangle' }],
  fire: [{ from: 180, to: 420, dur: 0.2, gain: 0.05, type: 'sawtooth' }, { from: 600, to: 200, at: 0.05, dur: 0.15, gain: 0.02, type: 'square' }],
  ice: [{ from: 1500, to: 900, dur: 0.12, gain: 0.03, type: 'sine' }, { from: 2200, to: 1400, at: 0.03, dur: 0.1, gain: 0.015, type: 'triangle' }],
  blade: [{ from: 1200, to: 2400, dur: 0.07, gain: 0.025, type: 'sawtooth' }, { from: 700, to: 300, at: 0.04, dur: 0.08, gain: 0.02, type: 'triangle' }],
  shadow: [{ from: 160, to: 80, dur: 0.22, gain: 0.06, type: 'sine' }, { from: 300, to: 120, at: 0.03, dur: 0.16, gain: 0.03, type: 'triangle' }],
  zap: [{ from: 2000, to: 300, dur: 0.1, gain: 0.03, type: 'sawtooth' }, { from: 90, at: 0.02, dur: 0.1, gain: 0.04, type: 'square' }],
  soft: [{ from: 520, to: 380, dur: 0.06, gain: 0.03, type: 'triangle' }],
};
/** Выстрелы оружия «Обороны работы»: у каждого вида свой звук; на высоких уровнях выше и громче. */
const WEAPON_TONES: Record<string, { tones: Tone[]; gap: number }> = {
  crossbow: { tones: [{ from: 700, to: 200, dur: 0.09, gain: 0.035, type: 'sawtooth' }, { from: 140, at: 0.02, dur: 0.06, gain: 0.03, type: 'triangle' }], gap: 60 },
  shotgun: { tones: [{ from: 150, to: 50, dur: 0.18, gain: 0.07, type: 'sawtooth' }, { from: 900, to: 200, dur: 0.08, gain: 0.03, type: 'square' }], gap: 90 },
  boomerang: { tones: [{ from: 500, to: 800, dur: 0.12, gain: 0.025, type: 'triangle' }, { from: 800, to: 500, at: 0.12, dur: 0.12, gain: 0.02, type: 'triangle' }], gap: 90 },
  iceStaff: { tones: [{ from: 1800, to: 1100, dur: 0.14, gain: 0.03, type: 'sine' }, { from: 2600, to: 1700, at: 0.04, dur: 0.1, gain: 0.015, type: 'triangle' }], gap: 80 },
  chainLightning: { tones: [{ from: 2400, to: 200, dur: 0.12, gain: 0.04, type: 'sawtooth' }, { from: 90, at: 0.02, dur: 0.12, gain: 0.04, type: 'square' }, { from: 1800, to: 300, at: 0.07, dur: 0.08, gain: 0.025, type: 'sawtooth' }], gap: 90 },
  firePots: { tones: [{ from: 260, to: 520, dur: 0.18, gain: 0.04, type: 'sawtooth' }, { from: 120, to: 60, at: 0.18, dur: 0.2, gain: 0.06, type: 'sine' }], gap: 120 },
  laser: { tones: [{ from: 1200, to: 1250, dur: 0.08, gain: 0.018, type: 'sine' }], gap: 80 },
  mines: { tones: [{ from: 300, to: 180, dur: 0.07, gain: 0.03, type: 'square' }], gap: 100 },
  flamethrower: { tones: [{ from: 200, to: 320, dur: 0.1, gain: 0.025, type: 'sawtooth' }], gap: 100 },
  ram: { tones: [{ from: 120, to: 60, dur: 0.2, gain: 0.08, type: 'sawtooth' }, { from: 500, to: 150, dur: 0.1, gain: 0.03, type: 'square' }], gap: 150 },
  magnet: { tones: [{ from: 200, to: 700, dur: 0.2, gain: 0.03, type: 'sine' }, { from: 700, to: 250, at: 0.2, dur: 0.15, gain: 0.02, type: 'sine' }], gap: 150 },
};
const customAudio = new Map<string, HTMLAudioElement>();

export const sfx = {
  /** Звук из пресета: готовый по названию или свой файл по адресу. Пусто — прежний звук. */
  fx(name: string, fallback: () => void, role: string, volume = 60) {
    if (!name) return fallback();
    if (!every(`fx-${role}`, 60)) return;
    const tones = SHOT_TONES[name];
    if (tones) {
      const j = jitter();
      return play(tones.map((t) => ({ ...t, from: t.from * j, to: t.to ? t.to * j : undefined, gain: t.gain * (volume / 60) })));
    }
    if (!soundOn() || typeof Audio === 'undefined') return;
    try {
      let a = customAudio.get(name);
      if (!a) {
        a = new Audio(webPublicUrl(name) ?? name);
        customAudio.set(name, a);
      }
      const b = a.cloneNode() as HTMLAudioElement;
      b.volume = Math.max(0, Math.min(1, volume / 100));
      void b.play().catch(() => {});
    } catch {
      // Файл не открылся — тишина вместо ошибки.
    }
  },

  /** Мастер начала партии: выбор нажатием, тихий щелчок. */
  pick() {
    play([{ from: 520, to: 640, dur: 0.05, gain: 0.04, type: 'triangle' }]);
  },
  /** Мастер: печать поставлена, глухой оттиск и светлый хвост. */
  seal() {
    play([
      { from: 140, to: 80, dur: 0.12, gain: 0.1, type: 'triangle' },
      { from: 660, to: 880, at: 0.05, dur: 0.12, gain: 0.03, type: 'sine' },
    ]);
    buzz(15);
  },
  /** Нажали карту: короткий светлый тон. */
  lift() {
    play([{ from: 340, to: 480, dur: 0.07, gain: 0.05 }]);
  },
  /** Карта встала на клетку: глухой стук и щелчок. */
  drop() {
    play([
      { from: 150, to: 70, dur: 0.1, gain: 0.14, type: 'triangle' },
      { from: 920, at: 0.01, dur: 0.025, gain: 0.03, type: 'square' },
    ]);
    buzz(12);
  },
  /** Начало волны: два тона вверх. */
  start() {
    play([
      { from: 196, to: 220, dur: 0.18, gain: 0.07, type: 'triangle' },
      { from: 294, to: 330, at: 0.14, dur: 0.3, gain: 0.07, type: 'triangle' },
    ]);
    buzz(30);
  },
  /** Вредитель побит: короткий сухой щелчок. Частый, поэтому самый тихий. */
  down() {
    play([{ from: 620, to: 380, dur: 0.05, gain: 0.025, type: 'triangle' }]);
  },
  /** Карта отразила луч босса: звонкий высокий тон. */
  reflect() {
    play([{ from: 880, to: 1320, dur: 0.09, gain: 0.04, type: 'triangle' }]);
  },
  /** Работа загорелась: низкий треск вверх. */
  ignite() {
    play([
      { from: 150, to: 260, dur: 0.18, gain: 0.06, type: 'sawtooth' },
      { from: 120, to: 90, at: 0.1, dur: 0.2, gain: 0.04, type: 'sawtooth' },
    ]);
    buzz(40);
  },
  /** Огонь стал слабее: шипение вниз. */
  quench() {
    play([{ from: 700, to: 300, dur: 0.22, gain: 0.03, type: 'sine' }]);
  },
  /** Работа получила урон: низкий глухой тон. */
  hurt() {
    play([{ from: 110, to: 80, dur: 0.12, gain: 0.06, type: 'sine' }]);
  },
  /** Выстрел карты: короткий щелчок вверх, высота слегка гуляет. */
  shot() {
    if (!every('shot', 70)) return;
    const j = jitter();
    play([{ from: 520 * j, to: 900 * j, dur: 0.06, gain: 0.03, type: 'square' }]);
  },
  /** Выстрел оружия: звук по виду, выше и громче с уровнем (1–3). */
  weapon(kind: string, level: number) {
    const w = WEAPON_TONES[kind];
    if (!w || !every(`weapon-${kind}`, w.gap)) return;
    const up = 1 + 0.12 * (Math.max(1, level) - 1);
    const loud = 1 + 0.15 * (Math.max(1, level) - 1);
    const j = jitter();
    play(w.tones.map((t) => ({ ...t, from: t.from * up * j, to: t.to ? t.to * up * j : undefined, gain: t.gain * loud })));
  },
  /** Оружие подобрано: три ноты вверх, выше на высоком уровне. */
  armsTake(level: number, tier = 0) {
    const k = 1 + 0.18 * (Math.max(1, level) - 1);
    // Выше ступень — богаче звук: добавочная нота, у сильных ещё и нижний гул.
    const extra: Tone[] = tier >= 1 ? [{ from: 1320 * k, to: 1500 * k, at: 0.2, dur: 0.12, gain: 0.04, type: 'triangle' }] : [];
    if (tier >= 2) extra.push({ from: 90, to: 60, dur: 0.35, gain: 0.06, type: 'sine' }, { from: 1760 * k, to: 1900 * k, at: 0.3, dur: 0.15, gain: 0.03, type: 'sine' });
    play([
      ...extra,
      { from: 520 * k, to: 640 * k, dur: 0.07, gain: 0.04, type: 'triangle' },
      { from: 660 * k, to: 800 * k, at: 0.06, dur: 0.07, gain: 0.04, type: 'triangle' },
      { from: 880 * k, to: 1100 * k, at: 0.12, dur: 0.1, gain: 0.045, type: 'triangle' },
    ]);
    buzz(15);
  },
  /** Оружие упало на пол: короткий звонкий щелчок. */
  armsDrop(tier = 0) {
    if (!every('armsDrop', 120)) return;
    const rich: Tone[] = tier >= 1 ? [{ from: 1700, to: 1300, at: 0.1, dur: 0.1, gain: 0.025, type: 'sine' }] : [];
    if (tier >= 2) rich.push({ from: 2100, to: 1600, at: 0.18, dur: 0.14, gain: 0.03, type: 'sine' }, { from: 110, to: 70, dur: 0.3, gain: 0.05, type: 'sine' });
    play([{ from: 900, to: 600, dur: 0.07, gain: 0.03, type: 'triangle' }, { from: 1300, to: 900, at: 0.05, dur: 0.06, gain: 0.02, type: 'sine' }, ...rich]);
  },
  /** Заряды кончились: тон вниз. */
  armsSpent() {
    play([{ from: 320, to: 110, dur: 0.2, gain: 0.045, type: 'triangle' }]);
  },
  /** Лежавшее оружие пропало: тихий вздох вниз. */
  armsLost() {
    if (!every('armsLost', 150)) return;
    play([{ from: 420, to: 240, dur: 0.12, gain: 0.02, type: 'sine' }]);
  },
  /** Попадание по вредителю; удар способностью ниже и глуше. */
  hit(heavy: boolean, kind?: string) {
    if (!every(heavy ? 'hitHeavy' : 'hit', heavy ? 120 : 90)) return;
    // Высота по виду: мышь выше, сырость глухая и влажная, кот низкий.
    const base = kind === 'mouse' ? 520 : kind === 'moth' ? 700 : kind === 'damp' ? 230 : kind === 'cat' ? 170 : 420;
    const j = jitter();
    play(heavy ? [{ from: 180 * j, to: 90, dur: 0.12, gain: 0.07, type: 'triangle' }] : [{ from: base * j, to: base * 0.62 * j, dur: 0.05, gain: 0.035, type: kind === 'damp' ? 'sine' : 'triangle' }]);
  },
  /** Вредитель побит: у каждого вида свой звук. */
  pestDown(kind: string) {
    if (!every('pestDown', 80)) return;
    const j = jitter();
    switch (kind) {
      case 'mouse':
        play([{ from: 1100 * j, to: 500 * j, dur: 0.09, gain: 0.04, type: 'square' }, { from: 700 * j, to: 360, at: 0.07, dur: 0.07, gain: 0.03, type: 'triangle' }]);
        break;
      case 'moth':
        play([{ from: 900 * j, to: 1300 * j, dur: 0.04, gain: 0.025, type: 'sine' }, { from: 1200 * j, to: 700, at: 0.04, dur: 0.07, gain: 0.02, type: 'sine' }]);
        break;
      case 'damp':
        play([{ from: 200 * j, to: 420 * j, dur: 0.12, gain: 0.05, type: 'sine' }, { from: 420 * j, to: 160, at: 0.1, dur: 0.1, gain: 0.04, type: 'sine' }]);
        break;
      case 'cat':
        play([{ from: 420 * j, to: 260, dur: 0.22, gain: 0.07, type: 'sawtooth' }, { from: 300 * j, to: 140, at: 0.12, dur: 0.3, gain: 0.06, type: 'triangle' }]);
        buzz(40);
        break;
      default:
        play([{ from: 620 * j, to: 380, dur: 0.05, gain: 0.025, type: 'triangle' }]);
    }
  },
  /** Босс пал: низкий раскат и звон вверх. */
  bossDown() {
    play([
      { from: 140, to: 50, dur: 0.6, gain: 0.1, type: 'sawtooth' },
      { from: 520, to: 1040, at: 0.1, dur: 0.5, gain: 0.05, type: 'triangle' },
      { from: 780, to: 1560, at: 0.2, dur: 0.5, gain: 0.04, type: 'sine' },
    ]);
    buzz(80);
  },
  /** Вредитель замахнулся: тонкий подъём, предупреждение. */
  windup() {
    if (!every('windup', 140)) return;
    const j = jitter();
    play([{ from: 300 * j, to: 460 * j, dur: 0.12, gain: 0.025, type: 'sine' }]);
  },
  /** Карта получила удар: глухой тон ниже, чем по работе, и вибрация. */
  cardHurt() {
    if (!every('cardHurt', 120)) return;
    const j = jitter();
    play([{ from: 150 * j, to: 70, dur: 0.14, gain: 0.07, type: 'sawtooth' }]);
    buzz(20);
  },
  /** Серия убийств: звон тем выше, чем длиннее серия. */
  streak(n: number) {
    const up = 2 ** (Math.min(n, 15) / 12);
    play([{ from: 520 * up, to: 780 * up, dur: 0.09, gain: 0.04, type: 'triangle' }]);
  },
  /** Предложили усиление: два тона вверх, чуть выше, чем «заряд». */
  offer() {
    play([
      { from: 440, dur: 0.1, gain: 0.045, type: 'triangle' },
      { from: 660, at: 0.08, dur: 0.1, gain: 0.045, type: 'triangle' },
      { from: 880, at: 0.16, dur: 0.2, gain: 0.04, type: 'triangle' },
    ]);
  },
  /** Усиление взято: короткий звон. */
  take() {
    play([{ from: 600, to: 1200, dur: 0.12, gain: 0.05, type: 'square' }]);
  },
  /** Особая способность: низкий удар и расходящийся звон. */
  special() {
    play([
      { from: 120, to: 45, dur: 0.5, gain: 0.12, type: 'sawtooth' },
      { from: 330, to: 990, at: 0.03, dur: 0.4, gain: 0.05, type: 'triangle' },
      { from: 660, to: 1980, at: 0.08, dur: 0.35, gain: 0.03, type: 'sine' },
    ]);
    buzz(80);
  },
  /** Шкала заряда полна: два светлых тона вверх. */
  charged() {
    play([
      { from: 523, dur: 0.1, gain: 0.04, type: 'triangle' },
      { from: 784, at: 0.09, dur: 0.18, gain: 0.04, type: 'triangle' },
    ]);
  },
  /** Вор схватил пыль: быстрый низкий скрип. */
  steal() {
    if (!every('steal', 120)) return;
    play([{ from: 700, to: 300, dur: 0.1, gain: 0.04, type: 'sawtooth' }]);
  },
  /** Предупреждение о событии волны: три тона вниз, тревожно. */
  warn() {
    play([
      { from: 880, dur: 0.12, gain: 0.05, type: 'square' },
      { from: 740, at: 0.14, dur: 0.12, gain: 0.05, type: 'square' },
      { from: 587, at: 0.28, dur: 0.2, gain: 0.05, type: 'square' },
    ]);
    buzz(40);
  },
  /** Сквозняк: низкий свист вверх и обратно. */
  wind() {
    play([
      { from: 180, to: 520, dur: 0.8, gain: 0.05, type: 'sine' },
      { from: 520, to: 200, at: 0.8, dur: 0.8, gain: 0.04, type: 'sine' },
    ]);
  },
  /** Подобрали пыль: короткий светлый щелчок; чаще 40 мс не звучит. */
  collect(amount: number) {
    if (!every('collect', 40)) return;
    const j = jitter();
    play([{ from: (880 + Math.min(amount, 6) * 60) * j, to: 1320 * j, dur: 0.06, gain: 0.025, type: 'sine' }]);
  },
  /** Выход босса: низкий раскат и тревожный подъём. */
  bossAppears() {
    play([
      { from: 70, to: 55, dur: 0.9, gain: 0.1, type: 'sawtooth' },
      { from: 220, to: 330, at: 0.2, dur: 0.6, gain: 0.05, type: 'triangle' },
    ]);
    buzz(70);
  },
  /** Работу починили: светлый звон. */
  repair() {
    play([
      { from: 660, dur: 0.1, gain: 0.04, type: 'triangle' },
      { from: 990, at: 0.08, dur: 0.14, gain: 0.04, type: 'triangle' },
      { from: 1320, at: 0.18, dur: 0.22, gain: 0.03, type: 'sine' },
    ]);
  },
  /** Волна пройдена: три тона вверх. */
  cleared() {
    play([
      { from: 262, dur: 0.16, gain: 0.06, type: 'triangle' },
      { from: 330, at: 0.12, dur: 0.16, gain: 0.06, type: 'triangle' },
      { from: 392, at: 0.24, dur: 0.32, gain: 0.06, type: 'triangle' },
    ]);
    buzz(20);
  },
  /** Работа пала: два тона вниз. */
  lost() {
    play([
      { from: 220, to: 196, dur: 0.25, gain: 0.07, type: 'triangle' },
      { from: 165, to: 147, at: 0.22, dur: 0.45, gain: 0.07, type: 'triangle' },
    ]);
    buzz(60);
  },
  /** Покупка в «Магазине»: два светлых тона. */
  buy() {
    play([
      { from: 660, dur: 0.06, gain: 0.04, type: 'square' },
      { from: 880, at: 0.06, dur: 0.09, gain: 0.04, type: 'square' },
    ]);
  },
};
