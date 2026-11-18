// Рисование комнаты «Обороны работы» на холсте. Только картинка: состояние
// приходит из движка, здесь ничего не решается.
//
// Картинок, которых ещё нет, заменяют заглушки (TASKS-WORK-DEFENCE.md § 5):
// пол вместо фото мастерской, картинка карты в круге вместо вырезанной
// фигурки, нарисованные силуэты вместо вредителей автора.

import {
  CELL,
  FIGHTER_RADIUS,
  PUDDLE_RADIUS,
  ROOM_H,
  ROOM_W,
  WORK_X,
  WORK_Y,
  WORK_RADIUS,
  type DefenceState,
  type Fighter,
  type Land,
  type LandKind,
  type Material,
  type Pest,
} from './engine';
import { drawMotes, type Playing, type Pose } from './motion';
import { GHOST_FOR, MUZZLE_FOR, type Fx } from './fx';
import { IMPACT_SECONDS, MUZZLE_SECONDS, drawImpact, drawMuzzle, drawProjectile } from './attackfx';
import { drawShot, type Dyn } from './dynamics';
import { TIER_COLOR, decodeWeapon, tierOf, weaponPreset } from './weaponfx';
import { drawBolt } from './bolt';
import type { FxPreset } from './types';
import { CHARGE_MAX } from './engine';

/** Шагов, сколько пыль лежит на полу: то же число, что `DROP_LIFE` в `defence-core`. */
const DROP_LIFE = 300;
import { bossBar, dropCursor, fireBeamHead, fireBeams, firePips, mirrors, queueMarks, sunBoss, workFire } from './draw-boss';

const INK = '#34251c';
const DARK = '#6f3b24';
/** Швы досок заглушки пола: темнее самого пола, чтобы доски читались. */
const FLOOR_LINE = '#a99774';
const ACCENT = '#c65f3c';
const LINE = '#d8c6b1';
const PAPER = '#f8f1e7';

/** Короткая отметка на поле: число урона, круг способности. */
export interface Flash {
  x: number;
  y: number;
  /** Секунда появления (время страницы). */
  born: number;
  kind: 'damage' | 'heal' | 'ring' | 'work' | 'combo' | 'arc' | 'flame';
  /** Цвет круга способности из пресета; нет — прежний. */
  color?: string;
  text?: string;
  radius?: number;
  /** Конец дуги цепи (`arc`): от `x`, `y` до `x2`, `y2`. */
  x2?: number;
  y2?: number;
  /** Урон числом: от него зависит размер числа на поле. */
  power?: number;
}

export interface View {
  state: DefenceState;
  /** Состояние шагом раньше: позиции между шагами берутся по доле `alpha`. */
  prev: DefenceState | null;
  alpha: number;
  /** Секунды страницы, для покачивания и отметок. */
  now: number;
  still: boolean;
  /** Пауза: баннер волны под окном паузы не рисуется. */
  paused?: boolean;
  /** Камера: центр в координатах комнаты и приближение (1 — вся комната). */
  cam?: { x: number; y: number; z: number };
  workImage: HTMLImageElement | null;
  cardImages: (HTMLImageElement | null)[];
  flashes: Flash[];
  aim: { x: number; y: number } | null;
  /** Зерно для следов на работе: одна работа — одни и те же следы. */
  markSeed: number;
  /** Отклик на удары: вспышки, сжатие, частицы, тряска. */
  fx: Fx;
  /** Вид удара карт отряда по месту в отряде; нет записи — прежний круг. */
  squadFx?: (FxPreset | undefined)[];
  /** Своя динамика выстрела у карты со сборкой; нет — общая (`fx.dyn`). */
  squadDyn?: (Dyn | null)[];
  /** Идущие движения карт (§ 11) и позы тел в это мгновение. */
  playing: Playing[];
  poses: Map<string, Pose>;
  /** Картинки автора из админки: вредители по виду и комната (`room`). Нет —
   *  заглушка. */
  pictures: Map<string, HTMLImageElement>;
  /** Земля, которую игрок ставит, и клетка под мышью: подсказка, куда встанет. */
  placing: { kind: LandKind; cx: number; cy: number; ok: boolean } | null;
  /** Шагов движка в секунду: из них считаются секунды до выхода вредителей и перезарядка. */
  sps: number;
  /** Подписи на поле: земля, «с», «дальность». */
  labels: { land: Record<string, string>; sec: string; range: string; boss: string; quench: string; special: string; specialReady: string; boostBar: string; eventSwarm: string; eventDraft: string; eventRush: string; eventIn: string };
}

export const FLASH_SECONDS = 0.9;

export function draw(ctx: CanvasRenderingContext2D, width: number, height: number, v: View) {
  const k = width / ROOM_W;
  ctx.save();
  ctx.clearRect(0, 0, width, height);
  ctx.scale(k, k);
  const zoom = v.fx.zoom(v.now);
  if (zoom !== 1) {
    ctx.translate(ROOM_W / 2, ROOM_H / 2);
    ctx.scale(zoom, zoom);
    ctx.translate(-ROOM_W / 2, -ROOM_H / 2);
  }
  const sh = v.fx.shakeOffset();
  if (sh.x || sh.y || sh.rot) {
    ctx.translate(ROOM_W / 2, ROOM_H / 2);
    ctx.rotate(sh.rot);
    ctx.scale(sh.scale, sh.scale);
    ctx.translate(-ROOM_W / 2 + sh.x, -ROOM_H / 2 + sh.y);
  }
  // Мир рисуется через камеру; шкалы и баннеры — после, в координатах экрана.
  const cam = v.cam ?? { x: ROOM_W / 2, y: ROOM_H / 2, z: 1 };
  ctx.save();
  ctx.translate(ROOM_W / 2, ROOM_H / 2);
  ctx.scale(cam.z, cam.z);
  ctx.translate(-cam.x, -cam.y);
  floor(ctx, v.pictures.get('room'));
  if (cam.z < 1) {
    // Комната мельче сцены: рамка показывает её край.
    ctx.strokeStyle = FLOOR_LINE;
    ctx.lineWidth = 30;
    ctx.strokeRect(0, 0, ROOM_W, ROOM_H);
  }
  if (v.fx.flags.ambient && !v.still) ambient(ctx, v);
  windLayer(ctx, v);
  puddles(ctx, v);
  entryStrips(ctx, v);
  spawnWarnings(ctx, v);
  for (const l of v.state.lands) land(ctx, l, k, v.labels.land[l.kind]);
  piles(ctx, v);
  weaponZones(ctx, v);
  weaponPiles(ctx, v);
  if (v.placing) placing(ctx, v.placing, k);
  for (const p of v.state.pests) if (p.kind === 'sunbeam') beam(ctx, p, v);
  fireBeams(ctx, v);
  work(ctx, v);
  workFire(ctx, v, k);
  const prevPests = new Map(v.prev?.pests.map((p) => [p.id, p]) ?? []);
  // Вредители, павшие вредители и карты рисуются по вертикали: нижний поверх.
  const bodies: { y: number; run: () => void }[] = [];
  const aimed = aimedPest(v);
  for (const p of v.state.pests) {
    const pos = lerpPos(prevPests.get(p.id), p, v.alpha);
    bodies.push({
      y: pos.y,
      run: () => {
        if (p.id === aimed) aimRing(ctx, p, pos, v);
        pest(ctx, p, pos, v, k);
      },
    });
  }
  for (const g of v.fx.ghosts) {
    const age = (v.now - g.born) / GHOST_FOR;
    bodies.push({ y: g.y, run: () => pest(ctx, g.pest, { x: g.x, y: g.y, moving: false }, v, k, age) });
  }
  v.state.squad.forEach((f, i) => {
    const pos = lerpPos(v.prev?.squad[i], f, v.alpha);
    bodies.push({ y: pos.y, run: () => fighter(ctx, f, pos, v, i === v.state.control, k) });
  });
  if (v.fx.flags.depth) bodies.sort((a, b) => a.y - b.y);
  for (const b of bodies) b.run();
  shots(ctx, v);
  mirrors(ctx, v, (f) => lerpPos(v.prev?.squad[f.slot], f, v.alpha));
  drawMotes(ctx, v.playing, v.now, ROOM_W, ROOM_H);
  muzzles(ctx, v);
  particles(ctx, v);
  // Здоровье работы и огонь поверх тел: числа не закрывают вредители.
  workBar(ctx, v, k);
  firePips(ctx, v);
  entryMarks(ctx, v, k);
  queueMarks(ctx, v, k);
  flashes(ctx, v, k);
  if (v.aim && v.state.phase === 'fighting' && !dropCursor(ctx, v)) {
    ctx.strokeStyle = ACCENT;
    ctx.lineWidth = 1.5 / k;
    ctx.beginPath();
    ctx.arc(v.aim.x, v.aim.y, 180, 0, Math.PI * 2);
    ctx.moveTo(v.aim.x - 300, v.aim.y);
    ctx.lineTo(v.aim.x + 300, v.aim.y);
    ctx.moveTo(v.aim.x, v.aim.y - 300);
    ctx.lineTo(v.aim.x, v.aim.y + 300);
    ctx.stroke();
  }
  ctx.restore();
  bossBar(ctx, v, k);
  lowHealth(ctx, v);
  workDanger(ctx, v);
  chargeBar(ctx, v, k);
  weaponSlots(ctx, v, k);
  offscreenMarks(ctx, v, cam, k);
  bannerLayer(ctx, v);
  ctx.restore();
}

