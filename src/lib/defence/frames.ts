// Замер кадров волны для протокола боя (§ 32): сколько кадров, как долго шли, сколько
// застревали. Считает только сам замер, на ход игры не влияет. Включается, когда
// у партии включён протокол (`DefenceState.trace`); у остальных не вызывается.

import type { PageStats } from './types';

/** Кадр дольше этого считается заметным провалом, мс. */
export const SLOW_FRAME_MS = 50;
/** Сколько кадров держим: волна не длиннее 4 минут, с запасом на 120 кадров в секунду. */
const MAX_FRAMES = 4 * 60 * 120;

export class FrameMeter {
  private times: number[] = [];
  private slow = 0;

  reset() {
    this.times = [];
    this.slow = 0;
  }

  /** Длительность кадра в мс; пауза и остановка кадра сюда не попадают. */
  push(ms: number) {
    if (!Number.isFinite(ms) || ms < 0) return;
    // Лишние кадры не считаются нигде: иначе медленных стало бы больше, чем всех кадров.
    if (this.times.length >= MAX_FRAMES) return;
    this.times.push(ms);
    if (ms > SLOW_FRAME_MS) this.slow++;
  }

  summary(): Omit<PageStats, 'hashes' | 'wasm'> {
    const n = this.times.length;
    if (n === 0) return { frames: 0, avgMs: 0, p95Ms: 0, slowFrames: 0 };
    const sorted = [...this.times].sort((a, b) => a - b);
    const sum = sorted.reduce((s, v) => s + v, 0);
    return {
      frames: n,
      avgMs: Math.round((sum / n) * 100) / 100,
      p95Ms: Math.round(sorted[Math.min(n - 1, Math.floor(n * 0.95))] * 100) / 100,
      slowFrames: this.slow,
    };
  }
}
