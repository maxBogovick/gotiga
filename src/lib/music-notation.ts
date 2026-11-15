// Запись партий для мелодий второго поколения (`music-tracks-v2.ts`) и её разбор.
// Чистый код без браузера: его читает и исполнитель (`music2.ts`), и проверка нот.
//
// Партия инструмента — строка на каждый такт, в ней события через пробел:
//   `E2pm:2`      нота E2, флаги: p — квинт-аккорд, m — приглушённая («рубленая»),
//                 ! — сильнее, ~ — тише; после двоеточия длина в шагах (по умолчанию 1)
//   `E3+G3+B3:8`  несколько нот разом (аккорд)
//   `.` / `.:4`   пауза в 1 шаг / в 4 шага
// Сумма длин в такте должна равняться числу шагов в такте.
//
// Партия ударных — строка из знаков по шагу: `.` тишина, `x` удар, `!` сильный,
// `~` тихий, `o` — «открытый» хэт или низкий том.

export type Inst = 'dgtr' | 'cgtr' | 'bass' | 'organ' | 'strings' | 'lead' | 'epiano' | 'bell' | 'chip' | 'tri' | 'kick' | 'snare' | 'hat' | 'crash' | 'tom';

export const DRUM_INSTS: readonly Inst[] = ['kick', 'snare', 'hat', 'crash', 'tom'];
export const isDrum = (i: Inst) => DRUM_INSTS.includes(i);

export interface Ev {
  step: number;
  len: number;
  midis: number[];
  power: boolean;
  mute: boolean;
  vel: number;
  ch: string;
}

const SEMI: Record<string, number> = { C: 0, D: 2, E: 4, F: 5, G: 7, A: 9, B: 11 };

export function midiOf(name: string): number | null {
  const m = /^([A-G])([#b]?)(-?\d)$/.exec(name);
  if (!m) return null;
  return (Number(m[3]) + 1) * 12 + SEMI[m[1]] + (m[2] === '#' ? 1 : m[2] === 'b' ? -1 : 0);
}

const TOKEN = /^([A-G][#b]?-?\d(?:\+[A-G][#b]?-?\d)*)([pm!~]*)(?::(\d+))?$/;
const REST = /^\.(?::(\d+))?$/;

export function parseNoteBar(str: string): { evs: Ev[]; steps: number; error?: string } {
  const evs: Ev[] = [];
  let step = 0;
  for (const tok of str.trim().split(/\s+/)) {
    if (!tok) continue;
    const r = REST.exec(tok);
    if (r) {
      step += r[1] ? Number(r[1]) : 1;
      continue;
    }
    const m = TOKEN.exec(tok);
    if (!m) return { evs, steps: step, error: `не разобрано: ${tok}` };
    const midis = m[1].split('+').map((n) => midiOf(n) as number);
    if (midis.some((n) => n === null || Number.isNaN(n))) return { evs, steps: step, error: `нота: ${tok}` };
    const len = m[3] ? Number(m[3]) : 1;
    const flags = m[2];
    evs.push({ step, len, midis, power: flags.includes('p'), mute: flags.includes('m'), vel: flags.includes('!') ? 1.25 : flags.includes('~') ? 0.55 : 1, ch: '' });
    step += len;
  }
  return { evs, steps: step };
}

export function parseDrumBar(str: string): { evs: Ev[]; steps: number; error?: string } {
  const evs: Ev[] = [];
  for (let i = 0; i < str.length; i++) {
    const c = str[i];
    if (c === '.') continue;
    if (!'x!~o'.includes(c)) return { evs, steps: str.length, error: `знак ударной: ${c}` };
    evs.push({ step: i, len: 1, midis: [], power: false, mute: false, vel: c === '!' ? 1.25 : c === '~' ? 0.55 : 1, ch: c });
  }
  return { evs, steps: str.length };
}
