<script lang="ts">
  // Предпросмотр вида удара: карта слева, три мишени справа. Рисует те же функции,
  // что и поле игры (`attackfx.ts`, `fx.ts`), поэтому вид совпадает с игрой.
  // Время идёт своё и может замедляться: так видно ход вспышки и попадания.
  import { onMount } from 'svelte';
  import { webPublicUrl } from '$lib/api';
  import { FIGHTER_RADIUS } from '$lib/defence/engine';
  import { sfx } from '$lib/sfx';
  import type { BattleCard } from '$lib/types/api';
  import { ROOM_H, ROOM_W } from '$lib/defence/engine';
  import { Fx, type FxLevel } from '$lib/defence/fx';
  import { IMPACT_SECONDS, MUZZLE_SECONDS, type Act, drawImpact, drawMuzzle, impactFor, ringOf } from '$lib/defence/attackfx';
  import type { FxPreset } from '$lib/defence/types';
  import { drawShot, onHit, onShot, type Dyn } from '$lib/defence/dynamics';

  let {
    preset,
    card,
    images = {},
    level = 'full',
    loop = true,
    slow = false,
    sound = true,
    dyn = null,
    seq = ['shot', 'shot', 'throw', 'area'],
    gap = 1.6,
  }: { preset: FxPreset; card?: BattleCard; images?: Record<string, string>; level?: FxLevel; loop?: boolean; slow?: boolean; sound?: boolean; dyn?: Dyn | null; seq?: Act[]; gap?: number } = $props();

  const HERO = { x: 2600, y: 5000 };
  // Размеры как в игре: карта — радиус 380 (`FIGHTER_RADIUS`), мышь — 650 в ширину.
  const TARGETS = [
    { x: 11200, y: 3000 },
    { x: 12600, y: 5000 },
    { x: 11200, y: 7000 },
  ];
  const SPEED = 14_000;

  interface Sh {
    id: number;
    x: number;
    y: number;
    vx: number;
    vy: number;
    area: number;
    target: number;
    speed: number;
    act: Act;
    born: number;
  }
  interface Ring {
    x: number;
    y: number;
    born: number;
    r: number;
    color: string;
  }

  let canvas: HTMLCanvasElement;
  let box: HTMLDivElement;
  let cssW = 0;
  let cssH = 0;
  let raf = 0;
  let lastT = 0;
  let now = 0;
  let followAcc = 0;
  let autoAt = 0.4;
  let cycle = 0;
  let aimAt = 0;
  let art: HTMLImageElement | null = null;
  const fx = new Fx();
  $effect(() => fx.set(level));
  $effect(() => fx.setDyn(dyn));
  let room: HTMLImageElement | null = null;
  let mouse: HTMLImageElement | null = null;
  $effect(() => {
    for (const key of ['room', 'mouse'] as const) {
      const src = images[key] ? (webPublicUrl(images[key]) ?? images[key]) : null;
      if (!src) {
        if (key === 'room') room = null;
        else mouse = null;
        continue;
      }
      const img = new Image();
      img.onload = () => (key === 'room' ? (room = img) : (mouse = img));
      img.src = src;
    }
  });
  let shots: Sh[] = [];
  let rings: Ring[] = [];
  let pending: { at: number; target: number; act: Act }[] = [];
  let nextId = 1;

  $effect(() => {
    const src = card?.artUrl ? (webPublicUrl(card.artUrl) ?? card.artUrl) : null;
    if (!src) {
      art = null;
      return;
    }
    const img = new Image();
    img.onload = () => (art = img);
    img.src = src;
  });

  /** Один удар: способность и цель. Звук идёт от выбора «Звук». */
  export function fire(act: Act) {
    const target = aimAt++ % TARGETS.length;
    const t = TARGETS[target];
    const angle = Math.atan2(t.y - HERO.y, t.x - HERO.x);
    if (act === 'shot' || act === 'throw') {
      const speed = act === 'throw' ? SPEED * 0.7 : SPEED;
      shots.push({ id: nextId++, x: HERO.x, y: HERO.y, vx: Math.cos(angle) * speed, vy: Math.sin(angle) * speed, area: act === 'throw' ? 1 : 0, target, speed, act, born: now });
      fx.muzzle(HERO.x, HERO.y, angle, now, preset);
      if (dyn) onShot(fx, dyn, 'hero', HERO.x, HERO.y, angle, preset.muzzle.color, now);
      else fx.kick('hero', -Math.cos(angle) * 260, -Math.sin(angle) * 260, now, 0.12);
      if (sound) sfx.fx(preset.sound.shot, () => sfx.shot(), 'preview-shot', preset.sound.volume);
    } else {
      const big = act === 'special';
      const ring = ringOf(preset, big ? 'special' : 'area');
      rings.push({ x: HERO.x, y: HERO.y, born: now, r: (big ? 6500 : 3200) * ring.size, color: ring.color });
      if (big) {
        fx.burst(HERO.x, HERO.y, 36, ring.color, 7000, now);
        fx.shake(0.8);
      } else fx.shake(0.3);
      for (let i = 0; i < TARGETS.length; i++) pending.push({ at: now + (big ? 0.45 : 0.3) + i * 0.05, target: i, act });
    }
  }

  function land(target: number, act: Act) {
    const t = TARGETS[target];
    fx.hit(`t${target}`, now);
    fx.impact(impactFor(preset, act), t.x, t.y, now);
    if (dyn && (act === 'shot' || act === 'throw')) onHit(fx, dyn, `t${target}`, t.x, t.y, Math.atan2(t.y - HERO.y, t.x - HERO.x), preset.impact.color, now);
    if (sound) sfx.fx(preset.sound.hit, () => sfx.hit(true, 'mouse'), 'preview-hit', preset.sound.volume);
  }

  function step(dt: number) {
    now += dt;
    // Остановка кадра от попадания: всё стоит, кроме отклика.
    if (fx.frozen(now)) {
      fx.update(dt, now);
      return;
    }
    for (const s of shots) {
      const t = TARGETS[s.target];
      const d = Math.hypot(t.x - s.x, t.y - s.y);
      const move = s.speed * dt;
      if (d <= move + 300) {
        s.speed = -1;
        land(s.target, s.act);
      } else {
        s.x += (s.vx / s.speed) * move;
        s.y += (s.vy / s.speed) * move;
      }
    }
    shots = shots.filter((s) => s.speed > 0);
    followAcc += dt;
    while (followAcc >= 1 / 30) {
      followAcc -= 1 / 30;
      fx.follow(shots);
    }
    const due = pending.filter((p) => p.at <= now);
    pending = pending.filter((p) => p.at > now);
    for (const p of due) land(p.target, p.act);
    rings = rings.filter((r) => now - r.born < 0.5);
    fx.update(dt, now);
    if (loop && now >= autoAt) {
      fire(seq[cycle++ % seq.length]);
      autoAt = now + gap;
    }
  }

  function frame(t: number) {
    raf = requestAnimationFrame(frame);
    const dt = Math.min(0.05, (t - lastT) / 1000) * (slow ? 0.25 : 1) * fx.timeScale();
    lastT = t;
    if (dt > 0) step(dt);
    paint();
  }

  function paint() {
    const ctx = canvas?.getContext('2d');
    if (!ctx || !cssW) return;
    const dpr = window.devicePixelRatio || 1;
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.clearRect(0, 0, cssW, cssH);
    const k = cssW / ROOM_W;
    ctx.save();
    ctx.scale(k, k);
    const sh = fx.shakeOffset();
    if (sh.x || sh.y || sh.rot) {
      ctx.translate(ROOM_W / 2, ROOM_H / 2);
      ctx.rotate(sh.rot);
      ctx.scale(sh.scale, sh.scale);
      ctx.translate(-ROOM_W / 2 + sh.x, -ROOM_H / 2 + sh.y);
    }
    ctx.fillStyle = '#e9dcc4';
    ctx.fillRect(0, 0, ROOM_W, ROOM_H);
    if (room) {
      ctx.drawImage(room, 0, 0, ROOM_W, ROOM_H);
    } else {
      ctx.strokeStyle = '#d8c6b1';
      ctx.lineWidth = 30;
      for (let y = 0; y <= ROOM_H; y += 2500) {
        ctx.beginPath();
        ctx.moveTo(0, y);
        ctx.lineTo(ROOM_W, y);
        ctx.stroke();
      }
    }
    for (let i = 0; i < TARGETS.length; i++) target(ctx, i);
    hero(ctx);
    for (const r of rings) {
      const a = (now - r.born) / 0.5;
      ctx.save();
      ctx.globalAlpha = 1 - a;
      ctx.strokeStyle = r.color;
      ctx.lineWidth = 90 * (1 - a);
      ctx.beginPath();
      ctx.arc(r.x, r.y, r.r * (0.2 + 0.8 * a), 0, Math.PI * 2);
      ctx.stroke();
      ctx.restore();
    }
    for (const s of shots) drawShot(ctx, preset, s, fx.flags.shot ? fx.trails.get(s.id) : undefined, now, dyn, now - s.born, !fx.flags.shot);
    for (const i of fx.impacts) {
      const a = (now - i.born) / IMPACT_SECONDS;
      if (a >= 0 && a <= 1) drawImpact(ctx, i.preset, i.x, i.y, a, i.seed);
    }
    for (const m of fx.muzzles) {
      const a = (now - m.born) / MUZZLE_SECONDS;
      if (m.preset && a >= 0 && a <= 1) drawMuzzle(ctx, m.preset, m.x, m.y, m.angle, a);
    }
    for (const p of fx.particles) {
      ctx.globalAlpha = Math.max(0, 1 - (now - p.born) / p.life);
      ctx.fillStyle = p.color;
      ctx.beginPath();
      ctx.arc(p.x, p.y, p.r, 0, Math.PI * 2);
      ctx.fill();
    }
    ctx.globalAlpha = 1;
    ctx.restore();
  }

  function hero(ctx: CanvasRenderingContext2D) {
    const pose = fx.pose('hero', now);
    const r = FIGHTER_RADIUS * 1.15;
    ctx.save();
    ctx.translate(HERO.x + pose.dx, HERO.y + pose.dy);
    ctx.fillStyle = 'rgba(52,37,28,0.18)';
    ctx.beginPath();
    ctx.ellipse(0, r * 0.9, r * 0.8, r * 0.25, 0, 0, Math.PI * 2);
    ctx.fill();
    ctx.beginPath();
    ctx.roundRect(-r, -r, r * 2, r * 2, 160);
    ctx.fillStyle = '#fff6e8';
    ctx.fill();
    if (art) {
      ctx.save();
      ctx.clip();
      const q = Math.max((r * 2) / art.width, (r * 2) / art.height);
      ctx.drawImage(art, (-art.width * q) / 2, (-art.height * q) / 2, art.width * q, art.height * q);
      ctx.restore();
    }
    ctx.strokeStyle = '#6f3b24';
    ctx.lineWidth = 50;
    ctx.beginPath();
    ctx.roundRect(-r, -r, r * 2, r * 2, 160);
    ctx.stroke();
    ctx.restore();
  }

  function target(ctx: CanvasRenderingContext2D, i: number) {
    const t = TARGETS[i];
    const pose = fx.pose(`t${i}`, now);
    const r = 325;
    ctx.save();
    ctx.translate(t.x + pose.dx, t.y + pose.dy);
    ctx.fillStyle = 'rgba(52,37,28,0.18)';
    ctx.beginPath();
    ctx.ellipse(0, r * 0.8, r * 0.9, r * 0.25, 0, 0, Math.PI * 2);
    ctx.fill();
    ctx.scale(pose.sx, pose.sy);
    if (mouse) {
      ctx.drawImage(mouse, -r, -r, r * 2, (r * 2 * mouse.height) / mouse.width);
    } else {
      ctx.fillStyle = '#8a6a52';
      ctx.beginPath();
      ctx.arc(0, 0, r, 0, Math.PI * 2);
      ctx.fill();
      ctx.fillStyle = '#34251c';
      for (const sx of [-1, 1]) {
        ctx.beginPath();
        ctx.arc(sx * r * 0.35, -r * 0.15, r * 0.12, 0, Math.PI * 2);
        ctx.fill();
      }
    }
    if (pose.flash > 0) {
      ctx.globalAlpha = pose.flash * 0.9;
      ctx.fillStyle = '#fff';
      ctx.beginPath();
      ctx.arc(0, 0, r, 0, Math.PI * 2);
      ctx.fill();
    }
    ctx.restore();
  }

  onMount(() => {
    const observer = new ResizeObserver(([entry]) => {
      cssW = entry.contentRect.width;
      cssH = (cssW * ROOM_H) / ROOM_W;
      const dpr = window.devicePixelRatio || 1;
      canvas.width = Math.round(cssW * dpr);
      canvas.height = Math.round(cssH * dpr);
      canvas.style.height = `${cssH}px`;
    });
    observer.observe(box);
    // Цикл и звук идут, только пока предпросмотр виден: вкладка раздела
    // скрыта (hidden) или окно в фоне — останавливаем.
    let inView = false;
    const sync = () => {
      const run = inView && !document.hidden;
      if (run && !raf) {
        lastT = performance.now();
        raf = requestAnimationFrame(frame);
      } else if (!run && raf) {
        cancelAnimationFrame(raf);
        raf = 0;
      }
    };
    const seen = new IntersectionObserver(([entry]) => {
      inView = entry.isIntersecting;
      sync();
    });
    seen.observe(box);
    document.addEventListener('visibilitychange', sync);
    return () => {
      cancelAnimationFrame(raf);
      raf = 0;
      observer.disconnect();
      seen.disconnect();
      document.removeEventListener('visibilitychange', sync);
    };
  });
</script>

<div bind:this={box} class="box"><canvas bind:this={canvas}></canvas></div>

<style>
  .box {
    width: 100%;
    border: 1px solid #d8c6b1;
    background: #e9dcc4;
    overflow: hidden;
  }
  canvas {
    display: block;
    width: 100%;
  }
</style>
