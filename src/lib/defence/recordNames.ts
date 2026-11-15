// Названия для таблиц записей протокола боя (§ 32): превращают идентификаторы
// из записей (`mouse`, `armorAll`, `{kind:'fighter',id:0}`) в слова на языке админки.
// Перевод берётся из словарей игры; если слова нет, остаётся сам идентификатор.

import type { TranslationKey } from '$lib/i18n';

type T = (key: TranslationKey) => string;

export const cap = (s: string | undefined | null) => (s ? s.charAt(0).toUpperCase() + s.slice(1) : '');

/** Идентификатор с префиксом словаря → перевод или сам идентификатор. */
export function makeNames(t: T) {
  const nm = (prefix: string, id: string): string => {
    if (!id) return '';
    const key = (prefix + cap(id)) as TranslationKey;
    const v = t(key);
    return v === key ? id : v;
  };
  const pest = (id: string) => nm('defencePest', id);
  const card = (slot: number) => (slot === 0 ? t('adminDefenceAnHero') : t('adminDefenceAnHelper').replace('{n}', String(slot)));

  /** Участник расчёта: карта, вредитель (вид берётся из событий «вышел»), работа, пятна, земля. */
  const who = (w: { kind: string; id?: number } | undefined, kinds: Map<number, string>): string => {
    if (!w) return '—';
    switch (w.kind) {
      case 'fighter':
        return card(w.id ?? 0);
      case 'pest': {
        const k = kinds.get(w.id ?? -1);
        return k ? `${pest(k)} #${w.id}` : `#${w.id}`;
      }
      case 'work':
        return t('adminDefenceAnLegendWork');
      case 'puddle':
        return t('adminDefenceAnSrcPuddles');
      case 'land':
        return t('adminDefenceAnSrcLand');
      default:
        return w.kind;
    }
  };

  /** Значение поля события: названия переводятся, числа и прочее остаются как есть. */
  const value = (key: string, v: unknown): string => {
    if (v === null || v === undefined) return '—';
    if (typeof v === 'object') return JSON.stringify(v);
    const s = String(v);
    switch (key) {
      case 'pest':
        return pest(s);
      case 'item':
        return nm('defenceItem', s);
      case 'reward':
        return nm('defenceReward', s);
      case 'boost':
        return nm('defenceBoost', s);
      case 'land':
        return nm('defenceLand', s);
      case 'up':
        return nm('defenceUp3', s);
      case 'slot':
        return typeof v === 'number' ? card(v) : s;
      default:
        return s;
    }
  };

  /** Поля события одной строкой: `ключ значение · ключ значение`, без служебного `type`. */
  const details = (d: Record<string, unknown>, skip: string[] = []): string =>
    Object.entries(d)
      .filter(([k]) => k !== 'type' && !skip.includes(k))
      .map(([k, v]) => `${k} ${value(k, v)}`)
      .join(' · ');

  return { nm, pest, card, who, value, details };
}

/** Строка CSV: значения в кавычках, кавычки удвоены. */
export function csvLine(cells: string[]): string {
  return cells.map((c) => `"${c.replace(/"/g, '""')}"`).join(',');
}

/** Шаг движка (1/30 с) → секунды с одним знаком. */
export const seconds = (tick: number) => (tick / 30).toFixed(1);

/** JSON обычным видом: отступ в два пробела, ключи, строки, числа и значения разными классами (`jk`, `js`, `jn`, `jb`, `jz`). */
export function jsonHtml(v: unknown): string {
  const text = (JSON.stringify(v, null, 2) ?? '').replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
  return text.replace(/("(\\u[a-zA-Z0-9]{4}|\\[^u]|[^\\"])*"(\s*:)?|\b(true|false|null)\b|-?\d+(?:\.\d*)?(?:[eE][+\-]?\d+)?)/g, (m) => {
    let cls = 'jn';
    if (m.startsWith('"')) cls = m.endsWith(':') ? 'jk' : 'js';
    else if (m === 'true' || m === 'false') cls = 'jb';
    else if (m === 'null') cls = 'jz';
    return `<span class="${cls}">${m}</span>`;
  });
}