/** Вредители и работа за краем кадра: точки на границе экрана, чтобы приближение не прятало угрозу. */
function offscreenMarks(ctx: CanvasRenderingContext2D, v: View, cam: { x: number; y: number; z: number }, k: number) {
  if (cam.z <= 1.02 || v.state.phase !== 'fighting') return;
  const inset = 330;
  const to = (x: number, y: number) => ({ x: ROOM_W / 2 + (x - cam.x) * cam.z, y: ROOM_H / 2 + (y - cam.y) * cam.z });
  const edge = (p: { x: number; y: number }) => {
    const inside = p.x >= inset && p.x <= ROOM_W - inset && p.y >= inset && p.y <= ROOM_H - inset;
    return inside ? null : { x: Math.max(inset, Math.min(ROOM_W - inset, p.x)), y: Math.max(inset, Math.min(ROOM_H - inset, p.y)) };
  };
  ctx.save();
  ctx.fillStyle = '#b0392b';
  ctx.strokeStyle = PAPER;
  ctx.lineWidth = 40;
  let n = 0;
  for (const p of v.state.pests) {
    if (p.hp <= 0 || p.kind === 'sunbeam' || p.kind === 'fireBeam' || n >= 60) continue;
    const e = edge(to(p.x, p.y));
    if (!e) continue;
    n++;
    const r = p.kind === 'cat' || p.kind === 'sunBoss' ? 150 : 85;
    ctx.globalAlpha = 0.75;
    ctx.beginPath();
    ctx.arc(e.x, e.y, r, 0, Math.PI * 2);
    ctx.stroke();
    ctx.fill();
  }
  // Оружие на полу за краем: цветная точка со знаком уровня, чтобы за ним можно было сбегать.
  for (const d of v.state.weaponDrops ?? []) {
    const e = edge(to(d.x, d.y));
    if (!e) continue;
    ctx.globalAlpha = d.left < 90 && !v.still ? (Math.sin(v.now * 18) > 0 ? 1 : 0.3) : 1;
    ctx.fillStyle = WEAPON_LOOK[d.kind]?.color ?? '#7a4b2a';
    ctx.strokeStyle = TIER_COLOR[tierOf(d.kind)];
    ctx.beginPath();
    ctx.arc(e.x, e.y, 120 + d.level * 20, 0, Math.PI * 2);
    ctx.stroke();
    ctx.fill();
  }
  ctx.fillStyle = '#b0392b';
  ctx.globalAlpha = 1;
  // Работа за краем: полоса здоровья на границе, на стороне, где она лежит.
  const w = edge(to(WORK_X, WORK_Y));
  if (w) {
    const share = Math.max(0, v.state.work.hp / v.state.work.maxHp);
    const fs = Math.max(210, 10 / k);
    ctx.globalAlpha = 1;
    ctx.font = `700 ${fs}px Inter, system-ui, sans-serif`;
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';
    const text = `${Math.ceil(share * 100)}%`;
    const bw = ctx.measureText(text).width + fs * 1.4;
    ctx.fillStyle = PAPER;
    roundRect(ctx, w.x - bw / 2, w.y - fs, bw, fs * 2, fs);
    ctx.fill();
    ctx.strokeStyle = share < 0.4 ? '#b0392b' : DARK;
    ctx.lineWidth = 30;
    ctx.stroke();
    ctx.fillStyle = share < 0.4 ? '#b0392b' : DARK;
    ctx.fillText(text, w.x, w.y);
  }
  ctx.restore();
}

function pose(ctx: CanvasRenderingContext2D, p: Pose | undefined) {
  if (!p) return;
  ctx.translate(p.dx, p.dy);
  if (p.rot) ctx.rotate(p.rot);
  if (p.scale !== 1) ctx.scale(p.scale, p.scale);
  ctx.globalAlpha *= p.alpha;
  if (p.filter) ctx.filter = p.filter;
}

function lerpPos(a: { x: number; y: number } | undefined, b: { x: number; y: number }, t: number) {
  if (!a) return { x: b.x, y: b.y, moving: false };
  return { x: a.x + (b.x - a.x) * t, y: a.y + (b.y - a.y) * t, moving: a.x !== b.x || a.y !== b.y };
}

/** Фото комнаты из админки; пока его нет — заглушка: доски пола и четыре входа. */
function floor(ctx: CanvasRenderingContext2D, room: HTMLImageElement | undefined) {
  if (room?.complete && room.naturalWidth) {
    ctx.drawImage(room, 0, 0, ROOM_W, ROOM_H);
    return;
  }
  ctx.fillStyle = '#cdbc9c';
  ctx.fillRect(0, 0, ROOM_W, ROOM_H);
  for (let y = 0; y < ROOM_H; y += 1000) {
    ctx.fillStyle = (y / 1000) % 2 ? '#c6b491' : '#d2c2a3';
    ctx.fillRect(0, y, ROOM_W, 1000);
    ctx.fillStyle = FLOOR_LINE;
    ctx.fillRect(0, y, ROOM_W, 30);
    const shift = ((y / 1000) % 3) * 1700;
    for (let x = shift; x < ROOM_W; x += 5200) ctx.fillRect(x, y, 30, 1000);
  }
  ctx.fillStyle = DARK;
  ctx.globalAlpha = 0.55;
  ctx.fillRect(ROOM_W / 2 - 900, 0, 1800, 160); // дверь
  ctx.fillRect(ROOM_W - 160, WORK_Y - 900, 160, 1800); // окно
  ctx.fillRect(ROOM_W / 2 - 900, ROOM_H - 160, 1800, 160); // щель
  ctx.fillRect(0, WORK_Y - 900, 160, 1800); // труба
  ctx.globalAlpha = 1;
}

function work(ctx: CanvasRenderingContext2D, v: View) {
  const size = WORK_RADIUS * 2.6;
  const x = WORK_X - size / 2;
  const y = WORK_Y - size / 2;
  ctx.save();
  ctx.shadowColor = 'rgba(52,37,28,0.35)';
  ctx.shadowBlur = 220;
  ctx.shadowOffsetY = 80;
  ctx.fillStyle = PAPER;
  roundRect(ctx, x - 70, y - 70, size + 140, size + 140, 120);
  ctx.fill();
  ctx.restore();
  ctx.save();
  roundRect(ctx, x, y, size, size, 90);
  ctx.clip();
  if (v.workImage?.complete && v.workImage.naturalWidth) {
    const img = v.workImage;
    const s = Math.min(img.naturalWidth, img.naturalHeight);
    ctx.drawImage(img, (img.naturalWidth - s) / 2, (img.naturalHeight - s) / 2, s, s, x, y, size, size);
  } else {
    ctx.fillStyle = LINE;
    ctx.fillRect(x, y, size, size);
  }
  // Следы рисуются поверх фото; само фото не меняется.
  marks(ctx, v.state.work.material, v.fx.workMarks(v.now, v.state.work.marks), x, y, size, v.markSeed);
  const sh = v.fx.shineAge(v.now);
  if (sh !== null) {
    // Блик починки: светлая полоса проходит по работе наискосок.
    const cx = x - size * 0.3 + sh * size * 1.6;
    const g = ctx.createLinearGradient(cx - size * 0.25, y, cx + size * 0.25, y + size * 0.3);
    g.addColorStop(0, 'rgba(255,255,255,0)');
    g.addColorStop(0.5, 'rgba(255,255,255,0.7)');
    g.addColorStop(1, 'rgba(255,255,255,0)');
    ctx.fillStyle = g;
    ctx.fillRect(x, y, size, size);
  }
  ctx.restore();
  const danger = v.state.work.maxHp > 0 && v.state.work.hp > 0 && v.state.work.hp / v.state.work.maxHp <= WORK_DANGER;
  ctx.strokeStyle = danger ? '#c81e1e' : DARK;
  ctx.lineWidth = danger ? 70 : 40;
  if (danger) {
    ctx.shadowColor = 'rgba(200,30,30,0.8)';
    ctx.shadowBlur = v.still ? 160 : 120 + Math.sin(v.now * 6) * 80;
  }
  roundRect(ctx, x, y, size, size, 90);
  ctx.stroke();
  ctx.shadowBlur = 0;
  // Удар по работе: красная рамка на треть секунды.
  const hit = v.flashes.find((f) => f.kind === 'work' && v.now >= f.born && v.now - f.born < 0.35);
  if (hit) {
    ctx.save();
    ctx.globalAlpha = 1 - (v.now - hit.born) / 0.35;
    ctx.strokeStyle = '#b0392b';
    ctx.lineWidth = 140;
    roundRect(ctx, x - 40, y - 40, size + 80, size + 80, 110);
    ctx.stroke();
    ctx.restore();
  }
}

/** Здоровье работы: полоса под ней самой и число. */
function workBar(ctx: CanvasRenderingContext2D, v: View, k: number) {
  const size = WORK_RADIUS * 2.6;
  const w = size + 140;
  const h = Math.max(190, 9 / k);
  const x = WORK_X - w / 2;
  const y = WORK_Y - size / 2 - 220 - h;
  const share = Math.max(0, v.state.work.hp / v.state.work.maxHp);
  ctx.save();
  ctx.fillStyle = PAPER;
  roundRect(ctx, x - 35, y - 35, w + 70, h + 70, h / 2 + 35);
  ctx.fill();
  ctx.fillStyle = 'rgba(52,37,28,0.22)';
  roundRect(ctx, x, y, w, h, h / 2);
  ctx.fill();
  if (share > 0) {
    ctx.fillStyle = '#b0392b';
    roundRect(ctx, x, y, Math.max(h, w * share), h, h / 2);
    ctx.fill();
  }
  ctx.textAlign = 'center';
  ctx.textBaseline = 'bottom';
  ctx.font = `700 ${Math.max(300, 12 / k)}px Inter, system-ui, sans-serif`;
  ctx.lineWidth = 4 / k;
  ctx.strokeStyle = PAPER;
  ctx.fillStyle = INK;
  const text = `${v.state.work.hp} / ${v.state.work.maxHp}`;
  ctx.strokeText(text, WORK_X, y - 60);
  ctx.fillText(text, WORK_X, y - 60);
  ctx.restore();
}

/** Стороны, откуда ещё выйдут вредители, и шаг выхода ближайшего из них. */
function upcoming(v: View) {
  const sides = new Map<string, number>();
  // Хард: у группы своё место в комнате (`x`), у входа её не ждут.
  for (const s of v.state.spawns) if (s.x === undefined) sides.set(s.side, Math.min(sides.get(s.side) ?? Infinity, s.at));
  return sides;
}

/** Хард: место, где через секунду-другую выйдет группа. Кольцо сжимается к месту и краснеет;
 *  за `spawnWarn` шагов до выхода его видно, раньше нет. */
function spawnWarnings(ctx: CanvasRenderingContext2D, v: View) {
  const warn = v.state.spawnWarn ?? 0;
  if (!warn || v.state.phase !== 'fighting') return;
  const pulse = v.still ? 1 : 0.7 + Math.sin(v.now * 9) * 0.3;
  ctx.save();
  ctx.strokeStyle = '#b0392b';
  ctx.fillStyle = '#b0392b';
  ctx.lineWidth = 55;
  for (const sp of v.state.spawns) {
    if (!sp.warn || sp.x === undefined || sp.y === undefined) continue;
    const left = sp.at - v.state.tick;
    if (left <= 0 || left > warn) continue;
    const share = left / warn;
    ctx.globalAlpha = (0.3 + 0.55 * (1 - share)) * pulse;
    ctx.beginPath();
    ctx.arc(sp.x, sp.y, 480 + 900 * share, 0, Math.PI * 2);
    ctx.stroke();
    ctx.globalAlpha = (0.12 + 0.25 * (1 - share)) * pulse;
    ctx.beginPath();
    ctx.arc(sp.x, sp.y, 480, 0, Math.PI * 2);
    ctx.fill();
  }
  ctx.restore();
}

