// Запускается Node напрямую (`npm run test:unit`): модуль `defence.wasm` из репозитория играет ту же
// партию, что и Rust-тест `defence-core/tests/wasm_digests.rs`, и отпечатки состояния по секундам
// должны совпасть. Не совпали — модуль устарел (после правки движка нужен `npm run build:defence`)
// или страница считает иначе, чем сервер.
// @ts-nocheck
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

const fixture = JSON.parse(readFileSync(new URL('./fixtures/defence-digests.json', import.meta.url), 'utf8'));
const bytes = readFileSync(new URL('../../src/lib/defence/defence.wasm', import.meta.url));

test('the wasm module plays the fixture wave and gives the same hashes as the native engine', async () => {
  const { instance } = await WebAssembly.instantiate(bytes, {});
  const x = instance.exports;
  const enc = new TextEncoder();
  const dec = new TextDecoder();
  const put = (text) => {
    const data = enc.encode(text);
    const ptr = x.alloc(data.length);
    new Uint8Array(x.memory.buffer, ptr, data.length).set(data);
    return [ptr, data.length];
  };
  const read = (len) => JSON.parse(dec.decode(new Uint8Array(x.memory.buffer, x.out_ptr(), len)));

  assert.equal(x.start(...put(fixture.setup)), 1, 'модуль не принял настройку');
  x.begin();
  // Те же числа, что в Rust: ничего не зажато, мышь в центре комнаты, способности сами.
  for (let i = 0; i < fixture.steps; i++) x.tick(0, 0, 8000, 5000, 1);
  const got = read(x.digests_json());
  assert.deepEqual(got, fixture.digests);
});
