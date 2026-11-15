// Запускается Node напрямую (`npm run test:unit`): замер кадров для протокола боя.
// @ts-nocheck
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { FrameMeter, SLOW_FRAME_MS } from '../../src/lib/defence/frames.ts';

test('an empty meter reports zeros', () => {
  assert.deepEqual(new FrameMeter().summary(), { frames: 0, avgMs: 0, p95Ms: 0, slowFrames: 0 });
});

test('the meter counts frames, the average, the 95th percentile and the slow ones', () => {
  const m = new FrameMeter();
  for (let i = 0; i < 95; i++) m.push(10);
  for (let i = 0; i < 5; i++) m.push(80);
  const s = m.summary();
  assert.equal(s.frames, 100);
  assert.equal(s.avgMs, 13.5);
  assert.equal(s.p95Ms, 80);
  assert.equal(s.slowFrames, 5);
  assert.ok(80 > SLOW_FRAME_MS && 10 <= SLOW_FRAME_MS);
});

test('nonsense durations are ignored and reset starts a new wave', () => {
  const m = new FrameMeter();
  m.push(NaN);
  m.push(-5);
  m.push(Infinity);
  assert.equal(m.summary().frames, 0);
  m.push(16);
  assert.equal(m.summary().frames, 1);
  m.reset();
  assert.equal(m.summary().frames, 0);
});