/** Вход, из которого придут вредители, горит красным. */
function entryStrips(ctx: CanvasRenderingContext2D, v: View) {
  if (v.state.phase !== 'fighting' && v.state.phase !== 'ready') return;
  const pulse = v.still ? 1 : 0.65 + Math.sin(v.now * 5) * 0.35;
  ctx.fillStyle = '#b0392b';
  ctx.globalAlpha = pulse;
  for (const side of upcoming(v).keys()) {
    if (side === 'top') ctx.fillRect(ROOM_W / 2 - 900, 0, 1800, 160);
    else if (side === 'right') ctx.fillRect(ROOM_W - 160, WORK_Y - 900, 160, 1800);
    else if (side === 'bottom') ctx.fillRect(ROOM_W / 2 - 900, ROOM_H - 160, 1800, 160);
    else ctx.fillRect(0, WORK_Y - 900, 160, 1800);
  }
  ctx.globalAlpha = 1;
}

/** Малая отметка у входа: секунды до ближайшего вредителя с этой стороны.
 *  Стоит сбоку от места выхода, чтобы не закрывать его; кто и сколько — в ленте над комнатой. */
function entryMarks(ctx: CanvasRenderingContext2D, v: View, k: number) {
  if (v.state.phase !== 'fighting') return;
  const fs = Math.max(210, 9 / k);
  ctx.save();
  ctx.font = `700 ${fs}px Inter, system-ui, sans-serif`;
  ctx.textAlign = 'center';
  ctx.textBaseline = 'middle';
  for (const [side, at] of upcoming(v)) {
    const secs = Math.max(0, Math.ceil((at - v.state.tick) / v.sps));
    const text = v.labels.sec.replace('{n}', String(secs));
    const w = ctx.measureText(text).width + fs * 1.2;
    const h = fs * 1.7;
    const horizontal = side === 'top' || side === 'bottom';
    const x = horizontal ? ROOM_W / 2 + 1500 : side === 'left' ? 260 + w / 2 : ROOM_W - 260 - w / 2;
    const y = horizontal ? (side === 'top' ? 260 + h / 2 : ROOM_H - 260 - h / 2) : WORK_Y + 1250;
    ctx.globalAlpha = 0.9;
    ctx.fillStyle = '#b0392b';
    roundRect(ctx, x - w / 2, y - h / 2, w, h, h / 2);
    ctx.fill();
    ctx.globalAlpha = 1;
    ctx.fillStyle = '#fffaf2';
    ctx.fillText(text, x, y + fs * 0.05);
  }
  ctx.restore();
}

/** Следы урона по материалу, три ступени. Места следов — из зерна работы, и
 *  каждая ступень добавляет новые, не трогая прежних. */
export function marks(ctx: CanvasRenderingContext2D, m: Material, stage: number, x: number, y: number, size: number, seed: number) {
  if (stage <= 0.01) return;
  // Грязь темнеет с каждой ступенью; ступень между двумя целыми проступает плавно.
  ctx.fillStyle = `rgba(60,40,24,${0.08 * stage})`;
  ctx.fillRect(x, y, size, size);
  const whole = Math.floor(stage + 1e-6);
  let r = seed >>> 0 || 1;
  const rand = () => {
    r ^= r << 13;
    r ^= r >>> 17;
    r ^= r << 5;
    return ((r >>> 0) % 10_000) / 10_000;
  };
  const per = 6;
  for (let i = 0; i < Math.ceil(stage * per - 1e-6); i++) {
    const px = x + size * (0.12 + rand() * 0.76);
    const py = y + size * (0.12 + rand() * 0.76);
    const s = size * (0.04 + rand() * 0.05);
    const turn = rand() * Math.PI;
    ctx.save();
    ctx.globalAlpha = i < whole * per ? 1 : Math.max(0, stage - whole);
    ctx.translate(px, py);
    ctx.rotate(turn);
    if (m === 'cloth') {
      // Проеденные дырки: тёмная середина и светлый неровный край.
      ctx.fillStyle = 'rgba(248,241,231,0.85)';
      blob(ctx, s * 1.25, rand);
      ctx.fillStyle = 'rgba(30,20,14,0.88)';
      blob(ctx, s, rand);
    } else if (m === 'ceramic' || m === 'resin') {
      // Сколы и трещины.
      ctx.strokeStyle = 'rgba(30,20,14,0.8)';
      ctx.lineWidth = size * 0.008;
      ctx.beginPath();
      ctx.moveTo(-s * 2, 0);
      for (let j = 1; j <= 5; j++) ctx.lineTo(-s * 2 + (s * 4 * j) / 5, (rand() - 0.5) * s);
      ctx.stroke();
      ctx.fillStyle = 'rgba(248,241,231,0.8)';
      blob(ctx, s * 0.5, rand);
    } else {
      // Ржавчина, сырость, следы зубов: пятно.
      ctx.fillStyle = m === 'metal' ? 'rgba(140,62,26,0.6)' : 'rgba(60,40,24,0.55)';
      blob(ctx, s * 1.4, rand);
    }
    ctx.restore();
  }
}

function blob(ctx: CanvasRenderingContext2D, r: number, rand: () => number) {
  ctx.beginPath();
  const n = 9;
  for (let i = 0; i <= n; i++) {
    const a = (i / n) * Math.PI * 2;
    const rr = r * (0.7 + rand() * 0.5);
    if (i === 0) ctx.moveTo(Math.cos(a) * rr, Math.sin(a) * rr);
    else ctx.lineTo(Math.cos(a) * rr, Math.sin(a) * rr);
  }
  ctx.closePath();
  ctx.fill();
}

function bar(ctx: CanvasRenderingContext2D, x: number, y: number, w: number, share: number, k: number) {
  const h = Math.max(90, 5 / k);
  ctx.fillStyle = 'rgba(52,37,28,0.55)';
  ctx.fillRect(x - w / 2, y, w, h);
  ctx.fillStyle = share > 2 / 3 ? '#5f8a3a' : share > 1 / 3 ? '#c99a2e' : '#b0392b';
  ctx.fillRect(x - w / 2, y, w * Math.max(0, share), h);
}

function fighter(
  ctx: CanvasRenderingContext2D,
  f: Fighter,
  pos: { x: number; y: number; moving: boolean },
  v: View,
  controlled: boolean,
  k: number,
) {
  const r = FIGHTER_RADIUS * 1.25;
  const img = v.cardImages[f.slot];
  ctx.save();
  ctx.translate(pos.x, pos.y);
  if (controlled && !f.fallen && v.aim) {
    // Дальность — только у карты под управлением и пока мышь на поле: она нужна для прицела.
    ctx.strokeStyle = 'rgba(209,154,31,0.55)';
    ctx.lineWidth = 1.8 / k;
    ctx.setLineDash([12 / k, 10 / k]);
    ctx.beginPath();
    ctx.arc(0, 0, f.radius, 0, Math.PI * 2);
    ctx.stroke();
    ctx.setLineDash([]);
  }
  // Покачивание и наклон на ходу (§ 0: движение вырезанной фигурки). Без
  // движения — при prefers-reduced-motion.
  if (pos.moving && !v.still && !f.fallen) ctx.rotate(Math.sin(v.now * 12 + f.slot) * 0.08);
  const fp = f.fallen ? null : v.fx.pose(`f${f.slot}`, v.now);
  if (fp) {
    ctx.translate(fp.dx, fp.dy);
    ctx.scale(fp.sx, fp.sy);
  }
  ctx.globalAlpha = f.fallen ? 0.35 : 1;
  if (!f.fallen) pose(ctx, v.poses.get(`f${f.slot}`));
  ctx.fillStyle = 'rgba(52,37,28,0.25)';
  ctx.beginPath();
  ctx.ellipse(0, r * 0.9, r * 0.9, r * 0.3, 0, 0, Math.PI * 2);
  ctx.fill();
  ctx.save();
  ctx.beginPath();
  ctx.arc(0, 0, r, 0, Math.PI * 2);
  ctx.clip();
  if (img?.complete && img.naturalWidth) {
    const s = Math.min(img.naturalWidth, img.naturalHeight);
    ctx.drawImage(img, (img.naturalWidth - s) / 2, 0, s, s, -r, -r, r * 2, r * 2);
  } else {
    ctx.fillStyle = LINE;
    ctx.fillRect(-r, -r, r * 2, r * 2);
  }
  if (fp && fp.flash > 0) {
    ctx.globalAlpha = fp.flash;
    ctx.fillStyle = '#fff';
    ctx.fillRect(-r, -r, r * 2, r * 2);
    ctx.globalAlpha = 1;
  }
  ctx.restore();
  ctx.lineWidth = controlled ? 110 : 60;
  ctx.strokeStyle = controlled ? ACCENT : DARK;
  ctx.beginPath();
  ctx.arc(0, 0, r, 0, Math.PI * 2);
  ctx.stroke();
  if (f.shield > 0) {
    ctx.setLineDash([140, 110]);
    ctx.lineWidth = 50;
    ctx.strokeStyle = '#3f6c8c';
    ctx.beginPath();
    ctx.arc(0, 0, r + 140, 0, Math.PI * 2);
    ctx.stroke();
    ctx.setLineDash([]);
  }
  ctx.restore();
  if (f.fallen) {
    ctx.strokeStyle = INK;
    ctx.lineWidth = 70;
    ctx.beginPath();
    ctx.moveTo(pos.x - 250, pos.y - 250);
    ctx.lineTo(pos.x + 250, pos.y + 250);
    ctx.moveTo(pos.x + 250, pos.y - 250);
    ctx.lineTo(pos.x - 250, pos.y + 250);
    ctx.stroke();
    return;
  }
  bar(ctx, pos.x, pos.y - r - 220, r * 2, f.hp / f.maxHp, k);
  if (controlled) {
    // Треугольник над картой под управлением.
    ctx.fillStyle = '#d19a1f';
    ctx.strokeStyle = PAPER;
    ctx.lineWidth = 40;
    const ty = pos.y - r - 360;
    ctx.beginPath();
    ctx.moveTo(pos.x - 170, ty - 260);
    ctx.lineTo(pos.x + 170, ty - 260);
    ctx.lineTo(pos.x, ty);
    ctx.closePath();
    ctx.stroke();
    ctx.fill();
  }
}

/** Размер вредителя на поле, в единицах комнаты. */
const PEST_SIZE: Record<string, number> = { mouse: 650, moth: 750, damp: 900, sunbeam: 700, cat: 1500, thief: 600, alpha: 1100, queen: 1200 };
/** Заглушки вредителей рисуются крупнее: это самое важное на поле. */
const PEST_SCALE = 1.15;

