// Порядок видов и ступени на странице (`weaponfx.ts`) повторяют движок (`weapons::KINDS`, `weapons::tier`).
// Каталог «Магазина» из модуля `defence.wasm` отдаёт виды по порядку движка со ступенями: сверяем с ним,
// чтобы код оружия в снаряде и цвет ступени не разошлись с правилами.
// @ts-nocheck
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { WEAPON_ORDER, decodeWeapon, tierOf } from '../../src/lib/defence/weaponfx.ts';

const fixture = JSON.parse(readFileSync(new URL('./fixtures/defence-digests.json', import.meta.url), 'utf8'));
const bytes = readFileSync(new URL('../../src/lib/defence/defence.wasm', import.meta.url));

async function catalog() {
  const { instance } = await WebAssembly.instantiate(bytes, {});
  const x = instance.exports;
  const enc = new TextEncoder();
  const dec = new TextDecoder();
  const data = enc.encode(fixture.setup);
  const ptr = x.alloc(data.length);
  new Uint8Array(x.memory.buffer, ptr, data.length).set(data);
  assert.equal(x.start(ptr, data.length), 1);
  // Сначала вызов: он пишет ответ в буфер, и только потом берётся его адрес.
  const len = x.catalog_json();
  return JSON.parse(dec.decode(new Uint8Array(x.memory.buffer, x.out_ptr(), len)));
}

test('the weapon order and tiers on the page match the engine', async () => {
  const c = await catalog();
  assert.deepEqual(WEAPON_ORDER, c.weapons.map((w) => w.kind), 'порядок видов разошёлся с движком');
  for (const w of c.weapons) assert.equal(tierOf(w.kind), w.tier, `ступень ${w.kind}`);
});

test('a weapon code from a shot reads back to its kind and level', () => {
  for (let i = 0; i < WEAPON_ORDER.length; i++) {
    for (const level of [1, 2, 3]) {
      assert.deepEqual(decodeWeapon((i + 1) * 4 + level), { kind: WEAPON_ORDER[i], level });
    }
  }
  assert.equal(decodeWeapon(0), null);
});
