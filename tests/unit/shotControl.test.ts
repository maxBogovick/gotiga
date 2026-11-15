// @ts-nocheck
import test from 'node:test';
import assert from 'node:assert/strict';
import { autoTarget } from '../../src/lib/defence/shotControl.ts';

const game = (pests, fallen = false) => ({ control: 0, squad: [{ x: 1000, y: 1000, fallen }], pests });

test('aims at the living pest nearest to the controlled card', () => {
  const g = game([
    { x: 5000, y: 1000, hp: 5, kind: 'mouse' },
    { x: 2000, y: 1000, hp: 5, kind: 'moth' },
    { x: 1100, y: 1000, hp: 0, kind: 'mouse' },
  ]);
  assert.deepEqual(autoTarget(g), { x: 2000, y: 1000 });
});

test('beams are never a target; the boss only when nothing else is left', () => {
  const beams = [{ x: 1200, y: 1000, hp: 9, kind: 'sunbeam' }, { x: 1300, y: 1000, hp: 9, kind: 'fireBeam' }];
  assert.equal(autoTarget(game(beams)), null);
  const boss = { x: 1500, y: 1000, hp: 90, kind: 'sunBoss' };
  assert.deepEqual(autoTarget(game([...beams, boss])), { x: 1500, y: 1000 });
  assert.deepEqual(autoTarget(game([boss, { x: 9000, y: 1000, hp: 1, kind: 'mouse' }])), { x: 9000, y: 1000 });
});

test('no target without a game, without pests or with a fallen card', () => {
  assert.equal(autoTarget(null), null);
  assert.equal(autoTarget(game([])), null);
  assert.equal(autoTarget(game([{ x: 2000, y: 1000, hp: 5, kind: 'mouse' }], true)), null);
});

test('a card next to the burning work aims at the work to put the fire out', () => {
  const g = game([{ x: 1200, y: 1000, hp: 5, kind: 'mouse' }]);
  assert.deepEqual(autoTarget(g, { x: 2000, y: 1000, reach: 2580 }), { x: 2000, y: 1000 });
  assert.deepEqual(autoTarget(g, { x: 9000, y: 1000, reach: 2580 }), { x: 1200, y: 1000 });
});