/** Вредитель: фото автора, если загружено в админке, иначе заглушка. */
function pest(ctx: CanvasRenderingContext2D, p: Pest, pos: { x: number; y: number; moving: boolean }, v: View, k: number, ghostAge?: number) {
  const body = p.kind !== 'sunbeam' && p.kind !== 'fireBeam' && p.kind !== 'sunBoss';
  const fp = ghostAge === undefined ? v.fx.pose(`p${p.id}`, v.now) : null;
  const wind = ghostAge === undefined && v.fx.flags.wind && (p.windup ?? 0) > 0 ? 1 - (p.windup ?? 0) / WINDUP_STEPS : 0;
  if (v.fx.flags.depth && body) {
    // Тень под вредителем.
    const w = (PEST_SIZE[p.kind] ?? 700) * 0.42;
    ctx.save();
    ctx.globalAlpha = ghostAge === undefined ? 1 : 1 - ghostAge;
    ctx.fillStyle = 'rgba(52,37,28,0.22)';
    ctx.beginPath();
    ctx.ellipse(pos.x, pos.y + w * 0.85, w, w * 0.32, 0, 0, Math.PI * 2);
    ctx.fill();
    ctx.restore();
  }
  ctx.save();
  ctx.translate(pos.x, pos.y);
  if (ghostAge !== undefined) {
    // Гибель: тает, уменьшается и крутится.
    ctx.globalAlpha = Math.max(0, 1 - ghostAge);
    ctx.rotate(ghostAge * 1.2);
    ctx.scale(1 - ghostAge * 0.5, 1 - ghostAge * 0.5);
  }
  if (fp) {
    ctx.translate(fp.dx, fp.dy);
    ctx.scale(fp.sx, fp.sy);
  }
  if (ghostAge === undefined && pos.moving && !v.still && v.fx.flags.depth && (p.kind === 'mouse' || p.kind === 'thief' || p.kind === 'alpha' || p.kind === 'damp' || p.kind === 'cat')) {
    // Шаги: подпрыгивание на ходу, у кота ниже и реже.
    const big = p.kind === 'cat';
    ctx.translate(0, -Math.abs(Math.sin(v.now * (big ? 8 : 13) + p.id)) * (big ? 45 : 75));
  }
  if (wind > 0) {
    // Замах: отходит от цели и сжимается, как перед прыжком.
    const a = awayFromTarget(v.state, p);
    ctx.translate(a.x * 130 * wind, a.y * 130 * wind);
    ctx.scale(1 + 0.18 * wind, 1 - 0.18 * wind);
  }
  pose(ctx, v.poses.get(`p${p.id}`));
  // Шустрая мельче, крупная заметно больше: по размеру видно, кто как себя поведёт.
  const vs = p.variant === 1 ? 0.78 : p.variant === 2 ? 1.4 : 1;
  if (vs !== 1) ctx.scale(vs, vs);
  const pic = v.pictures.get(p.kind);
  const drawn = !!(pic?.complete && pic.naturalWidth);
  // Заглушки крупнее и темнее пола, со светлым ободком: вредитель виден сразу.
  if (!drawn && p.kind !== 'sunbeam' && p.kind !== 'fireBeam' && p.kind !== 'sunBoss') ctx.scale(PEST_SCALE, PEST_SCALE);
  if (pic?.complete && pic.naturalWidth) {
    const w = PEST_SIZE[p.kind] ?? 700;
    const h = (w * pic.naturalHeight) / pic.naturalWidth;
    if (pos.moving && !v.still) ctx.rotate(Math.sin(v.now * 10 + p.id) * 0.06);
    if (body) {
      // Светлый ободок: вредитель виден на любом полу, даже когда их десятки.
      // Ободок по разновидности: шустрая — тёплый, крупная — красный, обычная — светлый.
      ctx.shadowColor = p.variant === 1 ? 'rgba(255,196,80,0.98)' : p.variant === 2 ? 'rgba(214,72,52,0.95)' : 'rgba(255,248,232,0.95)';
      ctx.shadowBlur = 34;
    }
    ctx.drawImage(pic, -w / 2, -h / 2, w, h);
  } else if (p.kind === 'sunBoss') {
    sunBoss(ctx, v, p);
  } else if (p.kind === 'fireBeam') {
    fireBeamHead(ctx);
  } else if (p.kind === 'sunbeam') {
    // Голова луча — пятно света на полу; сам луч рисует `beam`.
    const glow = ctx.createRadialGradient(0, 0, 40, 0, 0, 520);
    glow.addColorStop(0, 'rgba(255,236,170,0.95)');
    glow.addColorStop(1, 'rgba(255,220,120,0)');
    ctx.fillStyle = glow;
    ctx.beginPath();
    ctx.arc(0, 0, 520, 0, Math.PI * 2);
    ctx.fill();
  } else if (p.kind === 'damp') {
    ctx.fillStyle = '#34566e';
    ctx.strokeStyle = PAPER;
    ctx.lineWidth = 70;
    ctx.beginPath();
    ctx.moveTo(0, -420);
    ctx.bezierCurveTo(260, -120, 360, 140, 0, 330);
    ctx.bezierCurveTo(-360, 140, -260, -120, 0, -420);
    ctx.stroke();
    ctx.fill();
    ctx.fillStyle = 'rgba(220,235,240,0.6)';
    ctx.beginPath();
    ctx.ellipse(-90, -40, 60, 110, -0.4, 0, Math.PI * 2);
    ctx.fill();
  } else if (p.kind === 'mouse' || p.kind === 'thief' || p.kind === 'alpha') {
    // Вор — рыжий, вожак — крупный и тёмный; у остальных мышь.
    const body = p.kind === 'alpha' ? '#241631' : p.kind === 'thief' ? '#7a4a24' : '#3b2848';
    if (p.kind === 'alpha') ctx.scale(1.7, 1.7);
    ctx.strokeStyle = PAPER;
    ctx.lineWidth = 80;
    ctx.beginPath();
    ctx.ellipse(0, 0, 300, 200, 0, 0, Math.PI * 2);
    ctx.moveTo(-70, -170);
    ctx.arc(-160, -170, 90, 0, Math.PI * 2);
    ctx.moveTo(250, -170);
    ctx.arc(160, -170, 90, 0, Math.PI * 2);
    ctx.stroke();
    ctx.fillStyle = body;
    ctx.beginPath();
    ctx.ellipse(0, 0, 300, 200, 0, 0, Math.PI * 2);
    ctx.fill();
    ctx.beginPath();
    ctx.arc(-160, -170, 90, 0, Math.PI * 2);
    ctx.arc(160, -170, 90, 0, Math.PI * 2);
    ctx.fill();
    ctx.strokeStyle = body;
    ctx.lineWidth = 40;
    ctx.beginPath();
    ctx.moveTo(0, 190);
    ctx.quadraticCurveTo(160, 380, 40, 480);
    ctx.stroke();
    if (p.kind === 'alpha') {
      // Корона вожака.
      ctx.fillStyle = '#d19a1f';
      ctx.beginPath();
      ctx.moveTo(-150, -230);
      ctx.lineTo(-100, -420);
      ctx.lineTo(-40, -300);
      ctx.lineTo(0, -440);
      ctx.lineTo(40, -300);
      ctx.lineTo(100, -420);
      ctx.lineTo(150, -230);
      ctx.closePath();
      ctx.fill();
    }
  } else if (p.kind === 'moth' || p.kind === 'queen') {
    if (p.kind === 'queen') ctx.scale(1.7, 1.7);
    const flap = v.still ? 1 : 0.75 + Math.abs(Math.sin(v.now * 18 + p.id)) * 0.35;
    ctx.fillStyle = '#4a3358';
    ctx.strokeStyle = PAPER;
    ctx.lineWidth = 45;
    for (const side of [-1, 1]) {
      ctx.beginPath();
      ctx.moveTo(0, 0);
      ctx.quadraticCurveTo(side * 380 * flap, -300, side * 330 * flap, 120);
      ctx.closePath();
      ctx.fill();
      ctx.stroke();
    }
    ctx.fillStyle = '#2c1d36';
    ctx.beginPath();
    ctx.ellipse(0, 0, 70, 220, 0, 0, Math.PI * 2);
    ctx.fill();
    if (p.kind === 'queen') {
      // Золотые полосы на крыльях и корона.
      ctx.strokeStyle = '#d19a1f';
      ctx.lineWidth = 30;
      for (const side of [-1, 1]) {
        ctx.beginPath();
        ctx.moveTo(side * 90, -40);
        ctx.lineTo(side * 270 * flap, -10);
        ctx.stroke();
      }
      ctx.fillStyle = '#d19a1f';
      ctx.beginPath();
      ctx.moveTo(-70, -200);
      ctx.lineTo(-40, -320);
      ctx.lineTo(0, -240);
      ctx.lineTo(40, -320);
      ctx.lineTo(70, -200);
      ctx.closePath();
      ctx.fill();
    }
  } else {
    ctx.fillStyle = '#2f2622';
    ctx.strokeStyle = PAPER;
    ctx.lineWidth = 90;
    ctx.beginPath();
    ctx.ellipse(0, 0, 700, 520, 0, 0, Math.PI * 2);
    ctx.stroke();
    ctx.fill();
    ctx.beginPath();
    ctx.moveTo(-480, -280);
    ctx.lineTo(-380, -720);
    ctx.lineTo(-140, -420);
    ctx.moveTo(480, -280);
    ctx.lineTo(380, -720);
    ctx.lineTo(140, -420);
    ctx.fill();
    ctx.fillStyle = '#d8b33a';
    ctx.beginPath();
    ctx.arc(-200, -120, 70, 0, Math.PI * 2);
    ctx.arc(200, -120, 70, 0, Math.PI * 2);
    ctx.fill();
  }
  if (p.slowLeft > 0) {
    ctx.setLineDash([80, 80]);
    ctx.strokeStyle = '#3f6c8c';
    ctx.lineWidth = 40;
    ctx.beginPath();
    ctx.arc(0, 0, p.kind === 'cat' ? 820 : 420, 0, Math.PI * 2);
    ctx.stroke();
    ctx.setLineDash([]);
  }
  if (fp && fp.flash > 0 && body) {
    // Белая вспышка поверх: картинка автора — её закрашенная копия, заглушка — овал.
    ctx.globalAlpha *= fp.flash;
    if (drawn && pic) {
      const w = PEST_SIZE[p.kind] ?? 700;
      ctx.drawImage(tinted(pic), -w / 2, -(w * pic.naturalHeight) / pic.naturalWidth / 2, w, (w * pic.naturalHeight) / pic.naturalWidth);
    } else {
      ctx.fillStyle = '#fff';
      ctx.beginPath();
      ctx.ellipse(0, 0, (PEST_SIZE[p.kind] ?? 700) * 0.42, (PEST_SIZE[p.kind] ?? 700) * 0.34, 0, 0, Math.PI * 2);
      ctx.fill();
    }
  }
  ctx.restore();
  if (wind > 0) {
    // Красный круг вокруг замахнувшегося: сейчас будет удар.
    ctx.save();
    ctx.strokeStyle = '#b0392b';
    ctx.globalAlpha = 0.3 + 0.5 * wind;
    ctx.lineWidth = 50;
    ctx.beginPath();
    ctx.arc(pos.x, pos.y, (PEST_SIZE[p.kind] ?? 700) * (0.75 - 0.25 * wind), 0, Math.PI * 2);
    ctx.stroke();
    ctx.restore();
  }
  if (ghostAge !== undefined) return;
  if ((p.loot ?? 0) > 0) {
    // Вор несёт пыль: золотая точка над ним.
    ctx.save();
    ctx.fillStyle = '#d19a1f';
    ctx.strokeStyle = PAPER;
    ctx.lineWidth = 30;
    ctx.beginPath();
    ctx.arc(pos.x + 300, pos.y - 520, 130, 0, Math.PI * 2);
    ctx.stroke();
    ctx.fill();
    ctx.restore();
  }
  // Босса показывает полоса вверху комнаты, луч босса не убивается.
  if (p.kind === 'sunBoss' || p.kind === 'fireBeam') return;
  if (p.kind === 'sunbeam') {
    // Луч не убивается: вместо здоровья — сколько он ещё перекрыт картой.
    if (p.blocked > 0) bar(ctx, pos.x, pos.y - 480, 560, 1 - p.blocked / 30, k);
    return;
  }
  if (p.hp < p.maxHp) {
    const s = drawn ? 1 : PEST_SCALE;
    const big = p.kind === 'cat' || p.kind === 'alpha' || p.kind === 'queen';
    const w = big ? 1400 : 560 * s;
    bar(ctx, pos.x, pos.y - (p.kind === 'cat' ? 900 : p.kind === 'alpha' ? 1000 : p.kind === 'queen' ? 1000 : 480) * s, w, p.hp / p.maxHp, k);
  }
}

