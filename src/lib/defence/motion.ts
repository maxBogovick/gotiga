// Движения карт (§ 11) на холсте «Обороны работы». Набор тот же, что у сцены
// боя: `GET /battles/motions`, выбор по карте и расе — `motionFor`, длина —
// `motionSpan`. Сцена боя рисует движение CSS-анимациями (`stage()`), а здесь
// холст, поэтому те же жесты пересчитаны в рисование кадра: тело — сдвиг,
// поворот и масштаб, свет — `ctx.filter`, рисунок — кадр полосы. Амплитуды
// взяты из `@keyframes` в `BattleMotionStage.svelte`; поменяли там — сверить
// здесь. При prefers-reduced-motion страница движения не запускает вовсе, как
// `stage()` при `calm`.

import { motionSpan } from '$lib/battles';
import type { GestureBody, Motion, MotionGesture } from '$lib/types/api';

/** Ширина клетки боя в единицах комнаты: размеры жестов даны в % клетки. */
export const CELL = 1000;
/** Клетка боя 3:4: полосы кадров нарисованы под неё. */
const CELL_TALL = 4 / 3;
/** Сколько единиц комнаты — один пиксель клетки боя: амплитуды тела в CSS
 *  даны пикселями при клетке около 120 px. */
const PX = CELL / 120;

export interface Spot {
  x: number;
  y: number;
}

export interface Playing {
  motion: Motion;
  /** Секунда страницы, когда движение началось. */
  t0: number;
  /** Ключ тела бьющего и цели: `f0`…`f2` — карты, `p<id>` — вредители. */
  striker: string;
  target: string | null;
  from: Spot;
  to: Spot | null;
}

/** Как тело стоит в это мгновение. */
export interface Pose {
  dx: number;
  dy: number;
  rot: number;
  scale: number;
  alpha: number;
  filter: string;
}

const REST: Pose = { dx: 0, dy: 0, rot: 0, scale: 1, alpha: 1, filter: '' };

export function spanSeconds(m: Motion): number {
  return motionSpan(m) / 1000;
}

/** Мгновение первого жеста, обращённого к цели, в секундах: тогда удар
 *  «доходит», и число урона показывается тогда же. */
export function landSeconds(m: Motion): number {
  const at = m.gestures.filter((g) => g.whom !== 'striker').map((g) => g.at || 0);
  return at.length ? Math.min(...at) / 1000 : 0;
}

function ease(t: number) {
  return 1 - (1 - t) * (1 - t);
}

/** Доля жеста 0..1 или null, если его время ещё не пришло или ушло. */
function share(g: MotionGesture, ms: number): number | null {
  const at = Math.max(0, g.at || 0);
  const dur = Math.max(1, g.dur || 0);
  if (ms < at || ms > at + dur) return null;
  return (ms - at) / dur;
}

/** Ключевые точки как в CSS: [доля, значение], между ними — по прямой. */
function keys(t: number, points: [number, number][]): number {
  for (let i = 1; i < points.length; i++) {
    const [a, va] = points[i - 1];
    const [b, vb] = points[i];
    if (t <= b) return va + ((vb - va) * (t - a)) / Math.max(1e-6, b - a);
  }
  return points[points.length - 1][1];
}

