// Короткие звуки и вибрация забега и «Обороны работы». Файлов нет: звук
// собирается из тонов Web Audio, поэтому он весит ноль байт и не требует
// загрузки. Включён по умолчанию, тихий; выбор игрока один на оба режима и
// хранится в `gotiga_run_sound` ('0' — выключен).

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

export const sfx = {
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