/** Луч солнца: полоса света от окна, из которого он светит, до его головы. */
function beam(ctx: CanvasRenderingContext2D, p: Pest, v: View) {
  const flicker = v.still ? 1 : 0.85 + Math.sin(v.now * 6 + p.id) * 0.15;
  ctx.save();
  ctx.globalAlpha = 0.45 * flicker;
  ctx.strokeStyle = '#ffe39a';
  ctx.lineCap = 'round';
  ctx.lineWidth = 520;
  ctx.beginPath();
  ctx.moveTo(p.wx, p.wy);
  ctx.lineTo(p.x, p.y);
  ctx.stroke();
  ctx.globalAlpha = 0.7 * flicker;
  ctx.lineWidth = 160;
  ctx.strokeStyle = '#fff3c9';
  ctx.stroke();
  ctx.restore();
}

/** Мокрые пятна сырости: тают к концу. */
function puddles(ctx: CanvasRenderingContext2D, v: View) {
  for (const pd of v.state.puddles) {
    ctx.globalAlpha = Math.min(1, pd.left / 90) * 0.55;
    ctx.fillStyle = '#5c7684';
    ctx.beginPath();
    ctx.ellipse(pd.x, pd.y, PUDDLE_RADIUS, PUDDLE_RADIUS * 0.7, 0, 0, Math.PI * 2);
    ctx.fill();
  }
  ctx.globalAlpha = 1;
}

/** Цвет и знак земли на клетке. Заглушки: у земель картинок автора нет. */
const LAND_LOOK: Record<LandKind, { fill: string; stroke: string }> = {
  tape: { fill: 'rgba(214,180,92,0.55)', stroke: '#9a7a2a' },
  lamp: { fill: 'rgba(255,226,140,0.5)', stroke: '#b08a2a' },
  salt: { fill: 'rgba(250,250,245,0.8)', stroke: '#9aa0a0' },
  screen: { fill: 'rgba(111,59,36,0.78)', stroke: '#34251c' },
  mousetrap: { fill: 'rgba(160,110,60,0.6)', stroke: '#6f3b24' },
  rug: { fill: 'rgba(150,60,50,0.5)', stroke: '#7a2e24' },
};

function land(ctx: CanvasRenderingContext2D, l: Land, k = 1, label?: string) {
  const x = l.cx * CELL;
  const y = l.cy * CELL;
  const look = LAND_LOOK[l.kind];
  const pad = 70;
  ctx.fillStyle = look.fill;
  ctx.strokeStyle = look.stroke;
  ctx.lineWidth = 40;
  roundRect(ctx, x + pad, y + pad, CELL - pad * 2, CELL - pad * 2, 80);
  ctx.fill();
  ctx.stroke();
  const cx = x + CELL / 2;
  const cy = y + CELL / 2;
  ctx.strokeStyle = look.stroke;
  ctx.fillStyle = look.stroke;
  ctx.lineWidth = 50;
  ctx.beginPath();
  if (l.kind === 'tape') {
    for (let i = -2; i <= 2; i++) {
      ctx.moveTo(cx - 300, cy + i * 120);
      ctx.lineTo(cx + 300, cy + i * 120 - 60);
    }
    ctx.stroke();
  } else if (l.kind === 'lamp') {
    ctx.arc(cx, cy - 60, 170, 0, Math.PI * 2);
    ctx.moveTo(cx - 90, cy + 180);
    ctx.lineTo(cx + 90, cy + 180);
    ctx.stroke();
  } else if (l.kind === 'salt') {
    for (const [dx, dy] of [[-160, -80], [100, -160], [0, 60], [-120, 160], [170, 120]]) {
      ctx.fillRect(cx + dx - 35, cy + dy - 35, 70, 70);
    }
  } else if (l.kind === 'screen') {
    ctx.moveTo(cx - 320, cy - 320);
    ctx.lineTo(cx + 320, cy + 320);
    ctx.moveTo(cx + 320, cy - 320);
    ctx.lineTo(cx - 320, cy + 320);
    ctx.stroke();
  } else if (l.kind === 'mousetrap') {
    ctx.strokeRect(cx - 260, cy - 160, 520, 320);
    ctx.moveTo(cx - 200, cy);
    ctx.lineTo(cx + 200, cy);
    ctx.stroke();
  } else {
    ctx.strokeRect(cx - 280, cy - 200, 560, 400);
    ctx.strokeRect(cx - 180, cy - 110, 360, 220);
  }
  if (label) {
    // Название земли под знаком: по знаку одному не понять, лента это или лампа.
    ctx.font = `600 ${Math.max(230, 10 / k)}px Inter, system-ui, sans-serif`;
    ctx.textAlign = 'center';
    ctx.textBaseline = 'alphabetic';
    ctx.lineWidth = 3.5 / k;
    ctx.strokeStyle = PAPER;
    ctx.fillStyle = INK;
    ctx.strokeText(label, cx, y + CELL - 20, CELL - 40);
    ctx.fillText(label, cx, y + CELL - 20, CELL - 40);
  }
}

function placing(ctx: CanvasRenderingContext2D, p: { kind: LandKind; cx: number; cy: number; ok: boolean }, k: number) {
  ctx.save();
  // Клетки пола, пока игрок выбирает, куда поставить землю.
  ctx.strokeStyle = 'rgba(52,37,28,0.18)';
  ctx.lineWidth = 1 / k;
  ctx.beginPath();
  for (let x = CELL; x < ROOM_W; x += CELL) {
    ctx.moveTo(x, 0);
    ctx.lineTo(x, ROOM_H);
  }
  for (let y = CELL; y < ROOM_H; y += CELL) {
    ctx.moveTo(0, y);
    ctx.lineTo(ROOM_W, y);
  }
  ctx.stroke();
  ctx.globalAlpha = p.ok ? 0.75 : 0.5;
  land(ctx, { id: 0, kind: p.kind, cx: p.cx, cy: p.cy, hp: 0, uses: 0 });
  ctx.globalAlpha = 1;
  ctx.strokeStyle = p.ok ? ACCENT : '#b0392b';
  ctx.lineWidth = 3 / k;
  ctx.setLineDash([12 / k, 8 / k]);
  ctx.strokeRect(p.cx * CELL, p.cy * CELL, CELL, CELL);
  ctx.restore();
}

const FLAME_SECONDS = 0.4;

/** Струя пламени от `x1, y1` к `x2, y2`: конус из языков огня (жёлтый у карты, оранжевый, тёмно-красный на краю), искры. */
function drawFlame(ctx: CanvasRenderingContext2D, x1: number, y1: number, x2: number, y2: number, t: number, now: number, still: boolean) {
  if (t < 0 || t > 1) return;
  const dx = x2 - x1;
  const dy = y2 - y1;
  const len = Math.hypot(dx, dy) || 1;
  const ux = dx / len;
  const uy = dy / len;
  const fade = t < 0.15 ? t / 0.15 : 1 - (t - 0.15) / 0.85;
  const n = 26;
  ctx.save();
  ctx.globalCompositeOperation = 'lighter';
  for (let i = 0; i < n; i++) {
    // Каждый язык пламени: своя доля пути и своё боковое смещение, постоянные для струи.
    const h = Math.sin((i + 1) * 12.9898 + Math.round(x1 + y1)) * 43758.5453;
    const r = h - Math.floor(h);
    const along = (i + r) / n;
    const grow = along * Math.min(1, t * 3.5 + 0.35);
    const wobble = still ? 0 : Math.sin(now * 28 + i * 1.7) * 0.18;
    const side = (r - 0.5 + wobble) * along * 0.55 * len;
    const px = x1 + ux * len * grow - uy * side;
    const py = y1 + uy * len * grow + ux * side;
    const rad = (110 + along * 330) * (0.7 + r * 0.6) * (1 - t * 0.35);
    const g = ctx.createRadialGradient(px, py, 0, px, py, rad);
    g.addColorStop(0, `rgba(255,235,150,${0.5 * fade * (1 - along * 0.5)})`);
    g.addColorStop(0.4, `rgba(255,140,40,${0.38 * fade})`);
    g.addColorStop(1, 'rgba(160,40,10,0)');
    ctx.fillStyle = g;
    ctx.beginPath();
    ctx.arc(px, py, rad, 0, Math.PI * 2);
    ctx.fill();
  }
  // Искры вылетают за край струи.
  ctx.fillStyle = `rgba(255,214,120,${0.9 * fade})`;
  for (let i = 0; i < 7; i++) {
    const r = Math.abs(Math.sin((i + 3) * 78.233 + Math.round(y1))) ;
    const along = 0.45 + r * 0.7;
    const side = (Math.sin(i * 5.1 + t * 6) * 0.2 + (r - 0.5) * 0.3) * len * 0.5;
    ctx.beginPath();
    ctx.arc(x1 + ux * len * along * Math.min(1, t * 3 + 0.3) - uy * side, y1 + uy * len * along * Math.min(1, t * 3 + 0.3) + ux * side, 28 + r * 30, 0, Math.PI * 2);
    ctx.fill();
  }
  ctx.restore();
}

