// Запускается Node напрямую (`npm run test:unit`).
// @ts-nocheck
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { LIBRARY, defaultFor, impactFor, newPreset, projectileOf, randomPreset, ringOf, withRaceColors } from '../../src/lib/defence/attackfx.ts';

test('default look follows the race and the damage channel, and is the same object each time', () => {
  const mage = { raceNameEn: 'Mages', attackChannel: 'magic' };
  assert.equal(defaultFor(mage).projectile.kind, 'orb');
  assert.equal(defaultFor({ raceNameEn: 'Witches', attackChannel: 'magic' }).projectile.kind, 'shadow');
  assert.equal(defaultFor({ raceNameEn: 'Mermen', attackChannel: 'physical' }).projectile.kind, 'ice');
  assert.equal(defaultFor({ raceNameEn: 'Dwarves', attackChannel: 'physical' }).projectile.kind, 'bolt');
  assert.equal(defaultFor(mage), defaultFor(mage));
  assert.equal(defaultFor(null).projectile.kind, 'bolt');
});

test('new presets do not share parts with the starting sets', () => {
  const a = newPreset('a', 'A', 'fire');
  const b = newPreset('b', 'B', 'fire');
  a.projectile.color = '#000000';
  assert.notEqual(b.projectile.color, '#000000');
});

test('throw changes the projectile only when it is thrown', () => {
  const p = newPreset('a', 'A', 'orb');
  p.throw = { kind: 'fire', color: '#ff0000', size: 200 };
  assert.equal(projectileOf(p, false), p.projectile);
  assert.deepEqual([projectileOf(p, true).kind, projectileOf(p, true).color, projectileOf(p, true).size], ['fire', '#ff0000', 200]);
  p.throw = { kind: '', color: '', size: 0 };
  assert.equal(projectileOf(p, true), p.projectile);
});

test('area and special change the hit; a plain shot keeps the preset', () => {
  const p = newPreset('a', 'A', 'orb');
  p.area = { kind: 'cross', color: '#00ff00', size: 150 };
  assert.equal(impactFor(p, 'shot'), p);
  const hit = impactFor(p, 'area').impact;
  assert.deepEqual([hit.kind, hit.color, hit.size], ['cross', '#00ff00', 150]);
  p.throw = { kind: 'fire', color: '#123456', size: 0 };
  assert.equal(impactFor(p, 'throw').impact.kind, p.impact.kind);
  assert.equal(impactFor(p, 'throw').impact.color, '#123456');
});

test('ring colour and size come from the ability or the hit', () => {
  const p = newPreset('a', 'A', 'orb');
  assert.deepEqual(ringOf(p, 'special'), { color: p.impact.color, size: 1 });
  p.special = { kind: '', color: '#abcdef', size: 250 };
  assert.deepEqual(ringOf(p, 'special'), { color: '#abcdef', size: 2.5 });
});

test('random variant keeps what is locked', () => {
  const p = newPreset('a', 'A', 'ice');
  p.sound = { shot: 'ice', hit: 'ice', volume: 33 };
  for (let i = 0; i < 20; i++) {
    const r = randomPreset(p, { kind: true, colors: true, sound: true });
    assert.equal(r.projectile.kind, 'ice');
    assert.equal(r.projectile.color, p.projectile.color);
    assert.equal(r.sound.shot, 'ice');
    assert.equal(r.sound.volume, 33);
  }
  assert.equal(randomPreset(p).sound.volume, 33);
});

test('race colours replace only colours', () => {
  const p = newPreset('a', 'A', 'fire');
  const r = withRaceColors(p, { raceNameEn: 'Mages', attackChannel: 'magic' });
  assert.equal(r.projectile.kind, 'fire');
  assert.equal(r.projectile.size, p.projectile.size);
  assert.equal(r.projectile.color, defaultFor({ raceNameEn: 'Mages', attackChannel: 'magic' }).projectile.color);
});

test('every ready-made preset fits the limits the server enforces', () => {
  const hex = /^#[0-9a-f]{6}$/i;
  assert.equal(new Set(LIBRARY.map((e) => e.id)).size, LIBRARY.length);
  for (const { preset: p } of LIBRARY) {
    for (const c of [p.projectile.color, p.projectile.color2, p.muzzle.color, p.impact.color]) assert.match(c, hex, p.id);
    for (const n of [p.projectile.size, p.muzzle.size, p.impact.size]) assert.ok(n >= 40 && n <= 400, p.id);
    for (const n of [p.projectile.glow, p.projectile.trail, p.projectile.spin, p.impact.shake, p.impact.freeze]) assert.ok(n >= 0 && n <= 100, p.id);
    assert.ok(p.muzzle.particles <= 40 && p.impact.particles <= 40, p.id);
    for (const a of [p.throw, p.area, p.special]) assert.ok(a.size === 0 || (a.size >= 40 && a.size <= 400), p.id);
  }
});
