<script lang="ts">
  // Мини-картинка пресета: вспышка у карты, снаряд со следом и попадание на одном
  // неподвижном кадре. Рисует те же функции, что игра, поэтому по ней видно вид сразу.
  import { drawImpact, drawMuzzle, drawProjectile } from '$lib/defence/attackfx';
  import type { FxPreset } from '$lib/defence/types';

  let { preset }: { preset: FxPreset } = $props();
  let canvas: HTMLCanvasElement;
  const W = 3600;
  const H = 2250;

  $effect(() => {
    const json = JSON.stringify(preset);
    const p: FxPreset = JSON.parse(json);
    const ctx = canvas?.getContext('2d');
    if (!ctx) return;
    const dpr = window.devicePixelRatio || 1;
    const w = 160;
    const h = 100;
    canvas.width = w * dpr;
    canvas.height = h * dpr;
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.fillStyle = '#e9dcc4';
    ctx.fillRect(0, 0, w, h);
    ctx.save();
    ctx.scale(w / W, h / H);
    // Герой: портретная карта с головой и плечами, чтобы не походить на галочку.
    ctx.fillStyle = '#e8d3b4';
    ctx.strokeStyle = '#6f3b24';
    ctx.lineWidth = 34;
    ctx.beginPath();
    ctx.roundRect(190, H / 2 - 430, 620, 860, 90);
    ctx.fill();
    ctx.stroke();
    ctx.fillStyle = '#6f3b24';
    ctx.beginPath();
    ctx.arc(500, H / 2 - 120, 130, 0, Math.PI * 2);
    ctx.fill();
    ctx.beginPath();
    ctx.ellipse(500, H / 2 + 250, 220, 190, 0, Math.PI, 0);
    ctx.fill();
    ctx.fillStyle = '#8a6a52';
    ctx.beginPath();
    ctx.arc(3150, H / 2, 300, 0, Math.PI * 2);
    ctx.fill();
    drawImpact(ctx, p, 3050, H / 2, 0.25, 3);
    drawMuzzle(ctx, p, 800, H / 2, 0, 0.25);
    const trail = Array.from({ length: 12 }, (_, i) => ({ x: 1100 + i * 110, y: H / 2 }));
    drawProjectile(ctx, p, { id: 1, x: 2400, y: H / 2, vx: 1, vy: 0, area: 0 }, trail, 1.2);
    ctx.restore();
  });
</script>

<canvas bind:this={canvas} width="160" height="100"></canvas>

<style>
  canvas {
    display: block;
    width: 100%;
    height: auto;
    aspect-ratio: 160 / 100;
  }
</style>