function flashes(ctx: CanvasRenderingContext2D, v: View, k: number) {
  ctx.textAlign = 'center';
  ctx.textBaseline = 'middle';
  for (const f of v.flashes) {
    const age = (v.now - f.born) / FLASH_SECONDS;
    if (age < 0 || age > 1) continue;
    ctx.globalAlpha = 1 - age;
    if (f.kind === 'flame' && f.x2 !== undefined && f.y2 !== undefined) {
      // Огнемёт: струя пламени, видна около 0,4 с.
      drawFlame(ctx, f.x, f.y, f.x2, f.y2, (v.now - f.born) / FLAME_SECONDS, v.now, v.still);
    } else if (f.kind === 'arc' && f.x2 !== undefined && f.y2 !== undefined) {
      // Цепь: молния от одного вредителя к другому; видна около 0,25 с, мерцает.
      drawBolt(ctx, f.x, f.y, f.x2, f.y2, { color: f.color ?? ACCENT, width: 110, alpha: Math.max(0, 1 - age * 3.6), now: v.now, seed: Math.round(f.x + f.y * 3), branches: 2 });
    } else if (f.kind === 'ring') {
      // При prefers-reduced-motion круг не растёт, только гаснет.
      const r = (f.radius ?? 1000) * (v.still ? 1 : 0.4 + age * 0.6);
      ctx.strokeStyle = f.color ?? ACCENT;
      ctx.lineWidth = 3 / k;
      ctx.beginPath();
      ctx.arc(f.x, f.y, r, 0, Math.PI * 2);
      ctx.stroke();
    } else if (f.kind === 'combo') {
      // Серия: крупное «×N» над героем, вылетает вверх.
      const sec = v.now - f.born;
      const pop = sec < 0.12 ? 0.6 + sec / 0.12 : 1.6 - Math.min(1, (sec - 0.12) / 0.25) * 0.6;
      ctx.font = `800 ${Math.max(380, 18 / k) * pop}px Inter, system-ui, sans-serif`;
      ctx.lineWidth = 6 / k;
      ctx.strokeStyle = PAPER;
      ctx.fillStyle = ACCENT;
      const cy = f.y - 800 - age * 500;
      ctx.strokeText(f.text ?? '', f.x, cy);
      ctx.fillText(f.text ?? '', f.x, cy);
    } else {
      const sec = v.now - f.born;
      const pop = v.fx.flags.num && !v.still;
      // Рывок: число вылетает крупным и оседает; размер растёт с уроном.
      const grow = pop ? (sec < 0.12 ? 0.5 + sec / 0.12 : 1.5 - Math.min(1, (sec - 0.12) / 0.2) * 0.5) : 1;
      const power = pop && f.power ? Math.min(1.5, 0.85 + Math.log10(1 + f.power) * 0.3) : 1;
      const rise = v.still ? 0 : pop ? (1 - (1 - Math.min(1, age * 1.6)) ** 2) * 700 : age * 600;
      ctx.font = `700 ${Math.max(260, 13 / k) * grow * power}px Inter, system-ui, sans-serif`;
      ctx.lineWidth = 4 / k;
      ctx.strokeStyle = PAPER;
      ctx.fillStyle = f.kind === 'heal' ? '#3f7a3a' : f.kind === 'work' ? '#b0392b' : INK;
      ctx.strokeText(f.text ?? '', f.x, f.y - 500 - rise);
      ctx.fillText(f.text ?? '', f.x, f.y - 500 - rise);
    }
  }
  ctx.globalAlpha = 1;
}

/** Шагов замаха вредителя: то же число, что `WINDUP_STEPS` в `defence-core`. */
const WINDUP_STEPS = 6;

/** Единичный вектор от цели вредителя к нему: туда он отходит на замахе. */
function awayFromTarget(s: DefenceState, p: Pest): { x: number; y: number } {
  let tx = WORK_X;
  let ty = WORK_Y;
  if (p.target.kind === 'fighter') {
    const f = s.squad[p.target.id];
    if (f) [tx, ty] = [f.x, f.y];
  } else if (p.target.kind === 'land') {
    const id = p.target.id;
    const l = s.lands.find((x) => x.id === id);
    if (l) [tx, ty] = [l.cx * CELL + CELL / 2, l.cy * CELL + CELL / 2];
  }
  const d = Math.hypot(p.x - tx, p.y - ty) || 1;
  return { x: (p.x - tx) / d, y: (p.y - ty) / d };
}

const tints = new WeakMap<HTMLImageElement, HTMLCanvasElement>();

/** Копия картинки, закрашенная белым по её очертанию: для вспышки при попадании. */
function tinted(img: HTMLImageElement): HTMLCanvasElement {
  let c = tints.get(img);
  if (!c) {
    c = document.createElement('canvas');
    c.width = img.naturalWidth;
    c.height = img.naturalHeight;
    const g = c.getContext('2d');
    if (g) {
      g.drawImage(img, 0, 0);
      g.globalCompositeOperation = 'source-atop';
      g.fillStyle = '#fff';
      g.fillRect(0, 0, c.width, c.height);
    }
    tints.set(img, c);
  }
  return c;
}

/** Снаряды: с включённым откликом — со следом. */
function shots(ctx: CanvasRenderingContext2D, v: View) {
  const a = Math.min(1, Math.max(0, v.alpha));
  const alive = new Set(v.state.shots.map((x) => x.id));
  // Снаряд, который движок убрал на этом шаге (попал или кончился срок), на экране
  // долетает до конца шага: иначе он исчезал бы в 0,4–0,6 клетки до мишени.
  const ended = (v.prev?.shots ?? []).filter((x) => !alive.has(x.id));
  const items = [
    ...v.state.shots.map((cur) => ({ cur, s: { ...cur, x: cur.x - cur.vx * (1 - a), y: cur.y - cur.vy * (1 - a) } })),
    ...ended.map((cur) => ({ cur, s: { ...cur, x: cur.x + cur.vx * a, y: cur.y + cur.vy * a } })),
  ];
  for (const { cur, s } of items) {
    // Снаряд летит с постоянной скоростью, поэтому положение между шагами —
    // шаг назад на недопройденную долю. Так он движется плавно, как вредители и карты,
    // и новый снаряд начинает путь у карты, а не в 400 единицах от неё.
    const stored = v.fx.flags.shot ? v.fx.trails.get(cur.id) : undefined;
    // След кончается в положении на шаге; голову дорисовываем сглаженной.
    const owner = v.state.squad[s.slot];
    const outside = (pt: { x: number; y: number }) => !owner || Math.hypot(pt.x - owner.x, pt.y - owner.y) >= FIGHTER_RADIUS * 0.9;
    // Точки следа, оставшиеся под картой, не рисуем: вылет идёт от её края.
    const trail = stored && stored.length ? [...stored.slice(0, -1).filter(outside), { x: s.x, y: s.y }] : stored;
    // Пока снаряд не вышел из-под карты, не рисуем: он вылетает от её края, где вспышка.
    if (owner && Math.hypot(s.x - owner.x, s.y - owner.y) < FIGHTER_RADIUS * 0.9) continue;
    const w = decodeWeapon(cur.weapon);
    if (w) {
      // Снаряд оружия: свой вид по виду и уровню оружия.
      drawProjectile(ctx, weaponPreset(w.kind, w.level), s, trail, v.now, true, !v.fx.flags.shot);
      continue;
    }
    const preset = v.squadFx?.[s.slot];
    if (preset) {
      drawShot(ctx, preset, s, trail, v.now, v.squadDyn?.[s.slot] ?? v.fx.dyn, (stored?.length ?? 0) / v.sps, !v.fx.flags.shot);
      continue;
    }
    const r = s.area > 0 ? 160 : 110;
    ctx.fillStyle = s.area > 0 ? DARK : INK;
    if (trail) {
      ctx.save();
      ctx.fillStyle = ACCENT;
      trail.forEach((pt, i) => {
        const q = (i + 1) / trail.length;
        ctx.globalAlpha = q * 0.4;
        ctx.beginPath();
        ctx.arc(pt.x, pt.y, r * (0.4 + 0.6 * q), 0, Math.PI * 2);
        ctx.fill();
      });
      ctx.restore();
    }
    ctx.beginPath();
    ctx.arc(s.x, s.y, r, 0, Math.PI * 2);
    ctx.fill();
  }
}

/** Вспышка у карты в момент выстрела. */
function muzzles(ctx: CanvasRenderingContext2D, v: View) {
  for (const i of v.fx.impacts) {
    const age = (v.now - i.born) / IMPACT_SECONDS;
    if (age >= 0 && age <= 1) drawImpact(ctx, i.preset, i.x, i.y, age, i.seed);
  }
  for (const m of v.fx.muzzles) {
    if (m.preset) {
      const a = (v.now - m.born) / MUZZLE_SECONDS;
      if (a >= 0 && a <= 1) drawMuzzle(ctx, m.preset, m.x, m.y, m.angle, a);
      continue;
    }
    const age = (v.now - m.born) / MUZZLE_FOR;
    if (age < 0 || age > 1) continue;
    const x = m.x + Math.cos(m.angle) * 520;
    const y = m.y + Math.sin(m.angle) * 520;
    const r = 420 * (1.3 - age * 0.4);
    const g = ctx.createRadialGradient(x, y, 20, x, y, r);
    g.addColorStop(0, 'rgba(255,240,190,0.95)');
    g.addColorStop(1, 'rgba(255,220,120,0)');
    ctx.save();
    ctx.globalAlpha = 1 - age;
    ctx.fillStyle = g;
    ctx.beginPath();
    ctx.arc(x, y, r, 0, Math.PI * 2);
    ctx.fill();
    ctx.restore();
  }
}

/** Круг под вредителем, по которому сейчас идёт удар героя. */
function aimRing(ctx: CanvasRenderingContext2D, p: Pest, pos: { x: number; y: number }, v: View) {
  const r = (PEST_SIZE[p.kind] ?? 700) * 0.55;
  ctx.save();
  ctx.strokeStyle = ACCENT;
  ctx.globalAlpha = 0.85;
  ctx.lineWidth = 40;
  ctx.setLineDash([140, 100]);
  ctx.lineDashOffset = v.still ? 0 : -v.now * 600;
  ctx.beginPath();
  ctx.ellipse(pos.x, pos.y + r * 0.35, r, r * 0.55, 0, 0, Math.PI * 2);
  ctx.stroke();
  ctx.restore();
}

/** Вредитель у указателя мыши: тот, по кому бьют способности и обычный удар. */
function aimedPest(v: View): number | null {
  if (!v.aim || v.state.phase !== 'fighting') return null;
  let best: number | null = null;
  let bestD = 1200;
  for (const p of v.state.pests) {
    if (p.hp <= 0 || p.kind === 'sunbeam' || p.kind === 'fireBeam') continue;
    const d = Math.hypot(p.x - v.aim.x, p.y - v.aim.y);
    if (d < bestD) {
      bestD = d;
      best = p.id;
    }
  }
  return best;
}

