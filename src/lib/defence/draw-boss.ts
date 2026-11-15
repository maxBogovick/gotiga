// Рисование босса волны, его лучей, зеркал на картах и огня на работе
// (TASKS-WORK-DEFENCE.md § 9). Только картинка: правила — в `boss.rs` движка.
// Картинок автора у босса пока нет, поэтому всё нарисовано заглушками.

import {
  BEAM_BLOCK,
  FIGHTER_RADIUS,
  FIRE_MAX,
  QUENCH_AIM,
  QUENCH_REACH,
  QUENCH_STEPS,
  ROOM_H,
  ROOM_W,
  WORK_X,
  WORK_Y,
  WORK_RADIUS,
  type Fighter,
  type Pest,
  type Side,
} from './engine';
import type { View } from './draw';

const INK = '#34251c';
const PAPER = '#f8f1e7';
const WATER = '#3f6c8c';
const FLAME = '#e8731f';


/** Центр стороны комнаты, откуда светит окно. */
function windowAt(side: Side): { x: number; y: number } {
  if (side === 'top') return { x: WORK_X, y: 0 };
  if (side === 'bottom') return { x: WORK_X, y: ROOM_H };
  if (side === 'left') return { x: 0, y: WORK_Y };
  return { x: ROOM_W, y: WORK_Y };
}

function segmentDist(px: number, py: number, ax: number, ay: number, bx: number, by: number): number {
  const abx = bx - ax;
  const aby = by - ay;
  const len2 = abx * abx + aby * aby;
  if (len2 === 0) return Math.hypot(px - ax, py - ay);
  const t = Math.max(0, Math.min(1, ((px - ax) * abx + (py - ay) * aby) / len2));
  return Math.hypot(px - (ax + abx * t), py - (ay + aby * t));
}

/** Карта на линии «окно — работа»: она отражает луч (то же правило, что `boss::covering`). */
function covering(v: View, p: Pest): Fighter | null {
  const r = BEAM_BLOCK + FIGHTER_RADIUS;
  return v.state.squad.find((f) => !f.fallen && segmentDist(f.x, f.y, p.wx, p.wy, WORK_X, WORK_Y) <= r) ?? null;
}

