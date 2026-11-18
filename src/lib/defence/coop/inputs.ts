// Источники ввода мест на одном экране: клавиатура A (WASD), клавиатура B (стрелки), мышь, геймпады.
// Чистые функции без обращений к странице и без импортов: их проверяют `tests/unit/coopInputs.test.ts`.
// Числа битов те же, что у движка (`HELD_*`, `PRESS_*` в `defence-core`).

export type Source = 'kbA' | 'kbB' | 'mouse' | 'pad0' | 'pad1' | 'pad2';
export const SOURCES: Source[] = ['kbA', 'kbB', 'mouse', 'pad0', 'pad1', 'pad2'];

export const HELD_UP = 1;
export const HELD_DOWN = 2;
export const HELD_LEFT = 4;
export const HELD_RIGHT = 8;
export const PRESS_ACT = [2, 4, 8] as const;
export const PRESS_SPECIAL = 16;

type Keys = { move: Record<string, number>; press: Record<string, number>; drop: string };

/** Клавиши двух половин клавиатуры. У B способности на `,` `.` `/` и особая на правом Shift: рядом со стрелками.
 *  `drop` — выбросить оружие: R у A (как в одиночной игре), M у B; у мыши — средняя кнопка, у геймпада — кнопка Y. */
export const KEYS: Record<'kbA' | 'kbB', Keys> = {
  kbA: {
    move: { KeyW: HELD_UP, KeyS: HELD_DOWN, KeyA: HELD_LEFT, KeyD: HELD_RIGHT },
    press: { Digit1: PRESS_ACT[0], Digit2: PRESS_ACT[1], Digit3: PRESS_ACT[2], KeyQ: PRESS_SPECIAL },
    drop: 'KeyR',
  },
  kbB: {
    move: { ArrowUp: HELD_UP, ArrowDown: HELD_DOWN, ArrowLeft: HELD_LEFT, ArrowRight: HELD_RIGHT },
    press: { Comma: PRESS_ACT[0], Period: PRESS_ACT[1], Slash: PRESS_ACT[2], ShiftRight: PRESS_SPECIAL },
    drop: 'KeyM',
  },
};

/** Подпись клавиш источника для строки подсказки. */
export const LEGEND: Record<Source, string> = {
  kbA: 'WASD · 1 2 3 · Q · R',
  kbB: '← ↑ ↓ → · , . / · Shift · M',
  mouse: '🖱',
  pad0: '🎮 1',
  pad1: '🎮 2',
  pad2: '🎮 3',
};

export const isKeyboard = (s: Source): s is 'kbA' | 'kbB' => s === 'kbA' || s === 'kbB';
export const isPad = (s: Source) => s.startsWith('pad');
export const padIndex = (s: Source) => Number(s.slice(3));

/** Зажатые направления клавиатуры источника по множеству зажатых кодов клавиш. */
export function keyHeld(source: 'kbA' | 'kbB', codes: ReadonlySet<string>): number {
  let held = 0;
  for (const [code, bit] of Object.entries(KEYS[source].move)) if (codes.has(code)) held |= bit;
  return held;
}

/** Бит нажатия по коду клавиши (0 — клавиша не этого источника или не способность). */
export function keyPress(source: 'kbA' | 'kbB', code: string): number {
  return KEYS[source].press[code] ?? 0;
}

/** Клавиша выброса оружия источника. */
export function keyDrop(source: 'kbA' | 'kbB', code: string): boolean {
  return KEYS[source].drop === code;
}

/** Источник, которому принадлежит клавиша (для запрета действия браузера). */
export function keyOwner(code: string): 'kbA' | 'kbB' | null {
  for (const s of ['kbA', 'kbB'] as const) if (code in KEYS[s].move || code in KEYS[s].press || KEYS[s].drop === code) return s;
  return null;
}

/** Мышью карта идёт к указателю, пока кнопка нажата и указатель дальше мёртвой зоны (в тысячных клетки). */
export function mouseHeld(card: { x: number; y: number }, pointer: { x: number; y: number } | null, down: boolean, dead = 700): number {
  if (!down || !pointer) return 0;
  const dx = pointer.x - card.x;
  const dy = pointer.y - card.y;
  if (Math.hypot(dx, dy) < dead) return 0;
  // Диагональ — когда обе составляющие заметны: так карта идёт прямо к точке, а не «лесенкой».
  const side = 0.4;
  let held = 0;
  if (Math.abs(dx) > Math.abs(dy) * side) held |= dx < 0 ? HELD_LEFT : HELD_RIGHT;
  if (Math.abs(dy) > Math.abs(dx) * side) held |= dy < 0 ? HELD_UP : HELD_DOWN;
  return held;
}

/** Состояние геймпада: левый стик — движение, кнопки 0, 1, 2 (A, B, X) — способности, 5 и 7 (RB, RT) — особая,
 *  3 (Y) — выбросить оружие. */
export interface PadLike {
  axes: readonly number[];
  buttons: readonly { pressed: boolean }[];
}

const PAD_BUTTONS: [number, number][] = [
  [0, PRESS_ACT[0]],
  [1, PRESS_ACT[1]],
  [2, PRESS_ACT[2]],
  [5, PRESS_SPECIAL],
  [7, PRESS_SPECIAL],
];

const PAD_DROP = 3;

/** Ввод геймпада; `prevMask` — какие кнопки были нажаты кадром раньше (нажатие — только по фронту). */
export function padState(pad: PadLike, prevMask: number, dead = 0.35): { held: number; pressed: number; mask: number; drop: boolean } {
  const x = pad.axes[0] ?? 0;
  const y = pad.axes[1] ?? 0;
  let held = 0;
  if (x <= -dead) held |= HELD_LEFT;
  if (x >= dead) held |= HELD_RIGHT;
  if (y <= -dead) held |= HELD_UP;
  if (y >= dead) held |= HELD_DOWN;
  // Крестовина тоже двигает: на многих геймпадах стика нет под рукой.
  if (pad.buttons[14]?.pressed) held |= HELD_LEFT;
  if (pad.buttons[15]?.pressed) held |= HELD_RIGHT;
  if (pad.buttons[12]?.pressed) held |= HELD_UP;
  if (pad.buttons[13]?.pressed) held |= HELD_DOWN;
  let mask = 0;
  let pressed = 0;
  PAD_BUTTONS.forEach(([button, bit], i) => {
    if (pad.buttons[button]?.pressed) {
      mask |= 1 << i;
      if (!(prevMask & (1 << i))) pressed |= bit;
    }
  });
  // Выброс оружия — по фронту кнопки Y, как и способности.
  let drop = false;
  if (pad.buttons[PAD_DROP]?.pressed) {
    mask |= 1 << PAD_BUTTONS.length;
    drop = !(prevMask & (1 << PAD_BUTTONS.length));
  }
  return { held, pressed, mask, drop };
}

/** Источник нельзя назначить двум местам сразу. */
export function validAssignment(map: Record<number, Source>): boolean {
  const used = Object.values(map);
  return new Set(used).size === used.length;
}

/** Раскладка по умолчанию для `n` мест на экране: A, B, мышь. Один игрок — клавиатура A (и мышь для прицела). */
export function defaultSources(n: number): Source[] {
  return (['kbA', 'kbB', 'mouse'] as Source[]).slice(0, Math.max(0, Math.min(3, n)));
}

/** Назначить свободный источник месту: первый из списка предпочтений, которого ещё нет у других мест. */
export function nextFree(taken: Source[], prefer: Source[] = SOURCES): Source | null {
  return prefer.find((s) => !taken.includes(s)) ?? null;
}
