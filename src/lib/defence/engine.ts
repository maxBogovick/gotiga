// Движок «Обороны работы» в браузере: `defence.wasm`, собранный из
// `src-tauri/defence-core` (`npm run build:defence`). Здесь только загрузка и
// передача строк через память модуля — ни одного правила. Формы данных —
// `types.ts`.

import wasmUrl from './defence.wasm?url';
import type { DefenceCommand, DefenceEvent, DefenceState, DefenceWaveLog, Group, Catalog, CardWeaponNumbers, Item, Material, Up } from './types';

export * from './types';

export const CELL = 1000;
export const BASE_COLS = 16;
export const BASE_ROWS = 10;
// Размер комнаты идущей партии: обычная 16 × 10 клеток, при «Масштабе комнаты» ниже
// 100 % больше (`Room` в `ground.rs`). Живые значения: читатели видят новые числа
// после `setRoom`, который зовётся при каждом чтении состояния.
export let COLS = BASE_COLS;
export let ROWS = BASE_ROWS;
export let ROOM_W = COLS * CELL;
export let ROOM_H = ROWS * CELL;
/** Хард: работа внизу, на `LOW_MARGIN` выше нижней стены (то же число, что в `ground.rs`). */
export const LOW_MARGIN = 2000;
// Где стоит работа: в центре комнаты, а в харде внизу по центру (`Room::cx`, `Room::cy`).
export let WORK_X = ROOM_W / 2;
export let WORK_Y = ROOM_H / 2;
let LOW = false;

export function setRoom(room?: { cols: number; rows: number; low?: boolean }) {
  const cols = room?.cols ?? BASE_COLS;
  const rows = room?.rows ?? BASE_ROWS;
  const low = !!room?.low;
  if (cols === COLS && rows === ROWS && low === LOW) return;
  COLS = cols;
  ROWS = rows;
  LOW = low;
  ROOM_W = cols * CELL;
  ROOM_H = rows * CELL;
  WORK_X = ROOM_W / 2;
  WORK_Y = low ? ROOM_H - LOW_MARGIN : ROOM_H / 2;
}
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
/** Особая способность, клавиша Q. */
export const PRESS_SPECIAL = 16;
/** Выбор временного усиления: первое, второе, третье. */
export const PRESS_BOOST = [32, 64, 128] as const;
/** Полный заряд особой способности: то же число, что `CHARGE_MAX` в `defence-core`. */
export const CHARGE_MAX = 100;

interface Exports {
  memory: WebAssembly.Memory;
  alloc(len: number): number;
  start(ptr: number, len: number): number;
  load(ptr: number, len: number): number;
  begin(): void;
  command(ptr: number, len: number): number;
  tick(held: number, pressed: number, aimX: number, aimY: number, auto: number, drop: number): number;
  state_json(): number;
  events_json(): number;
  log_json(): number;
  digests_json(): number;
  catalog_json(): number;
  can_place(cx: number, cy: number): number;
  weapon_value(slot: number, index: number): number;
  weapon_numbers_json(slot: number): number;
  upgrades_open_json(slot: number): number;
  preview_json(wave: number): number;
  out_ptr(): number;
  steps_per_second(): number;
}

export interface Engine {
  stepsPerSecond: number;
  /** Новая партия по `Setup` (лаборатория выстрела в админке). */
  start(setup: unknown): boolean;
  /** Взять состояние партии от сервера. */
  load(state: DefenceState): boolean;
  begin(): void;
  /** Команда между волнами на месте; ответ — `ok` или слово отказа. Сервер
   *  применяет ту же команду сам, страница берёт его состояние. */
  command(cmd: DefenceCommand): string;
  /** `auto` — способности карты под управлением срабатывают сами, когда у
   *  точки мыши есть вредитель (`auto_presses` в движке). Возвращает фазу
   *  после шага: 1 — волна идёт. */
  /** `drop` — клавиша `R` (выброс оружия) в этот шаг: 1 — выбросить последнее оружие, 2 и дальше — слот (номер минус два). */
  tick(held: number, pressed: number, aimX: number, aimY: number, auto: boolean, drop?: number): number;
  state(): DefenceState | null;
  events(): DefenceEvent[];
  /** Запись нажатий идущей или только что кончившейся волны. */
  log(): DefenceWaveLog;
  /** Отпечатки состояния по секундам волны (десятичные строки); пусто, пока протокол боя выключен. */
  digests(): string[];
  /** Размер модуля в байтах: по нему в протоколе видно, какая сборка играла. */
  wasmBytes: number;
  /** Цены «Магазина» и услуг, пороги ступеней — из движка (`shop::catalog`),
   *  своей таблицы у страницы нет. */
  catalog(): Catalog;
  /** Можно ли сейчас поставить землю на клетку (`defence_core::can_place`). */
  canPlace(cx: number, cy: number): boolean;
  /** Сколько пыли даст продажа оружия из слота карты (для кнопки «Продать»). */
  weaponValue(slot: number, index: number): number;
  /** Урон оружия для карты: у предложений «Магазина» и у оружия в слотах (`weapons::numbers`). */
  weaponNumbers(slot: number): CardWeaponNumbers;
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
      start: (setup) => x.start(...put(setup)) === 1,
      load: (state) => {
        setRoom(state.room);
        return x.load(...put(state)) === 1;
      },
      begin: () => x.begin(),
      command: (cmd) => read(x.command(...put(cmd))),
      // Мышь — с шагом в 50 тысячных клетки: запись нажатий короче, а
      // автоудару (радиус 1200) такой точности хватает с запасом.
      tick: (held, pressed, aimX, aimY, auto, drop = 0) =>
        x.tick(held, pressed, Math.round(aimX / 50) * 50, Math.round(aimY / 50) * 50, auto ? 1 : 0, drop),
      state: () => {
        const st = read(x.state_json()) as DefenceState | null;
        if (st) setRoom(st.room);
        return st;
      },
      events: () => read(x.events_json()),
      log: () => read(x.log_json()),
      digests: () => read(x.digests_json()),
      wasmBytes: bytes.byteLength,
      catalog: () => {
        const raw = read(x.catalog_json()) as Omit<Catalog, 'items'> & { items: [Item, number][] };
        return { ...raw, items: Object.fromEntries(raw.items) as Record<Item, number> };
      },
      canPlace: (cx, cy) => x.can_place(cx, cy) === 1,
      weaponValue: (slot, index) => x.weapon_value(slot, index),
      weaponNumbers: (slot) => read(x.weapon_numbers_json(slot)),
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