function bossPest(v: View): Pest | null {
  const id = v.state.boss?.id;
  return id === undefined ? null : (v.state.pests.find((p) => p.id === id && p.hp > 0) ?? null);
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

/** Языки пламени одной капли огня; `s` — высота. */
function flamePath(ctx: CanvasRenderingContext2D, x: number, y: number, s: number, lean: number) {
  ctx.beginPath();
  ctx.moveTo(x - s * 0.28, y);
  ctx.bezierCurveTo(x - s * 0.34, y - s * 0.4, x + lean - s * 0.06, y - s * 0.55, x + lean, y - s);
  ctx.bezierCurveTo(x + lean + s * 0.1, y - s * 0.55, x + s * 0.34, y - s * 0.35, x + s * 0.28, y);
  ctx.closePath();
}

/** Капля воды: курсор над горящей работой и значок «туши». */
function drop(ctx: CanvasRenderingContext2D, x: number, y: number, s: number, alpha: number) {
  ctx.save();
  ctx.globalAlpha = alpha;
  ctx.fillStyle = WATER;
  ctx.strokeStyle = PAPER;
  ctx.lineWidth = s * 0.12;
  ctx.beginPath();
  ctx.moveTo(x, y - s * 0.6);
  ctx.bezierCurveTo(x + s * 0.45, y - s * 0.05, x + s * 0.5, y + s * 0.5, x, y + s * 0.5);
  ctx.bezierCurveTo(x - s * 0.5, y + s * 0.5, x - s * 0.45, y - s * 0.05, x, y - s * 0.6);
  ctx.closePath();
  ctx.stroke();
  ctx.fill();
  ctx.fillStyle = 'rgba(255,255,255,0.55)';
  ctx.beginPath();
  ctx.ellipse(x - s * 0.15, y + s * 0.1, s * 0.07, s * 0.16, -0.3, 0, Math.PI * 2);
  ctx.fill();
  ctx.restore();
}

/** Мышь на работе: туда же, куда целится тушение. */
export function aimOnWork(v: View): boolean {
  return !!v.aim && Math.hypot(v.aim.x - WORK_X, v.aim.y - WORK_Y) <= WORK_RADIUS + QUENCH_AIM;
}

/** Курсор над горящей работой — капля вместо перекрестия. */
export function dropCursor(ctx: CanvasRenderingContext2D, v: View): boolean {
  if (!v.aim || v.state.work.fire <= 0 || !aimOnWork(v)) return false;
  drop(ctx, v.aim.x, v.aim.y, 520, 0.95);
  return true;
}

/** Лучи босса: от окна до головы; луч, на линии которого стоит карта, ломается
 *  об её зеркало и идёт в босса. */
export function fireBeams(ctx: CanvasRenderingContext2D, v: View) {
  const boss = bossPest(v);
  const flicker = v.still ? 1 : 0.85 + Math.sin(v.now * 8) * 0.15;
  ctx.save();
  ctx.lineCap = 'round';
  for (const p of v.state.pests) {
    if (p.kind !== 'fireBeam') continue;
    const f = covering(v, p);
    if (f) {
      line(ctx, p.wx, p.wy, f.x, f.y, 'rgba(255,170,60,0.5)', 'rgba(255,238,200,0.95)', 380, 120, flicker);
      if (boss) {
        ctx.setLineDash([260, 180]);
        ctx.lineDashOffset = v.still ? 0 : -v.now * 1800;
        line(ctx, f.x, f.y, boss.x, boss.y, 'rgba(255,214,90,0.55)', 'rgba(255,252,225,1)', 340, 110, 1);
        ctx.setLineDash([]);
      }
    } else {
      line(ctx, p.wx, p.wy, p.x, p.y, 'rgba(232,115,31,0.5)', 'rgba(255,225,170,0.95)', 480, 150, flicker);
    }
  }
  ctx.restore();
}

function line(
  ctx: CanvasRenderingContext2D,
  x1: number,
  y1: number,
  x2: number,
  y2: number,
  outer: string,
  inner: string,
  wOuter: number,
  wInner: number,
  alpha: number,
) {
  ctx.globalAlpha = alpha;
  ctx.strokeStyle = outer;
  ctx.lineWidth = wOuter;
  ctx.beginPath();
  ctx.moveTo(x1, y1);
  ctx.lineTo(x2, y2);
  ctx.stroke();
  ctx.strokeStyle = inner;
  ctx.lineWidth = wInner;
  ctx.stroke();
  ctx.globalAlpha = 1;
}

/** Голова луча босса: пятно жара. */
export function fireBeamHead(ctx: CanvasRenderingContext2D) {
  const glow = ctx.createRadialGradient(0, 0, 40, 0, 0, 520);
  glow.addColorStop(0, 'rgba(255,200,110,0.95)');
  glow.addColorStop(1, 'rgba(232,115,31,0)');
  ctx.fillStyle = glow;
  ctx.beginPath();
  ctx.arc(0, 0, 520, 0, Math.PI * 2);
  ctx.fill();
}

/** Солнечный босс (заглушка): диск с лучами и сердитым лицом. Рисуется в
 *  системе координат босса. */
export function sunBoss(ctx: CanvasRenderingContext2D, v: View, p: Pest) {
  const spin = v.still ? 0 : v.now * 0.35;
  const pulse = v.still ? 1 : 1 + Math.sin(v.now * 3) * 0.04;
  ctx.save();
  ctx.scale(pulse * 0.72, pulse * 0.72);
  ctx.fillStyle = '#e59a2c';
  ctx.strokeStyle = PAPER;
  ctx.lineWidth = 60;
  for (let i = 0; i < 14; i++) {
    const a = spin + (i / 14) * Math.PI * 2;
    ctx.save();
    ctx.rotate(a);
    ctx.beginPath();
    ctx.moveTo(-150, -560);
    ctx.lineTo(0, -980);
    ctx.lineTo(150, -560);
    ctx.closePath();
    ctx.stroke();
    ctx.fill();
    ctx.restore();
  }
  const disc = ctx.createRadialGradient(0, -80, 80, 0, 0, 650);
  disc.addColorStop(0, '#ffe9a0');
  disc.addColorStop(1, '#e8731f');
  ctx.fillStyle = disc;
  ctx.beginPath();
  ctx.arc(0, 0, 620, 0, Math.PI * 2);
  ctx.stroke();
  ctx.fill();
  // Лицо: сердитые брови и глаза; в последней фазе глаза красные.
  ctx.strokeStyle = INK;
  ctx.lineWidth = 70;
  ctx.lineCap = 'round';
  ctx.beginPath();
  ctx.moveTo(-340, -230);
  ctx.lineTo(-90, -130);
  ctx.moveTo(340, -230);
  ctx.lineTo(90, -130);
  ctx.stroke();
  ctx.fillStyle = (v.state.boss?.phase ?? 0) >= 2 ? '#b0392b' : INK;
  ctx.beginPath();
  ctx.ellipse(-200, -20, 80, 110, 0, 0, Math.PI * 2);
  ctx.ellipse(200, -20, 80, 110, 0, 0, Math.PI * 2);
  ctx.fill();
  ctx.beginPath();
  ctx.moveTo(-220, 280);
  ctx.quadraticCurveTo(0, 170, 220, 280);
  ctx.stroke();
  ctx.restore();
  void p;
}

/** Зеркало у каждой карты: дуга на стороне босса. Зеркала само поворачивается. */
export function mirrors(ctx: CanvasRenderingContext2D, v: View, lerp: (f: Fighter) => { x: number; y: number }) {
  const boss = bossPest(v);
  if (!boss) return;
  ctx.save();
  ctx.lineCap = 'round';
  for (const f of v.state.squad) {
    if (f.fallen) continue;
    const pos = lerp(f);
    const a = Math.atan2(boss.y - pos.y, boss.x - pos.x);
    const r = FIGHTER_RADIUS * 1.25 + 130;
    ctx.strokeStyle = 'rgba(52,37,28,0.8)';
    ctx.lineWidth = 150;
    ctx.beginPath();
    ctx.arc(pos.x, pos.y, r, a - 0.7, a + 0.7);
    ctx.stroke();
    ctx.strokeStyle = '#c8ecf6';
    ctx.lineWidth = 100;
    ctx.beginPath();
    ctx.arc(pos.x, pos.y, r, a - 0.7, a + 0.7);
    ctx.stroke();
    ctx.strokeStyle = 'rgba(255,255,255,0.95)';
    ctx.lineWidth = 28;
    ctx.beginPath();
    ctx.arc(pos.x, pos.y, r + 18, a - 0.45, a - 0.1);
    ctx.stroke();
  }
  ctx.restore();
}

/** Полоса здоровья босса вверху комнаты и риски на двух третях и трети. */
export function bossBar(ctx: CanvasRenderingContext2D, v: View, k: number) {
  const boss = bossPest(v);
  if (!boss || v.state.phase !== 'fighting') return;
  const w = 5600;
  const h = Math.max(200, 10 / k);
  const x = WORK_X - w / 2;
  const y = 80;
  const share = Math.max(0, boss.hp / boss.maxHp);
  ctx.save();
  ctx.fillStyle = PAPER;
  roundRect(ctx, x - 40, y - 40, w + 80, h + 80, h / 2 + 40);
  ctx.fill();
  ctx.fillStyle = 'rgba(52,37,28,0.22)';
  roundRect(ctx, x, y, w, h, h / 2);
  ctx.fill();
  ctx.fillStyle = FLAME;
  if (share > 0) {
    roundRect(ctx, x, y, Math.max(h, w * share), h, h / 2);
    ctx.fill();
  }
  ctx.strokeStyle = INK;
  ctx.lineWidth = 24;
  for (const t of [1 / 3, 2 / 3]) {
    ctx.beginPath();
    ctx.moveTo(x + w * t, y - 20);
    ctx.lineTo(x + w * t, y + h + 20);
    ctx.stroke();
  }
  ctx.font = `700 ${h * 0.78}px Inter, system-ui, sans-serif`;
  ctx.textAlign = 'center';
  ctx.textBaseline = 'middle';
  ctx.lineWidth = 4 / k;
  ctx.strokeStyle = PAPER;
  ctx.fillStyle = INK;
  const text = `${v.labels.boss} · ${boss.hp} / ${boss.maxHp}`;
  ctx.strokeText(text, WORK_X, y + h / 2);
  ctx.fillText(text, WORK_X, y + h / 2);
  ctx.restore();
}

/** Порядок ближайших лучей: метки у окон по очереди, у первого — секунды.
 *  Игрок видит, куда бежать, до того как луч вышел. */
export function queueMarks(ctx: CanvasRenderingContext2D, v: View, k: number) {
  const b = v.state.boss;
  if (!b || v.state.phase !== 'fighting') return;
  const fs = Math.max(240, 11 / k);
  const taken = new Map<Side, number>();
  ctx.save();
  ctx.textAlign = 'center';
  ctx.textBaseline = 'middle';
  b.queue.forEach((side, i) => {
    const slot = taken.get(side) ?? 0;
    taken.set(side, slot + 1);
    const w = windowAt(side);
    const horizontal = side === 'top' || side === 'bottom';
    // У верхнего окна стоит сам босс: метки сбоку от него.
    const shift = side === 'top' ? (slot ? 2800 : -2800) : (slot - 0.5) * 900;
    const inset = 560;
    const x = horizontal ? w.x + shift : side === 'left' ? inset : ROOM_W - inset;
    const y = horizontal ? (side === 'top' ? inset : ROOM_H - inset) : w.y + shift;
    const first = i === 0;
    const pulse = first && !v.still ? 0.75 + Math.sin(v.now * 7) * 0.25 : 1;
    if (first) {
      ctx.setLineDash([140, 140]);
      ctx.strokeStyle = 'rgba(232,115,31,0.55)';
      ctx.lineWidth = 60;
      ctx.beginPath();
      ctx.moveTo(x, y);
      ctx.lineTo(WORK_X, WORK_Y);
      ctx.stroke();
      ctx.setLineDash([]);
    }
    const rad = (first ? 330 : 230) * (first ? 1 : 1);
    ctx.globalAlpha = first ? pulse : 0.7;
    ctx.fillStyle = first ? '#b0392b' : '#8a5a2b';
    ctx.strokeStyle = PAPER;
    ctx.lineWidth = 50;
    ctx.beginPath();
    ctx.arc(x, y, rad, 0, Math.PI * 2);
    ctx.stroke();
    ctx.fill();
    ctx.globalAlpha = 1;
    ctx.fillStyle = '#fffaf2';
    ctx.font = `800 ${first ? fs : fs * 0.8}px Inter, system-ui, sans-serif`;
    const secs = Math.max(0, Math.ceil(b.nextBeam / v.sps));
    ctx.fillText(first ? v.labels.sec.replace('{n}', String(secs)) : String(i + 1), x, y + fs * 0.05, rad * 1.7);
  });
  ctx.restore();
}

/** Огонь на работе: язык пламени по краю, свечение, кольцо тушения и круг на
 *  полу, где должна стоять карта. */
export function workFire(ctx: CanvasRenderingContext2D, v: View, k: number) {
  const fire = v.state.work.fire;
  if (fire <= 0) return;
  const size = WORK_RADIUS * 2.6;
  const x = WORK_X - size / 2;
  const y = WORK_Y - size / 2;
  const t = v.still ? 0 : v.now;
  ctx.save();
  // Свечение вокруг рамки работы.
  ctx.shadowColor = FLAME;
  ctx.shadowBlur = 260 + fire * 120;
  ctx.strokeStyle = `rgba(232,115,31,${0.35 + fire * 0.15})`;
  ctx.lineWidth = 110;
  roundRect(ctx, x - 20, y - 20, size + 40, size + 40, 110);
  ctx.stroke();
  ctx.shadowBlur = 0;
  // Языки пламени по верхнему и боковым краям; с уровнем их больше и они выше.
  const n = 4 + fire * 3;
  for (let i = 0; i < n; i++) {
    const u = (i + 0.5) / n;
    const edge = i % 3;
    const bx = edge === 0 ? x + size * u : edge === 1 ? x + 40 : x + size - 40;
    const by = edge === 0 ? y + 60 : y + size * (0.15 + 0.7 * u);
    const s = (360 + fire * 150) * (0.8 + 0.25 * Math.sin(t * 9 + i * 1.7));
    const lean = Math.sin(t * 6 + i) * 70;
    flamePath(ctx, bx, by, s, lean);
    ctx.fillStyle = FLAME;
    ctx.fill();
    flamePath(ctx, bx, by, s * 0.55, lean * 0.6);
    ctx.fillStyle = '#ffd36a';
    ctx.fill();
  }
  ctx.restore();

  if (v.state.phase !== 'fighting') return;
  const control = v.state.squad[v.state.control];
  const reach = WORK_RADIUS + FIGHTER_RADIUS + QUENCH_REACH;
  const inside = !!control && !control.fallen && Math.hypot(control.x - WORK_X, control.y - WORK_Y) <= reach;
  const aimed = aimOnWork(v);
  const active = inside && aimed;

  // Круг на полу: встань сюда. Полный и светлый, пока карта внутри.
  ctx.save();
  ctx.strokeStyle = inside ? WATER : 'rgba(63,108,140,0.55)';
  ctx.lineWidth = inside ? 60 : 40;
  if (!inside) ctx.setLineDash([160, 130]);
  ctx.fillStyle = inside ? 'rgba(63,108,140,0.08)' : 'rgba(63,108,140,0.03)';
  ctx.beginPath();
  ctx.arc(WORK_X, WORK_Y, reach, 0, Math.PI * 2);
  ctx.fill();
  ctx.stroke();
  ctx.setLineDash([]);
  ctx.font = `700 ${Math.max(260, 11 / k)}px Inter, system-ui, sans-serif`;
  ctx.textAlign = 'center';
  ctx.textBaseline = 'bottom';
  ctx.lineWidth = 4 / k;
  ctx.strokeStyle = PAPER;
  ctx.fillStyle = WATER;
  // В харде работа у нижней стены: подпись не уходит за край комнаты.
  const labelY = Math.min(WORK_Y + reach - 110, ROOM_H - 120);
  ctx.strokeText(v.labels.quench, WORK_X, labelY);
  ctx.fillText(v.labels.quench, WORK_X, labelY);
  ctx.restore();

  // Кольцо тушения вокруг работы: заполняется, пока выполнены оба условия.
  const ringR = WORK_RADIUS * 1.75;
  ctx.save();
  ctx.lineCap = 'round';
  ctx.strokeStyle = 'rgba(63,108,140,0.25)';
  ctx.lineWidth = 90;
  ctx.beginPath();
  ctx.arc(WORK_X, WORK_Y, ringR, 0, Math.PI * 2);
  ctx.stroke();
  const share = v.state.work.quench / QUENCH_STEPS;
  if (share > 0) {
    ctx.strokeStyle = WATER;
    ctx.lineWidth = 120;
    ctx.beginPath();
    ctx.arc(WORK_X, WORK_Y, ringR, -Math.PI / 2, -Math.PI / 2 + Math.PI * 2 * share);
    ctx.stroke();
  }
  ctx.restore();

  // Пар над работой, пока тушат.
  if (active && !v.still) {
    ctx.save();
    for (let i = 0; i < 6; i++) {
      const ph = (t * 0.9 + i / 6) % 1;
      ctx.globalAlpha = (1 - ph) * 0.45;
      ctx.fillStyle = '#e9eef0';
      ctx.beginPath();
      ctx.arc(WORK_X - 700 + i * 280 + Math.sin(t * 2 + i) * 60, WORK_Y - 500 - ph * 900, 120 + ph * 160, 0, Math.PI * 2);
      ctx.fill();
    }
    ctx.restore();
  }

  // Капля на работе зовёт навести на неё мышь; пока мышь там, её заменяет курсор.
  if (inside && !aimed) drop(ctx, WORK_X, WORK_Y, 560, v.still ? 0.9 : 0.55 + Math.sin(t * 5) * 0.35);
}

/** Уровень огня значками рядом со здоровьем работы. */
export function firePips(ctx: CanvasRenderingContext2D, v: View) {
  const fire = v.state.work.fire;
  if (fire <= 0) return;
  const size = WORK_RADIUS * 2.6;
  const barW = size + 140;
  const x0 = WORK_X + barW / 2 + 260;
  const y = WORK_Y - size / 2 - 220 - 190 / 2;
  ctx.save();
  for (let i = 0; i < FIRE_MAX; i++) {
    const on = i < fire;
    ctx.globalAlpha = on ? 1 : 0.25;
    flamePath(ctx, x0 + i * 330, y + 190, 360, 0);
    ctx.fillStyle = on ? FLAME : INK;
    ctx.fill();
  }
  ctx.restore();
}