/** Пыль на полу: золотая кучка с блеском; в последние три секунды мигает. */
function piles(ctx: CanvasRenderingContext2D, v: View) {
  const list = v.state.drops;
  if (!list?.length) return;
  const before = new Map(v.prev?.drops?.map((d) => [d.id, d]) ?? []);
  for (const d of list) {
    const p = lerpPos(before.get(d.id), d, v.alpha);
    // Вылет: за 0,15 с от малого к полному размеру; мигание, когда пыль вот-вот пропадёт.
    const age = (DROP_LIFE - d.left) / 30;
    const pop = v.still ? 1 : Math.min(1, 0.4 + age / 0.15);
    const blink = d.left < 90 && !v.still ? (Math.sin(v.now * 18) > 0 ? 1 : 0.35) : 1;
    const r = (130 + Math.min(d.amount, 6) * 28) * pop;
    const bob = v.still ? 0 : Math.sin(v.now * 4 + d.id) * 40;
    ctx.save();
    ctx.translate(p.x, p.y + bob);
    ctx.globalAlpha = blink;
    const g = ctx.createRadialGradient(0, 0, r * 0.2, 0, 0, r * 2.2);
    g.addColorStop(0, 'rgba(255,214,110,0.55)');
    g.addColorStop(1, 'rgba(255,214,110,0)');
    ctx.fillStyle = g;
    ctx.beginPath();
    ctx.arc(0, 0, r * 2.2, 0, Math.PI * 2);
    ctx.fill();
    ctx.fillStyle = '#d19a1f';
    ctx.strokeStyle = PAPER;
    ctx.lineWidth = 36;
    ctx.beginPath();
    ctx.arc(0, 0, r, 0, Math.PI * 2);
    ctx.stroke();
    ctx.fill();
    // Блеск: четыре луча звёздочки.
    ctx.strokeStyle = '#fff6d8';
    ctx.lineWidth = 30;
    ctx.beginPath();
    ctx.moveTo(-r * 0.55, 0);
    ctx.lineTo(r * 0.55, 0);
    ctx.moveTo(0, -r * 0.55);
    ctx.lineTo(0, r * 0.55);
    ctx.stroke();
    ctx.restore();
  }
}

/** Знак и цвет оружия. Прототип: рисунки вместо слов, подписи — с переводами позже. */
const WEAPON_LOOK: Record<string, { glyph: string; color: string }> = {
  crossbow: { glyph: '➳', color: '#7a4b2a' },
  shotgun: { glyph: '✺', color: '#8c3f5a' },
  boomerang: { glyph: '↺', color: '#b07a1f' },
  iceStaff: { glyph: '❄', color: '#3a86b8' },
  chainLightning: { glyph: '⚡', color: '#2f6fd6' },
  firePots: { glyph: '♨', color: '#c4501f' },
  laser: { glyph: '✦', color: '#c0263f' },
  mines: { glyph: '◉', color: '#4a4a52' },
  flamethrower: { glyph: '♦', color: '#d9731f' },
  ram: { glyph: '➤', color: '#5a6b3a' },
  magnet: { glyph: '⊚', color: '#6a3f9a' },
};
/** Цвет эффектов оружия (луч, огонь, рывок). */
export const WEAPON_COLOR: Record<string, string> = Object.fromEntries(Object.entries(WEAPON_LOOK).map(([k, v]) => [k, v.color]));

/** Горящие лужи и мины на полу. */
function weaponZones(ctx: CanvasRenderingContext2D, v: View) {
  for (const f of v.state.fires ?? []) {
    const flick = v.still ? 1 : 0.8 + 0.2 * Math.sin(v.now * 14 + f.id);
    const fade = Math.min(1, f.left / 30);
    ctx.save();
    ctx.globalAlpha = fade * 0.9;
    const g = ctx.createRadialGradient(f.x, f.y, f.r * 0.1, f.x, f.y, f.r * flick);
    g.addColorStop(0, 'rgba(255,200,80,0.85)');
    g.addColorStop(0.6, 'rgba(230,100,30,0.55)');
    g.addColorStop(1, 'rgba(200,60,20,0)');
    ctx.fillStyle = g;
    ctx.beginPath();
    ctx.arc(f.x, f.y, f.r * flick, 0, Math.PI * 2);
    ctx.fill();
    ctx.restore();
  }
  for (const m of v.state.mines ?? []) {
    const pulse = v.still ? 1 : 0.6 + 0.4 * Math.sin(v.now * 6 + m.id);
    ctx.save();
    ctx.fillStyle = '#3b3b42';
    ctx.strokeStyle = PAPER;
    ctx.lineWidth = 36;
    ctx.beginPath();
    ctx.arc(m.x, m.y, 230, 0, Math.PI * 2);
    ctx.stroke();
    ctx.fill();
    ctx.fillStyle = `rgba(220,50,40,${pulse})`;
    ctx.beginPath();
    ctx.arc(m.x, m.y, 80, 0, Math.PI * 2);
    ctx.fill();
    ctx.restore();
  }
}

/** Оружие на полу: цветной круг со знаком, точки уровня; в последние три секунды мигает. */
function weaponPiles(ctx: CanvasRenderingContext2D, v: View) {
  const list = v.state.weaponDrops;
  if (!list?.length) return;
  for (const d of list) {
    const look = WEAPON_LOOK[d.kind] ?? WEAPON_LOOK.crossbow;
    const blink = d.left < 90 && !v.still ? (Math.sin(v.now * 18) > 0 ? 1 : 0.3) : 1;
    const wait = (d.hold ?? 0) > 0 ? 0.55 : 1;
    const bob = v.still ? 0 : Math.sin(v.now * 3.5 + d.id) * 50;
    const r = 330 + d.level * 30;
    ctx.save();
    ctx.translate(d.x, d.y + bob);
    ctx.globalAlpha = blink * wait;
    const g = ctx.createRadialGradient(0, 0, r * 0.3, 0, 0, r * 2.4);
    g.addColorStop(0, look.color + 'aa');
    g.addColorStop(1, look.color + '00');
    ctx.fillStyle = g;
    ctx.beginPath();
    ctx.arc(0, 0, r * 2.4, 0, Math.PI * 2);
    ctx.fill();
    const tier = tierOf(d.kind);
    // Ступень видна по ободу: бронзовый, синий, золотой с мерцающим вторым кольцом.
    ctx.fillStyle = look.color;
    ctx.strokeStyle = TIER_COLOR[tier];
    ctx.lineWidth = 50 + tier * 30;
    ctx.beginPath();
    ctx.arc(0, 0, r, 0, Math.PI * 2);
    ctx.stroke();
    ctx.fill();
    if (tier === 2 && !v.still) {
      ctx.globalAlpha *= 0.4 + 0.4 * Math.sin(v.now * 6 + d.id);
      ctx.lineWidth = 30;
      ctx.beginPath();
      ctx.arc(0, 0, r * 1.5, 0, Math.PI * 2);
      ctx.stroke();
      ctx.globalAlpha = blink * wait;
    }
    ctx.fillStyle = PAPER;
    ctx.font = `700 ${r * 1.2}px Georgia, serif`;
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';
    ctx.fillText(look.glyph, 0, 0);
    // Уровень: от одной до трёх точек над кругом.
    ctx.fillStyle = '#ffe08a';
    for (let i = 0; i < d.level; i++) {
      ctx.beginPath();
      ctx.arc((i - (d.level - 1) / 2) * 170, -r - 190, 70, 0, Math.PI * 2);
      ctx.fill();
    }
    ctx.restore();
  }
}

/** Слоты оружия управляемой карты внизу: знак, уровень, остаток зарядов. */
function weaponSlots(ctx: CanvasRenderingContext2D, v: View, k: number) {
  if (v.state.phase !== 'fighting') return;
  const held = v.state.squad[v.state.control]?.weapons;
  if (!held?.length) return;
  const w = 1250;
  const h = 640;
  const gap = 140;
  const x0 = 4600;
  const y = ROOM_H - 1050;
  ctx.save();
  held.forEach((wp, i) => {
    const look = WEAPON_LOOK[wp.kind] ?? WEAPON_LOOK.crossbow;
    const x = x0 + i * (w + gap);
    ctx.fillStyle = 'rgba(248,241,231,0.9)';
    ctx.strokeStyle = TIER_COLOR[tierOf(wp.kind)];
    ctx.lineWidth = Math.max(26, 1.2 / k) * (1 + tierOf(wp.kind) * 0.6);
    roundRect(ctx, x, y, w, h, 120);
    ctx.fill();
    ctx.stroke();
    ctx.fillStyle = look.color;
    ctx.font = `700 ${h * 0.62}px Georgia, serif`;
    ctx.textAlign = 'left';
    ctx.textBaseline = 'middle';
    ctx.fillText(look.glyph, x + 110, y + h * 0.5);
    ctx.fillStyle = '#c98f10';
    for (let n = 0; n < wp.level; n++) {
      ctx.beginPath();
      ctx.arc(x + w - 150 - n * 150, y + 150, 55, 0, Math.PI * 2);
      ctx.fill();
    }
    // Заряды: полоска; у купленного она полная и без убыли.
    const full = wp.full ?? Math.max(wp.charges, 1);
    const share = wp.bought ? 1 : Math.min(1, wp.charges / full);
    const bh = Math.max(90, 3.5 / k);
    ctx.fillStyle = 'rgba(52,37,28,0.2)';
    roundRect(ctx, x + 90, y + h - 190, w - 180, bh, bh / 2);
    ctx.fill();
    ctx.fillStyle = share < 0.25 ? '#b83a2a' : look.color;
    roundRect(ctx, x + 90, y + h - 190, Math.max(bh, (w - 180) * share), bh, bh / 2);
    ctx.fill();
  });
  ctx.restore();
}

/** Шкала особой способности внизу слева: растёт с убийствами, полная светится. */
function chargeBar(ctx: CanvasRenderingContext2D, v: View, k: number) {
  if (v.state.phase !== 'fighting') return;
  const share = Math.min(1, (v.state.charge ?? 0) / CHARGE_MAX);
  const full = share >= 1;
  const w = 3800;
  const h = Math.max(220, 9 / k);
  const x = 400;
  const y = ROOM_H - 700;
  ctx.save();
  // Опыт до следующего временного усиления: тонкая полоса над шкалой заряда.
  const need = v.state.xpNeed ?? 0;
  if (need > 0) {
    const xs = Math.min(1, (v.state.xp ?? 0) / need);
    const bh = Math.max(110, 4.5 / k);
    const by = y - 520;
    ctx.fillStyle = 'rgba(52,37,28,0.22)';
    roundRect(ctx, x, by, w, bh, bh / 2);
    ctx.fill();
    ctx.fillStyle = '#3f6c8c';
    roundRect(ctx, x, by, Math.max(bh, w * xs), bh, bh / 2);
    ctx.fill();
    ctx.font = `600 ${Math.max(230, 8.5 / k)}px Inter, system-ui, sans-serif`;
    ctx.textAlign = 'left';
    ctx.textBaseline = 'bottom';
    ctx.lineWidth = 3 / k;
    ctx.strokeStyle = PAPER;
    ctx.strokeText(v.labels.boostBar, x, by - 40);
    ctx.fillStyle = INK;
    ctx.fillText(v.labels.boostBar, x, by - 40);
  }
  ctx.font = `600 ${Math.max(300, 11 / k)}px Inter, system-ui, sans-serif`;
  ctx.textAlign = 'left';
  ctx.textBaseline = 'bottom';
  const label = `Q · ${v.labels.special}${full ? ` · ${v.labels.specialReady}` : ''}`;
  ctx.lineWidth = 4 / k;
  ctx.strokeStyle = PAPER;
  ctx.strokeText(label, x, y - 70);
  ctx.fillStyle = full ? ACCENT : INK;
  ctx.fillText(label, x, y - 70);
  ctx.fillStyle = PAPER;
  roundRect(ctx, x - 30, y - 30, w + 60, h + 60, h / 2 + 30);
  ctx.fill();
  ctx.fillStyle = 'rgba(52,37,28,0.22)';
  roundRect(ctx, x, y, w, h, h / 2);
  ctx.fill();
  if (share > 0) {
    ctx.fillStyle = ACCENT;
    if (full && !v.still) ctx.globalAlpha = 0.75 + Math.sin(v.now * 8) * 0.25;
    roundRect(ctx, x, y, Math.max(h, w * share), h, h / 2);
    ctx.fill();
  }
  ctx.restore();
}