/** Жест тела; `lx/ly` — единичный вектор к цели (у цели — прочь от бьющего). */
function body(kind: GestureBody, t: number, lx: number, ly: number, p: Pose) {
  const reach = CELL * 0.33;
  switch (kind) {
    case 'lunge': {
      const k = keys(ease(t), [[0, 0], [0.55, 1], [1, 0]]);
      p.dx = lx * reach * k;
      p.dy = ly * reach * k;
      break;
    }
    case 'flinch': {
      const k = keys(t, [[0, 0], [0.4, 1], [1, 0]]);
      p.dx = lx * 3 * PX * k;
      p.dy = ly * 3 * PX * k;
      break;
    }
    case 'shiver':
      p.dx = keys(t, [[0, 0], [0.25, -2], [0.6, 2], [1, 0]]) * PX;
      break;
    case 'sink':
      p.alpha = 1 - t;
      p.dy = 6 * PX * t;
      break;
    case 'rise':
      p.dy = keys(t, [[0, 0], [0.45, -4], [1, 0]]) * PX;
      break;
    case 'swell':
      p.alpha = t;
      p.scale = 0.96 + 0.04 * t;
      break;
    case 'bow':
      p.rot = (keys(t, [[0, 0], [0.5, -2.5], [1, 0]]) * Math.PI) / 180;
      break;
    case 'draw': {
      const k = keys(ease(t), [[0, 0], [0.45, -0.7], [0.62, 0.65], [1, 0]]);
      p.dx = lx * reach * k;
      p.dy = ly * reach * k;
      break;
    }
    case 'recoil': {
      const k = keys(t, [[0, 0], [0.3, 0.55], [1, 0]]);
      p.dx = lx * reach * k;
      p.dy = ly * reach * k;
      break;
    }
    case 'heave': {
      const up = keys(t, [[0, 0], [0.4, -12], [0.62, 0], [1, 0]]) * PX;
      const fwd = keys(t, [[0, 0], [0.4, 0], [0.62, 0.85], [1, 0]]);
      p.dx = lx * reach * fwd;
      p.dy = up + ly * reach * fwd;
      p.rot = (keys(t, [[0, 0], [0.4, -5], [0.62, 3], [1, 0]]) * Math.PI) / 180;
      break;
    }
    case 'shudder':
      p.dx = keys(t, [[0, 0], [0.18, -6], [0.44, 6], [0.72, -3], [1, 0]]) * PX;
      p.dy = keys(t, [[0, 0], [0.18, 2], [0.44, -2], [0.72, 0], [1, 0]]) * PX;
      p.rot = (keys(t, [[0, 0], [0.18, -2.2], [0.44, 2.2], [0.72, -1], [1, 0]]) * Math.PI) / 180;
      break;
    case 'sway':
      p.rot = (keys(t, [[0, 0], [0.5, -3.4], [1, 0]]) * Math.PI) / 180;
      p.dy = keys(t, [[0, 0], [0.5, -5], [1, 0]]) * PX;
      break;
    case 'loom':
      p.scale = keys(t, [[0, 1], [0.45, 1.14], [1, 1]]);
      break;
    default:
      break;
  }
}

function light(kind: GestureBody, t: number): string {
  if (kind === 'kindle') {
    const k = keys(t, [[0, 0], [0.45, 1], [1, 0]]);
    return `brightness(${1 + 0.32 * k}) saturate(${1 + 0.22 * k})`;
  }
  if (kind === 'blanch') {
    const k = keys(t, [[0, 0], [0.4, 1], [1, 0]]);
    return `saturate(${1 - 0.8 * k}) brightness(${1 + 0.1 * k})`;
  }
  if (kind === 'wither') return `brightness(${1 - 0.32 * t}) saturate(${1 - 0.5 * t})`;
  return '';
}

const LIGHTS = new Set<GestureBody>(['kindle', 'blanch', 'wither']);

/** Позы тел в это мгновение: по ключу тела. Как в CSS, из двух движений
 *  одного тела побеждает последнее, а свет складывается. */
export function poses(playing: Playing[], now: number): Map<string, Pose> {
  const out = new Map<string, Pose>();
  for (const pl of playing) {
    const ms = (now - pl.t0) * 1000;
    const to = pl.to ?? pl.from;
    const d = Math.hypot(to.x - pl.from.x, to.y - pl.from.y) || 1;
    const lx = (to.x - pl.from.x) / d;
    const ly = (to.y - pl.from.y) / d;
    for (const g of pl.motion.gestures) {
      if (!g.body || g.body === 'none') continue;
      if (g.whom !== 'striker' && g.whom !== 'target') continue;
      const key = g.whom === 'striker' ? pl.striker : pl.target;
      if (!key) continue;
      const t = share(g, ms);
      // Потемнение держится до конца движения (`wither` в CSS без возврата).
      const tt = t ?? (g.body === 'wither' && ms > (g.at || 0) ? 1 : null);
      if (tt === null) continue;
      const p = out.get(key) ?? { ...REST };
      if (LIGHTS.has(g.body)) p.filter = `${p.filter} ${light(g.body, tt)}`.trim();
      else body(g.body, tt, lx, ly, p);
      out.set(key, p);
    }
  }
  return out;
}

