// @ts-nocheck
// Ввод мест на одном экране (`src/lib/defence/coop/inputs.ts`): клавиатуры, мышь, геймпады, раскладка.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  HELD_DOWN, HELD_LEFT, HELD_RIGHT, HELD_UP, KEYS, PRESS_ACT, PRESS_SPECIAL,
  defaultSources, keyDrop, keyHeld, keyOwner, keyPress, mouseHeld, nextFree, padState, validAssignment, SOURCES,
} from '../../src/lib/defence/coop/inputs.ts';

test('the two keyboards share no key, so two players never move each other', () => {
  const a = new Set([...Object.keys(KEYS.kbA.move), ...Object.keys(KEYS.kbA.press)]);
  const b = new Set([...Object.keys(KEYS.kbB.move), ...Object.keys(KEYS.kbB.press)]);
  for (const k of a) assert.ok(!b.has(k), `клавиша ${k} у обеих половин`);
});

test('each half of the keyboard moves only its own seat', () => {
  const codes = new Set(['KeyW', 'KeyD', 'ArrowLeft']);
  assert.equal(keyHeld('kbA', codes), HELD_UP | HELD_RIGHT);
  assert.equal(keyHeld('kbB', codes), HELD_LEFT);
  assert.equal(keyHeld('kbA', new Set()), 0);
});

test('abilities and the special press come from the right half only', () => {
  assert.equal(keyPress('kbA', 'Digit1'), PRESS_ACT[0]);
  assert.equal(keyPress('kbA', 'Comma'), 0);
  assert.equal(keyPress('kbB', 'Comma'), PRESS_ACT[0]);
  assert.equal(keyPress('kbB', 'Slash'), PRESS_ACT[2]);
  assert.equal(keyPress('kbA', 'KeyQ'), PRESS_SPECIAL);
  assert.equal(keyPress('kbB', 'ShiftRight'), PRESS_SPECIAL);
  assert.equal(keyOwner('KeyW'), 'kbA');
  assert.equal(keyOwner('ArrowUp'), 'kbB');
  assert.equal(keyOwner('KeyZ'), null);
});

test('the mouse seat walks toward the pointer only while the button is down and outside the dead zone', () => {
  const card = { x: 5000, y: 5000 };
  assert.equal(mouseHeld(card, { x: 9000, y: 5000 }, false), 0);
  assert.equal(mouseHeld(card, null, true), 0);
  assert.equal(mouseHeld(card, { x: 5300, y: 5200 }, true), 0, 'мёртвая зона');
  assert.equal(mouseHeld(card, { x: 9000, y: 5000 }, true), HELD_RIGHT);
  assert.equal(mouseHeld(card, { x: 1000, y: 5000 }, true), HELD_LEFT);
  assert.equal(mouseHeld(card, { x: 5000, y: 1000 }, true), HELD_UP);
  assert.equal(mouseHeld(card, { x: 5000, y: 9000 }, true), HELD_DOWN);
  assert.equal(mouseHeld(card, { x: 8000, y: 8000 }, true), HELD_RIGHT | HELD_DOWN);
});

const pad = (axes: number[], pressed: number[] = []) => ({
  axes,
  buttons: Array.from({ length: 17 }, (_, i) => ({ pressed: pressed.includes(i) })),
});

test('a gamepad moves with the stick and the d-pad, with a dead zone', () => {
  assert.equal(padState(pad([0.2, -0.2]), 0).held, 0);
  assert.equal(padState(pad([-0.9, 0]), 0).held, HELD_LEFT);
  assert.equal(padState(pad([0.9, 0.9]), 0).held, HELD_RIGHT | HELD_DOWN);
  assert.equal(padState(pad([0, 0], [12]), 0).held, HELD_UP);
  assert.equal(padState(pad([0, 0], [13, 14]), 0).held, HELD_DOWN | HELD_LEFT);
});

test('a gamepad press fires once per push, not every frame', () => {
  const first = padState(pad([0, 0], [0]), 0);
  assert.equal(first.pressed, PRESS_ACT[0]);
  const held = padState(pad([0, 0], [0]), first.mask);
  assert.equal(held.pressed, 0, 'кнопку держат — второго нажатия нет');
  const released = padState(pad([0, 0], []), held.mask);
  assert.equal(released.pressed, 0);
  assert.equal(padState(pad([0, 0], [0]), released.mask).pressed, PRESS_ACT[0], 'отпустили и нажали снова');
  assert.equal(padState(pad([0, 0], [5]), 0).pressed, PRESS_SPECIAL);
  assert.equal(padState(pad([0, 0], [7]), 0).pressed, PRESS_SPECIAL);
});

test('each source has its own key for dropping a weapon', () => {
  assert.ok(keyDrop('kbA', 'KeyR'));
  assert.ok(keyDrop('kbB', 'KeyM'));
  assert.ok(!keyDrop('kbA', 'KeyM'));
  assert.equal(keyOwner('KeyR'), 'kbA');
  assert.equal(keyOwner('KeyM'), 'kbB');
  const first = padState(pad([0, 0], [3]), 0);
  assert.equal(first.drop, true);
  assert.equal(first.pressed, 0, 'выброс — не способность');
  assert.equal(padState(pad([0, 0], [3]), first.mask).drop, false, 'кнопку держат — второго выброса нет');
  assert.equal(padState(pad([0, 0], []), first.mask).drop, false);
});

test('one source cannot belong to two seats', () => {
  assert.ok(validAssignment({ 0: 'kbA', 1: 'kbB', 2: 'mouse' }));
  assert.ok(!validAssignment({ 0: 'kbA', 1: 'kbA' }));
  assert.ok(validAssignment({}));
});

test('default sources are A, B, mouse and never repeat', () => {
  assert.deepEqual(defaultSources(1), ['kbA']);
  assert.deepEqual(defaultSources(2), ['kbA', 'kbB']);
  assert.deepEqual(defaultSources(3), ['kbA', 'kbB', 'mouse']);
  assert.deepEqual(defaultSources(9), ['kbA', 'kbB', 'mouse']);
  assert.deepEqual(defaultSources(0), []);
});

test('the next free source skips what other seats already use', () => {
  assert.equal(nextFree([]), 'kbA');
  assert.equal(nextFree(['kbA']), 'kbB');
  assert.equal(nextFree(['kbA', 'kbB', 'mouse']), 'pad0');
  assert.equal(nextFree([...SOURCES]), null);
});
