<!-- Следы порчи поверх фото работы: те же, что на поле боя. Растут и сходят
     плавно, а при починке по ним проходит блик. -->
<script lang="ts">
  import { marks } from '../draw';
  import type { Material } from '../engine';

  let { stage, material, seed, shine = 0 }: { stage: number; material: Material; seed: number; shine?: number } = $props();

  let cv = $state<HTMLCanvasElement | null>(null);
  let shown = 0;
  let from = 0;
  let at = 0;
  let target = -1;
  let sweepAt = -1;
  let lastShine = 0;
  let raf = 0;

  function paint(now: number) {
    const c = cv;
    if (!c) return;
    const r = c.getBoundingClientRect();
    const dpr = window.devicePixelRatio || 1;
    const w = Math.max(1, Math.round(r.width * dpr));
    if (c.width !== w) {
      c.width = w;
      c.height = w;
    }
    const ctx = c.getContext('2d');
    if (!ctx) return;
    ctx.clearRect(0, 0, w, w);
    const p = Math.min(1, (now - at) / 700);
    shown = from + (target - from) * p;
    marks(ctx, material, shown, 0, 0, w, seed);
    const s = (now - sweepAt) / 900;
    if (sweepAt >= 0 && s >= 0 && s <= 1) {
      const cx = -w * 0.3 + s * w * 1.6;
      const g = ctx.createLinearGradient(cx - w * 0.25, 0, cx + w * 0.25, w * 0.3);
      g.addColorStop(0, 'rgba(255,255,255,0)');
      g.addColorStop(0.5, 'rgba(255,255,255,0.7)');
      g.addColorStop(1, 'rgba(255,255,255,0)');
      ctx.fillStyle = g;
      ctx.fillRect(0, 0, w, w);
    }
    if (p < 1 || (s >= 0 && s <= 1)) raf = requestAnimationFrame(paint);
  }

  $effect(() => {
    if (!cv) return;
    if (stage !== target) {
      from = target < 0 ? stage : shown;
      target = stage;
      at = performance.now();
    }
    if (shine !== lastShine) {
      lastShine = shine;
      sweepAt = performance.now();
    }
    cancelAnimationFrame(raf);
    raf = requestAnimationFrame(paint);
    return () => cancelAnimationFrame(raf);
  });
</script>

<canvas bind:this={cv} aria-hidden="true"></canvas>

<style>
  canvas {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    pointer-events: none;
  }
</style>
