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
  WORK_RADIUS,
  type DefenceState,
  type Fighter,
  type Land,
  type LandKind,
  type Material,
  type Pest,
} from './engine';
import { drawMotes, type Playing, type Pose } from './motion';
import { bossBar, dropCursor, fireBeamHead, fireBeams, firePips, mirrors, queueMarks, sunBoss, workFire } from './draw-boss';

const INK = '#34251c';
const DARK = '#6f3b24';
const ACCENT = '#c65f3c';
const LINE = '#d8c6b1';
const PAPER = '#f8f1e7';

/** Короткая отметка на поле: число урона, круг способности. */
export interface Flash {
  x: number;
  y: number;
  /** Секунда появления (время страницы). */
  born: number;
  kind: 'damage' | 'heal' | 'ring' | 'work';
  text?: string;
  radius?: number;
}

export interface View {
  state: DefenceState;
  /** Состояние шагом раньше: позиции между шагами берутся по доле `alpha`. */
  prev: DefenceState | null;
  alpha: number;
  /** Секунды страницы, для покачивания и отметок. */
  now: number;
  still: boolean;
  workImage: HTMLImageElement | null;
  cardImages: (HTMLImageElement | null)[];
  flashes: Flash[];
  aim: { x: number; y: number } | null;
  /** Зерно для следов на работе: одна работа — одни и те же следы. */
  markSeed: number;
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
  labels: { land: Record<string, string>; sec: string; range: string; boss: string; quench: string };
}

export const FLASH_SECONDS = 0.9;

export function draw(ctx: CanvasRenderingContext2D, width: number, height: number, v: View) {
  const k = width / ROOM_W;
  ctx.save();
  ctx.clearRect(0, 0, width, height);
  ctx.scale(k, k);
  floor(ctx, v.pictures.get('room'));
  puddles(ctx, v);
  entryStrips(ctx, v);
  for (const l of v.state.lands) land(ctx, l, k, v.labels.land[l.kind]);
  if (v.placing) placing(ctx, v.placing, k);
  for (const p of v.state.pests) if (p.kind === 'sunbeam') beam(ctx, p, v);
  fireBeams(ctx, v);
  work(ctx, v);
  workFire(ctx, v, k);
  workBar(ctx, v, k);
  firePips(ctx, v);
  const prevPests = new Map(v.prev?.pests.map((p) => [p.id, p]) ?? []);
  for (const p of v.state.pests) pest(ctx, p, lerpPos(prevPests.get(p.id), p, v.alpha), v, k);
  for (const s of v.state.shots) {
    ctx.fillStyle = s.area > 0 ? DARK : INK;
    ctx.beginPath();
    ctx.arc(s.x, s.y, s.area > 0 ? 160 : 110, 0, Math.PI * 2);
    ctx.fill();
  }
  v.state.squad.forEach((f, i) => fighter(ctx, f, lerpPos(v.prev?.squad[i], f, v.alpha), v, i === v.state.control, k));
  mirrors(ctx, v, (f) => lerpPos(v.prev?.squad[f.slot], f, v.alpha));
  drawMotes(ctx, v.playing, v.now, ROOM_W, ROOM_H);
  entryMarks(ctx, v, k);
  bossBar(ctx, v, k);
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
  ctx.fillStyle = '#eadfcb';
  ctx.fillRect(0, 0, ROOM_W, ROOM_H);
  for (let y = 0; y < ROOM_H; y += 1000) {
    ctx.fillStyle = (y / 1000) % 2 ? '#e4d6bf' : '#ecdfca';
    ctx.fillRect(0, y, ROOM_W, 1000);
    ctx.fillStyle = LINE;
    ctx.fillRect(0, y, ROOM_W, 30);
    const shift = ((y / 1000) % 3) * 1700;
    for (let x = shift; x < ROOM_W; x += 5200) ctx.fillRect(x, y, 30, 1000);
  }
  ctx.fillStyle = DARK;
  ctx.globalAlpha = 0.55;
  ctx.fillRect(ROOM_W / 2 - 900, 0, 1800, 160); // дверь
  ctx.fillRect(ROOM_W - 160, ROOM_H / 2 - 900, 160, 1800); // окно
  ctx.fillRect(ROOM_W / 2 - 900, ROOM_H - 160, 1800, 160); // щель
  ctx.fillRect(0, ROOM_H / 2 - 900, 160, 1800); // труба
  ctx.globalAlpha = 1;
}

