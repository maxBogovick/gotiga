// Фон «Обороны работы». Мелодии и звуки — `music-tracks-v2.ts` и `music2.ts`;
// здесь общий вход для игры. Выбор «Звук» тот же, что у коротких звуков
// (`gotiga_run_sound`).
//
// Слои: 0 — между волнами, 1 — идёт бой, 2 — босс или работа в беде; экраны:
// 3 — итог волны, 4 — подготовка, 5 — победа, 6 — поражение (мотив один раз).

import { music2 } from './music2';

export const music = {
  start: (opts: { force?: boolean } = {}) => music2.start(opts),
  setTrack: (id: string) => music2.setTrack(id),
  setLevel: (n: number) => music2.setLevel(n),
  pause: (on: boolean) => music2.pause(on),
  /** Громкость фона от 0 (выключен) до 1. */
  setVolume: (v: number) => music2.setVolume(v),
  stop: () => music2.stop(),
  /** Играет ли фон сейчас. */
  isRunning: () => music2.isRunning(),
  /** Есть ли у выбранной мелодии своя партия для экрана `n` (3–6). */
  supports: (n: number) => music2.supports(n),
};