/** Сквозняк: полосы ветра идут через комнату от стороны, откуда дует. */
function windLayer(ctx: CanvasRenderingContext2D, v: View) {
  const a = v.fx.windAge(v.now);
  if (a === null || v.still) return;
  const side = v.fx.windSide;
  const [dx, dy] = side === 'left' ? [1, 0] : side === 'right' ? [-1, 0] : side === 'top' ? [0, 1] : [0, -1];
  const horizontal = dx !== 0;
  const span = horizontal ? ROOM_W : ROOM_H;
  const fade = Math.sin(a * Math.PI);
  ctx.save();
  ctx.strokeStyle = '#fff6d8';
  ctx.lineWidth = 36;
  ctx.lineCap = 'round';
  for (let i = 0; i < 28; i++) {
    const r = Math.sin(i * 91.7) * 4375.85;
    const lane = r - Math.floor(r);
    const speed = 1.2 + (i % 5) * 0.25;
    const pos = (((a * speed + i * 0.137) % 1) + 1) % 1;
    const along = (dx < 0 || dy < 0 ? 1 - pos : pos) * (span + 3000) - 1500;
    const across = lane * (horizontal ? ROOM_H : ROOM_W);
    const x = horizontal ? along : across;
    const y = horizontal ? across : along;
    ctx.globalAlpha = 0.35 * fade;
    ctx.beginPath();
    ctx.moveTo(x, y);
    ctx.lineTo(x + dx * 1400, y + dy * 1400);
    ctx.stroke();
  }
  ctx.restore();
}

/** Свет из окна справа и пылинки в нём; на игру не влияет. */
function ambient(ctx: CanvasRenderingContext2D, v: View) {
  const breathe = 0.85 + Math.sin(v.now * 0.5) * 0.15;
  const g = ctx.createLinearGradient(ROOM_W, 0, ROOM_W - 8000, 0);
  g.addColorStop(0, `rgba(255,232,170,${0.16 * breathe})`);
  g.addColorStop(1, 'rgba(255,232,170,0)');
  ctx.fillStyle = g;
  ctx.beginPath();
  ctx.moveTo(ROOM_W, WORK_Y - 900);
  ctx.lineTo(ROOM_W, WORK_Y + 900);
  ctx.lineTo(ROOM_W - 8000, WORK_Y + 4200);
  ctx.lineTo(ROOM_W - 8000, WORK_Y - 100);
  ctx.closePath();
  ctx.fill();
  ctx.fillStyle = '#fff6d8';
  for (let i = 0; i < 22; i++) {
    const a = Math.sin(i * 12.9898) * 43758.5453;
    const fx = a - Math.floor(a);
    const b = Math.sin(i * 78.233) * 12345.678;
    const fy = b - Math.floor(b);
    const px = ROOM_W - 600 - fx * 7200 + Math.sin(v.now * 0.3 + i) * 260;
    const py = WORK_Y - 300 + fx * 2800 + fy * 1800 - ((v.now * 90 + i * 400) % 2400) * 0.4;
    ctx.globalAlpha = (0.25 + 0.25 * Math.sin(v.now * 0.9 + i * 1.7)) * breathe;
    ctx.beginPath();
    ctx.arc(px, py, 24 + fy * 30, 0, Math.PI * 2);
    ctx.fill();
  }
  ctx.globalAlpha = 1;
}

/** Баннер: номер волны, а на выходе босса затемнение и имя. */
function bannerLayer(ctx: CanvasRenderingContext2D, v: View) {
  const b = v.fx.banner;
  if (!b || v.paused) return;
  const age = v.now - b.born;
  if (age < 0 || age > b.dur) return;
  const a = age < 0.25 ? age / 0.25 : age > b.dur - 0.4 ? (b.dur - age) / 0.4 : 1;
  ctx.save();
  if (b.boss) {
    ctx.fillStyle = `rgba(20,10,5,${0.5 * a})`;
    ctx.fillRect(0, 0, ROOM_W, ROOM_H);
  }
  const bandH = b.sub ? 2300 : 1700;
  const y = ROOM_H * 0.3;
  ctx.globalAlpha = a;
  ctx.fillStyle = b.boss ? 'rgba(111,59,36,0.92)' : 'rgba(52,37,28,0.82)';
  ctx.fillRect(0, y, ROOM_W, bandH);
  ctx.fillStyle = PAPER;
  ctx.textAlign = 'center';
  ctx.textBaseline = 'middle';
  const pop = v.still ? 1 : 1 + 0.12 * Math.max(0, 1 - age / 0.35);
  ctx.font = `700 ${(b.boss ? 1000 : 900) * pop}px Georgia, 'Fraunces', serif`;
  ctx.fillText(b.title, ROOM_W / 2, y + (b.sub ? bandH * 0.38 : bandH / 2));
  if (b.sub) {
    ctx.font = `500 ${420}px Inter, system-ui, sans-serif`;
    ctx.fillStyle = LINE;
    ctx.fillText(b.sub, ROOM_W / 2, y + bandH * 0.76);
  }
  ctx.restore();
}

function particles(ctx: CanvasRenderingContext2D, v: View) {
  for (const c of v.fx.coins) {
    // Пылинка разгоняется к счёту и сужается у цели.
    const q = Math.min(1, Math.max(0, (v.now - c.born) / c.dur));
    const e = q * q;
    ctx.save();
    ctx.fillStyle = '#d19a1f';
    ctx.strokeStyle = PAPER;
    ctx.lineWidth = 30;
    ctx.beginPath();
    ctx.arc(c.x + (c.tx - c.x) * e, c.y + (c.ty - c.y) * e, 110 * (1 - q * 0.4), 0, Math.PI * 2);
    ctx.stroke();
    ctx.fill();
    ctx.restore();
  }
  if (!v.fx.particles.length) return;
  ctx.save();
  for (const p of v.fx.particles) {
    ctx.globalAlpha = Math.max(0, 1 - (v.now - p.born) / p.life);
    ctx.fillStyle = p.color;
    ctx.beginPath();
    ctx.arc(p.x, p.y, p.r, 0, Math.PI * 2);
    ctx.fill();
  }
  ctx.restore();
}

/** Красный край поля, пока у карты под управлением меньше трети здоровья. */
function lowHealth(ctx: CanvasRenderingContext2D, v: View) {
  if (!v.fx.flags.shake || v.state.phase !== 'fighting') return;
  const f = v.state.squad[v.state.control];
  if (!f || f.fallen || f.hp / f.maxHp >= 1 / 3) return;
  const pulse = v.still ? 0.2 : 0.2 + Math.sin(v.now * 6) * 0.08;
  const g = ctx.createRadialGradient(ROOM_W / 2, ROOM_H / 2, ROOM_H * 0.35, ROOM_W / 2, ROOM_H / 2, ROOM_W * 0.62);
  g.addColorStop(0, 'rgba(176,57,43,0)');
  g.addColorStop(1, `rgba(176,57,43,${pulse})`);
  ctx.fillStyle = g;
  ctx.fillRect(0, 0, ROOM_W, ROOM_H);
}

/** Порог опасности для работы: ниже этой доли здоровья работа и поле обведены красным. */
const WORK_DANGER = 0.3;

/** Здоровье работы ≤ 30 %: красная пульсирующая окантовка поля по периметру (мягкое свечение внутрь) и красная рамка на самой работе. */
function workDanger(ctx: CanvasRenderingContext2D, v: View) {
  const w = v.state.work;
  if (v.state.phase !== 'fighting' || w.maxHp <= 0 || w.hp <= 0 || w.hp / w.maxHp > WORK_DANGER) return;
  // Чем меньше здоровья, тем чаще и ярче пульс.
  const low = 1 - w.hp / w.maxHp / WORK_DANGER;
  const pulse = v.still ? 0.75 : 0.65 + Math.sin(v.now * (4 + low * 4)) * 0.25;
  const edge = Math.min(ROOM_W, ROOM_H) * 0.07;
  ctx.save();
  // Свечение от краёв внутрь: четыре полосы-градиента.
  const col = (a: number) => `rgba(200,30,30,${a})`;
  const strips: [number, number, number, number, number, number, number, number][] = [
    [0, 0, ROOM_W, edge, 0, 0, 0, edge],
    [0, ROOM_H - edge, ROOM_W, edge, 0, ROOM_H, 0, ROOM_H - edge],
    [0, 0, edge, ROOM_H, 0, 0, edge, 0],
    [ROOM_W - edge, 0, edge, ROOM_H, ROOM_W, 0, ROOM_W - edge, 0],
  ];
  for (const [x, y, sw, sh, gx0, gy0, gx1, gy1] of strips) {
    const g = ctx.createLinearGradient(gx0, gy0, gx1, gy1);
    g.addColorStop(0, col(0.55 * pulse));
    g.addColorStop(1, col(0));
    ctx.fillStyle = g;
    ctx.fillRect(x, y, sw, sh);
  }
  // Чёткая тонкая рамка по периметру.
  ctx.strokeStyle = col(0.9 * pulse);
  ctx.lineWidth = Math.max(40, edge * 0.12);
  ctx.strokeRect(ctx.lineWidth / 2, ctx.lineWidth / 2, ROOM_W - ctx.lineWidth, ROOM_H - ctx.lineWidth);
  ctx.restore();
}

function roundRect(ctx: CanvasRenderingContext2D, x: number, y: number, w: number, h: number, r: number) {
  ctx.beginPath();
  ctx.moveTo(x + r, y);
  ctx.arcTo(x + w, y, x + w, y + h, r);
  ctx.arcTo(x + w, y + h, x, y + h, r);
  ctx.arcTo(x, y + h, x, y, r);
  ctx.arcTo(x, y, x + w, y, r);
  ctx.closePath();
}