function work(ctx: CanvasRenderingContext2D, v: View) {
  const size = WORK_RADIUS * 2.6;
  const x = ROOM_W / 2 - size / 2;
  const y = ROOM_H / 2 - size / 2;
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
  marks(ctx, v.state.work.material, v.state.work.marks, x, y, size, v.markSeed);
  ctx.restore();
  ctx.strokeStyle = DARK;
  ctx.lineWidth = 40;
  roundRect(ctx, x, y, size, size, 90);
  ctx.stroke();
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
  const x = ROOM_W / 2 - w / 2;
  const y = ROOM_H / 2 - size / 2 - 220 - h;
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
  ctx.strokeText(text, ROOM_W / 2, y - 60);
  ctx.fillText(text, ROOM_W / 2, y - 60);
  ctx.restore();
}

/** Стороны, откуда ещё выйдут вредители, и шаг выхода ближайшего из них. */
function upcoming(v: View) {
  const sides = new Map<string, number>();
  for (const s of v.state.spawns) sides.set(s.side, Math.min(sides.get(s.side) ?? Infinity, s.at));
  return sides;
}

/** Вход, из которого придут вредители, горит красным. */
function entryStrips(ctx: CanvasRenderingContext2D, v: View) {
  if (v.state.phase !== 'fighting' && v.state.phase !== 'ready') return;
  const pulse = v.still ? 1 : 0.65 + Math.sin(v.now * 5) * 0.35;
  ctx.fillStyle = '#b0392b';
  ctx.globalAlpha = pulse;
  for (const side of upcoming(v).keys()) {
    if (side === 'top') ctx.fillRect(ROOM_W / 2 - 900, 0, 1800, 160);
    else if (side === 'right') ctx.fillRect(ROOM_W - 160, ROOM_H / 2 - 900, 160, 1800);
    else if (side === 'bottom') ctx.fillRect(ROOM_W / 2 - 900, ROOM_H - 160, 1800, 160);
    else ctx.fillRect(0, ROOM_H / 2 - 900, 160, 1800);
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
    const y = horizontal ? (side === 'top' ? 260 + h / 2 : ROOM_H - 260 - h / 2) : ROOM_H / 2 + 1250;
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
function marks(ctx: CanvasRenderingContext2D, m: Material, stage: number, x: number, y: number, size: number, seed: number) {
  if (stage <= 0) return;
  let r = seed >>> 0 || 1;
  const rand = () => {
    r ^= r << 13;
    r ^= r >>> 17;
    r ^= r << 5;
    return ((r >>> 0) % 10_000) / 10_000;
  };
  const per = 4;
  for (let i = 0; i < stage * per; i++) {
    const px = x + size * (0.12 + rand() * 0.76);
    const py = y + size * (0.12 + rand() * 0.76);
    const s = size * (0.04 + rand() * 0.05);
    const turn = rand() * Math.PI;
    ctx.save();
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
    ctx.strokeStyle = 'rgba(209,154,31,0.85)';
    ctx.lineWidth = 2.5 / k;
    ctx.setLineDash([12 / k, 8 / k]);
    ctx.beginPath();
    ctx.arc(0, 0, f.radius, 0, Math.PI * 2);
    ctx.stroke();
    ctx.setLineDash([]);
    ctx.font = `600 ${Math.max(250, 10 / k)}px Inter, system-ui, sans-serif`;
    ctx.textAlign = 'center';
    ctx.textBaseline = 'top';
    ctx.lineWidth = 3.5 / k;
    ctx.strokeStyle = PAPER;
    ctx.fillStyle = INK;
    ctx.strokeText(v.labels.range, 0, f.radius + 80);
    ctx.fillText(v.labels.range, 0, f.radius + 80);
  }
  // Покачивание и наклон на ходу (§ 0: движение вырезанной фигурки). Без
  // движения — при prefers-reduced-motion.
  if (pos.moving && !v.still && !f.fallen) ctx.rotate(Math.sin(v.now * 12 + f.slot) * 0.08);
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
const PEST_SIZE: Record<string, number> = { mouse: 650, moth: 750, damp: 900, sunbeam: 700, cat: 1500 };
/** Заглушки вредителей рисуются крупнее: это самое важное на поле. */
const PEST_SCALE = 1.15;

/** Вредитель: фото автора, если загружено в админке, иначе заглушка. */
function pest(ctx: CanvasRenderingContext2D, p: Pest, pos: { x: number; y: number; moving: boolean }, v: View, k: number) {
  ctx.save();
  ctx.translate(pos.x, pos.y);
  pose(ctx, v.poses.get(`p${p.id}`));
  const pic = v.pictures.get(p.kind);
  const drawn = !!(pic?.complete && pic.naturalWidth);
  // Заглушки крупнее и темнее пола, со светлым ободком: вредитель виден сразу.
  if (!drawn && p.kind !== 'sunbeam' && p.kind !== 'fireBeam' && p.kind !== 'sunBoss') ctx.scale(PEST_SCALE, PEST_SCALE);
  if (pic?.complete && pic.naturalWidth) {
    const w = PEST_SIZE[p.kind] ?? 700;
    const h = (w * pic.naturalHeight) / pic.naturalWidth;
    if (pos.moving && !v.still) ctx.rotate(Math.sin(v.now * 10 + p.id) * 0.06);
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
  } else if (p.kind === 'mouse') {
    ctx.strokeStyle = PAPER;
    ctx.lineWidth = 80;
    ctx.beginPath();
    ctx.ellipse(0, 0, 300, 200, 0, 0, Math.PI * 2);
    ctx.moveTo(-70, -170);
    ctx.arc(-160, -170, 90, 0, Math.PI * 2);
    ctx.moveTo(250, -170);
    ctx.arc(160, -170, 90, 0, Math.PI * 2);
    ctx.stroke();
    ctx.fillStyle = '#3b2848';
    ctx.beginPath();
    ctx.ellipse(0, 0, 300, 200, 0, 0, Math.PI * 2);
    ctx.fill();
    ctx.beginPath();
    ctx.arc(-160, -170, 90, 0, Math.PI * 2);
    ctx.arc(160, -170, 90, 0, Math.PI * 2);
    ctx.fill();
    ctx.strokeStyle = '#3b2848';
    ctx.lineWidth = 40;
    ctx.beginPath();
    ctx.moveTo(0, 190);
    ctx.quadraticCurveTo(160, 380, 40, 480);
    ctx.stroke();
  } else if (p.kind === 'moth') {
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
  ctx.restore();
  // Босса показывает полоса вверху комнаты, луч босса не убивается.
  if (p.kind === 'sunBoss' || p.kind === 'fireBeam') return;
  if (p.kind === 'sunbeam') {
    // Луч не убивается: вместо здоровья — сколько он ещё перекрыт картой.
    if (p.blocked > 0) bar(ctx, pos.x, pos.y - 480, 560, 1 - p.blocked / 30, k);
    return;
  }
  if (p.hp < p.maxHp) {
    const s = drawn ? 1 : PEST_SCALE;
    const w = p.kind === 'cat' ? 1400 : 560 * s;
    bar(ctx, pos.x, pos.y - (p.kind === 'cat' ? 900 : 480) * s, w, p.hp / p.maxHp, k);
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

function flashes(ctx: CanvasRenderingContext2D, v: View, k: number) {
  ctx.textAlign = 'center';
  ctx.textBaseline = 'middle';
  for (const f of v.flashes) {
    const age = (v.now - f.born) / FLASH_SECONDS;
    if (age < 0 || age > 1) continue;
    ctx.globalAlpha = 1 - age;
    if (f.kind === 'ring') {
      // При prefers-reduced-motion круг не растёт, только гаснет.
      const r = (f.radius ?? 1000) * (v.still ? 1 : 0.4 + age * 0.6);
      ctx.strokeStyle = ACCENT;
      ctx.lineWidth = 3 / k;
      ctx.beginPath();
      ctx.arc(f.x, f.y, r, 0, Math.PI * 2);
      ctx.stroke();
    } else {
      const rise = v.still ? 0 : age * 600;
      ctx.font = `700 ${Math.max(260, 13 / k)}px Inter, system-ui, sans-serif`;
      ctx.lineWidth = 4 / k;
      ctx.strokeStyle = PAPER;
      ctx.fillStyle = f.kind === 'heal' ? '#3f7a3a' : f.kind === 'work' ? '#b0392b' : INK;
      ctx.strokeText(f.text ?? '', f.x, f.y - 500 - rise);
      ctx.fillText(f.text ?? '', f.x, f.y - 500 - rise);
    }
  }
  ctx.globalAlpha = 1;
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
