// Движок «Обороны работы» в браузере: `defence.wasm`, собранный из
// `src-tauri/defence-core` (`npm run build:defence`). Здесь только загрузка и
// передача строк через память модуля — ни одного правила. Формы данных —
// `types.ts`.

import wasmUrl from './defence.wasm?url';
import type { DefenceCommand, DefenceEvent, DefenceState, DefenceWaveLog, Group, Catalog, Item, Material, Up } from './types';

export * from './types';

export const ROOM_W = 16_000;
export const ROOM_H = 10_000;
export const CELL = 1000;
export const COLS = ROOM_W / CELL;
export const ROWS = ROOM_H / CELL;
export const WORK_RADIUS = 700;
export const FIGHTER_RADIUS = 380;
export const PUDDLE_RADIUS = 450;
// Тушение огня и луч босса: те же числа, что в `boss.rs`. Поменялись там —
// меняется только рисунок, правила решает движок.
export const FIRE_MAX = 3;
export const QUENCH_STEPS = 90;
export const QUENCH_REACH = 1500;
export const QUENCH_AIM = 300;
export const BEAM_BLOCK = 500;

export const HELD_UP = 1;
export const HELD_DOWN = 2;
export const HELD_LEFT = 4;
export const HELD_RIGHT = 8;
export const PRESS_SWITCH = 1;
export const PRESS_ACT = [2, 4, 8] as const;

interface Exports {
  memory: WebAssembly.Memory;
  alloc(len: number): number;
  start(ptr: number, len: number): number;
  load(ptr: number, len: number): number;
  begin(): void;
  command(ptr: number, len: number): number;
  tick(held: number, pressed: number, aimX: number, aimY: number, auto: number): number;
  state_json(): number;
  events_json(): number;
  log_json(): number;
  catalog_json(): number;
  can_place(cx: number, cy: number): number;
  upgrades_open_json(slot: number): number;
  preview_json(wave: number): number;
  out_ptr(): number;
  steps_per_second(): number;
}

export interface Engine {
  stepsPerSecond: number;
  /** Взять состояние партии от сервера. */
  load(state: DefenceState): boolean;
  begin(): void;
  /** Команда между волнами на месте; ответ — `ok` или слово отказа. Сервер
   *  применяет ту же команду сам, страница берёт его состояние. */
  command(cmd: DefenceCommand): string;
  /** `auto` — способности карты под управлением срабатывают сами, когда у
   *  точки мыши есть вредитель (`auto_presses` в движке). Возвращает фазу
   *  после шага: 1 — волна идёт. */
  tick(held: number, pressed: number, aimX: number, aimY: number, auto: boolean): number;
  state(): DefenceState | null;
  events(): DefenceEvent[];
  /** Запись нажатий идущей или только что кончившейся волны. */
  log(): DefenceWaveLog;
  /** Цены «Магазина» и услуг, пороги ступеней — из движка (`shop::catalog`),
   *  своей таблицы у страницы нет. */
  catalog(): Catalog;
  /** Можно ли сейчас поставить землю на клетку (`defence_core::can_place`). */
  canPlace(cx: number, cy: number): boolean;
  /** Улучшения версии 3, которые карта может взять сейчас (для свободного очка). */
  upgradesOpen(slot: number): Up[];
  preview(wave: number): Group[];
}

let loading: Promise<Engine> | null = null;

export function loadEngine(): Promise<Engine> {
  loading ??= (async () => {
    const res = await fetch(wasmUrl);
    const bytes = await res.arrayBuffer();
    const { instance } = await WebAssembly.instantiate(bytes, {});
    const x = instance.exports as unknown as Exports;
    const dec = new TextDecoder();
    const enc = new TextEncoder();
    const read = (len: number) => JSON.parse(dec.decode(new Uint8Array(x.memory.buffer, x.out_ptr(), len)));
    const put = (value: unknown): [number, number] => {
      const data = enc.encode(JSON.stringify(value));
      const ptr = x.alloc(data.length);
      new Uint8Array(x.memory.buffer, ptr, data.length).set(data);
      return [ptr, data.length];
    };
    return {
      stepsPerSecond: x.steps_per_second(),
      load: (state) => x.load(...put(state)) === 1,
      begin: () => x.begin(),
      command: (cmd) => read(x.command(...put(cmd))),
      // Мышь — с шагом в 50 тысячных клетки: запись нажатий короче, а
      // автоудару (радиус 1200) такой точности хватает с запасом.
      tick: (held, pressed, aimX, aimY, auto) =>
        x.tick(held, pressed, Math.round(aimX / 50) * 50, Math.round(aimY / 50) * 50, auto ? 1 : 0),
      state: () => read(x.state_json()),
      events: () => read(x.events_json()),
      log: () => read(x.log_json()),
      catalog: () => {
        const raw = read(x.catalog_json()) as Omit<Catalog, 'items'> & { items: [Item, number][] };
        return { ...raw, items: Object.fromEntries(raw.items) as Record<Item, number> };
      },
      canPlace: (cx, cy) => x.can_place(cx, cy) === 1,
      upgradesOpen: (slot) => read(x.upgrades_open_json(slot)),
      preview: (wave) => read(x.preview_json(wave)),
    };
  })();
  loading.catch(() => (loading = null));
  return loading;
}

/** Материал работы из свободного текста поля `material`: первое совпадение по
 *  списку. Работа из глины и ткани — ткань: ткань первой портят вредители.
 *  То же правило на сервере — `defence::guess_material`. */
export function materialOf(text: string | null | undefined): Material {
  const s = (text ?? '').toLowerCase();
  if (/fabric|cloth|textile|wool|felt|ткан|шерст|войлок/.test(s)) return 'cloth';
  if (/ceramic|porcelain|керам|фарфор/.test(s)) return 'ceramic';
  if (/resin|смол/.test(s)) return 'resin';
  if (/wood|дерев/.test(s)) return 'wood';
  if (/metal|brass|bronze|металл|латун|бронз/.test(s)) return 'metal';
  return 'ceramic';
}
