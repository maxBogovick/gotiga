// Молния: ломаная с делением пополам (смещение середины, потом половин), боковые
// ветви, широкое свечение и белая сердцевина. Форма держится ~50 мс и меняется:
// молния мерцает, а не дрожит каждый кадр. Только рисование.

function rng(seed: number) {
  let a = (seed * 2654435761) >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

type P = { x: number; y: number };

/** Ломаная от a к b: середина смещается поперёк на долю длины, потом так же каждая половина. */
function jag(a: P, b: P, rand: () => number, depth: number, spread: number): P[] {
  let pts = [a, b];
  let amp = Math.hypot(b.x - a.x, b.y - a.y) * spread;
  for (let d = 0; d < depth; d++) {
    const next: P[] = [pts[0]];
    for (let i = 1; i < pts.length; i++) {
      const p = pts[i - 1];
      const q = pts[i];
      const len = Math.hypot(q.x - p.x, q.y - p.y) || 1;
      const off = (rand() * 2 - 1) * amp;
      next.push({ x: (p.x + q.x) / 2 - ((q.y - p.y) / len) * off, y: (p.y + q.y) / 2 + ((q.x - p.x) / len) * off });
      next.push(q);
    }
    pts = next;
    amp *= 0.55;
  }
  return pts;
}

function rgba(hex: string, a: number): string {
  const m = /^#?([0-9a-f]{6})$/i.exec(hex);
  if (!m) return hex;
  const n = parseInt(m[1], 16);
  return `rgba(${n >> 16},${(n >> 8) & 255},${n & 255},${a})`;
}

function stroke(ctx: CanvasRenderingContext2D, pts: P[], width: number, color: string) {
  ctx.lineWidth = width;
  ctx.strokeStyle = color;
  ctx.beginPath();
  ctx.moveTo(pts[0].x, pts[0].y);
  for (let i = 1; i < pts.length; i++) ctx.lineTo(pts[i].x, pts[i].y);
  ctx.stroke();
}

export interface BoltOptions {
  color: string;
  /** Толщина сердцевины в единицах комнаты. */
  width: number;
  /** Видимость 0..1. */
  alpha: number;
  /** Время страницы: форма меняется каждые 50 мс. */
  now: number;
  seed: number;
  /** Сколько боковых ветвей. */
  branches?: number;
}

/** Молния от `(x1, y1)` к `(x2, y2)` со свечением; рисуется сложением цветов. */
export function drawBolt(ctx: CanvasRenderingContext2D, x1: number, y1: number, x2: number, y2: number, o: BoltOptions) {
  if (o.alpha <= 0) return;
  const rand = rng(o.seed * 7919 + Math.floor(o.now * 20));
  const a = { x: x1, y: y1 };
  const b = { x: x2, y: y2 };
  const main = jag(a, b, rand, 5, 0.15);
  const parts: [P[], number][] = [[main, 1]];
  // Ветви: от случайных точек главной линии, назад-вбок, вдвое тоньше.
  const nb = o.branches ?? 2;
  const dx = x2 - x1;
  const dy = y2 - y1;
  const len = Math.hypot(dx, dy) || 1;
  for (let i = 0; i < nb; i++) {
    const at = main[Math.floor((0.2 + rand() * 0.6) * (main.length - 1))];
    const side = rand() < 0.5 ? -1 : 1;
    const ang = Math.atan2(dy, dx) + side * (0.45 + rand() * 0.5);
    const l = len * (0.18 + rand() * 0.2);
    parts.push([jag(at, { x: at.x + Math.cos(ang) * l, y: at.y + Math.sin(ang) * l }, rand, 4, 0.22), 0.5]);
  }
  ctx.save();
  // Обычное наложение: на светлом полу сложение цветов выжигало молнию в белое и убирало цвет.
  ctx.lineCap = 'round';
  ctx.lineJoin = 'round';
  for (const [pts, k] of parts) {
    stroke(ctx, pts, o.width * 4.2 * k, rgba(o.color, 0.14 * o.alpha));
    stroke(ctx, pts, o.width * 2.2 * k, rgba(o.color, 0.32 * o.alpha));
    stroke(ctx, pts, o.width * 1.1 * k, rgba(o.color, 0.95 * o.alpha));
    stroke(ctx, pts, o.width * 0.4 * k, `rgba(255,255,255,${0.95 * o.alpha})`);
  }
  // Вспышки на концах: цветное свечение с небольшим белым центром.
  for (const e of [a, b]) {
    const g = ctx.createRadialGradient(e.x, e.y, 0, e.x, e.y, o.width * 4.5);
    g.addColorStop(0, `rgba(255,255,255,${0.95 * o.alpha})`);
    g.addColorStop(0.22, rgba(o.color, 0.7 * o.alpha));
    g.addColorStop(1, rgba(o.color, 0));
    ctx.fillStyle = g;
    ctx.beginPath();
    ctx.arc(e.x, e.y, o.width * 4.5, 0, Math.PI * 2);
    ctx.fill();
  }
  ctx.restore();
}