const images = new Map<string, HTMLImageElement>();

export function motionImage(src: string): HTMLImageElement {
  let img = images.get(src);
  if (!img) {
    img = new Image();
    img.decoding = 'async';
    img.src = src;
    images.set(src, img);
  }
  return img;
}

/** Заранее загрузить картинки движений, чтобы первый удар не был пустым. */
export function preload(motions: (Motion | null)[]) {
  for (const m of motions) for (const g of m?.gestures ?? []) if (g.image) motionImage(g.image);
}

function fade(g: MotionGesture, t: number): number {
  switch (g.fade) {
    case 'in':
      return t;
    case 'out':
      return 1 - t;
    case 'inOut':
      return t < 0.5 ? t * 2 : (1 - t) * 2;
    default:
      return 1;
  }
}

/** Рисунки движений: кадры полос на бьющем и на цели, полёт, луч. */
export function drawMotes(ctx: CanvasRenderingContext2D, playing: Playing[], now: number, roomW: number, roomH: number) {
  const layered: { layer: number; run: () => void }[] = [];
  for (const pl of playing) {
    const ms = (now - pl.t0) * 1000;
    const to = pl.to ?? pl.from;
    const angle = Math.atan2(to.y - pl.from.y, to.x - pl.from.x);
    for (const g of pl.motion.gestures) {
      if (!g.image) continue;
      const t = share(g, ms);
      if (t === null) continue;
      const img = motionImage(g.image);
      if (!img.complete || !img.naturalWidth) continue;
      const frames = Math.max(1, Math.min(24, g.frames || 1));
      const frame = Math.min(frames - 1, Math.floor(t * frames));
      const fw = img.naturalWidth / frames;
      const w = (CELL * (g.size || 0)) / 100;
      const h = w * CELL_TALL;
      const alpha = fade(g, t);
      layered.push({
        layer: g.layer || 1,
        run: () => {
          ctx.save();
          ctx.globalAlpha = alpha;
          if (g.whom === 'beam') {
            const len = Math.hypot(to.x - pl.from.x, to.y - pl.from.y);
            ctx.translate(pl.from.x, pl.from.y);
            ctx.rotate(angle);
            ctx.drawImage(img, frame * fw, 0, fw, img.naturalHeight, 0, -h / 2, len, h);
          } else if (g.whom === 'field') {
            ctx.drawImage(img, frame * fw, 0, fw, img.naturalHeight, 0, 0, roomW, roomH);
          } else {
            let x: number;
            let y: number;
            if (g.whom === 'flight') {
              const k = ease(t);
              x = pl.from.x + (to.x - pl.from.x) * k;
              y = pl.from.y + (to.y - pl.from.y) * k;
            } else {
              const at = g.whom === 'target' ? to : pl.from;
              x = at.x;
              y = at.y;
            }
            x += (CELL * (g.nudgeX || 0)) / 100;
            y += (CELL * CELL_TALL * (g.nudgeY || 0)) / 100;
            ctx.translate(x, y);
            if (g.turn === 'toTarget') ctx.rotate(angle);
            else if (g.turn === 'mirror') ctx.scale(-1, 1);
            ctx.drawImage(img, frame * fw, 0, fw, img.naturalHeight, -w / 2, -h / 2, w, h);
          }
          ctx.restore();
        },
      });
    }
  }
  layered.sort((a, b) => a.layer - b.layer).forEach((l) => l.run());
}
