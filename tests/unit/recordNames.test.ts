// @ts-nocheck
import test from 'node:test';
import assert from 'node:assert/strict';
import { cap, csvLine, jsonHtml, makeNames, seconds } from '../../src/lib/defence/recordNames.ts';

// Словарь-заглушка: известные ключи переводятся, неизвестные возвращаются как есть (как в `t`).
const dict: Record<string, string> = {
  adminDefenceAnHero: 'Герой',
  adminDefenceAnHelper: 'Помощник {n}',
  adminDefenceAnLegendWork: 'Работа',
  defencePestMouse: 'Мышь',
  defenceItemArmorAll: 'Броня всем',
};
const t = ((k: string) => dict[k] ?? k) as never;

test('cap tolerates empty input', () => {
  assert.equal(cap('mouse'), 'Mouse');
  assert.equal(cap(''), '');
  assert.equal(cap(undefined), '');
});

test('csv lines quote every cell and double the quotes', () => {
  assert.equal(csvLine(['a', 'b "c"', '1,2']), '"a","b ""c""","1,2"');
});

test('ticks become seconds', () => {
  assert.equal(seconds(45), '1.5');
  assert.equal(seconds(0), '0.0');
});

test('names: cards, pests by id, work, unknown ids stay as they are', () => {
  const n = makeNames(t);
  const kinds = new Map([[7, 'mouse']]);
  assert.equal(n.who({ kind: 'fighter', id: 0 }, kinds), 'Герой');
  assert.equal(n.who({ kind: 'fighter', id: 2 }, kinds), 'Помощник 2');
  assert.equal(n.who({ kind: 'pest', id: 7 }, kinds), 'Мышь #7');
  assert.equal(n.who({ kind: 'pest', id: 99 }, kinds), '#99');
  assert.equal(n.who({ kind: 'work' }, kinds), 'Работа');
  assert.equal(n.value('item', 'armorAll'), 'Броня всем');
  assert.equal(n.value('item', 'unknownThing'), 'unknownThing');
  assert.equal(n.details({ type: 'bought', item: 'armorAll', price: 10 }), 'item Броня всем · price 10');
});

test('json is indented by two spaces, escaped and coloured', () => {
  const html = jsonHtml({ a: 1, b: 'x"<y>', c: [true, null] });
  assert.ok(html.includes('\n  <span class="jk">"a":</span> <span class="jn">1</span>'));
  assert.ok(html.includes('&lt;y&gt;'));
  assert.ok(!html.includes('<y>'));
  assert.ok(html.includes('<span class="jb">true</span>') && html.includes('<span class="jz">null</span>'));
  // Без разметки это тот же JSON, что и обычный `JSON.stringify` с отступом 2.
  assert.equal(html.replace(/<[^>]+>/g, '').replace(/&lt;/g, '<').replace(/&gt;/g, '>').replace(/&amp;/g, '&'), JSON.stringify({ a: 1, b: 'x"<y>', c: [true, null] }, null, 2));
});
