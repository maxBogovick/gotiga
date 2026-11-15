<script lang="ts">
  // Вкладка «Журнал»: кто, когда и что изменил в разделах «Обороны работы» (кроме
  // чисел баланса, у них своя история). «В черновик» кладёт прежнее значение в
  // форму раздела; оно вступает в силу после обычного «Сохранить».
  import { onMount } from 'svelte';
  import { t, lang, type TranslationKey } from '$lib/i18n';
  import { api, ApiError } from '$lib/api';
  import type { DefenceChange } from '$lib/defence/types';

  let { flash, onrestore }: { flash: (m: string, ms?: number) => void; onrestore: (c: DefenceChange) => void } = $props();

  let rows = $state<DefenceChange[]>([]);
  let loaded = $state(false);
  let section = $state<'all' | DefenceChange['section']>('all');

  const SECTIONS: DefenceChange['section'][] = ['settings', 'work', 'tree', 'pictures', 'effects', 'shots', 'weapons', 'waves'];
  const NAME: Record<DefenceChange['section'], TranslationKey> = {
    settings: 'adminDefenceSettings',
    work: 'adminDefenceWorks',
    tree: 'adminDefenceTrees',
    pictures: 'adminDefencePictures',
    effects: 'adminDefenceEffects',
    shots: 'adminDefenceShots',
    weapons: 'adminDefenceWeapons',
    waves: 'adminDefenceWaves',
  };
  const shown = $derived(section === 'all' ? rows : rows.filter((r) => r.section === section));
  const when = (iso: string) => new Date(iso).toLocaleString($lang);

  export async function load() {
    try {
      rows = await api.adminDefenceChanges();
    } catch (err) {
      flash(err instanceof ApiError ? err.message : String(err));
    }
    loaded = true;
  }
  onMount(load);

  const show = (v: unknown) => (Array.isArray(v) ? v.join(', ') || '—' : typeof v === 'boolean' ? (v ? '✓' : '✗') : String(v));

  /** Что именно изменилось, одной строкой. */
  function summary(c: DefenceChange): string {
    const a = (c.before ?? {}) as Record<string, unknown>;
    const b = (c.after ?? {}) as Record<string, unknown>;
    if (c.section === 'waves') {
      const n = (w: unknown) => (Array.isArray(w) ? w.length : 0);
      const g = (w: unknown) => (Array.isArray(w) ? w.reduce((s: number, x) => s + (Array.isArray(x) ? x.length : 0), 0) : 0);
      return $t('adminDefenceLogWaves').replace('{a}', String(n(a))).replace('{b}', String(n(b))).replace('{ga}', String(g(a))).replace('{gb}', String(g(b)));
    }
    if (c.section === 'effects') {
      const n = (x: unknown) => (Array.isArray(x) ? x.length : 0);
      const m = (x: unknown) => (x && typeof x === 'object' ? Object.keys(x).length : 0);
      return $t('adminDefenceLogEffects').replace('{a}', String(n(a.presets))).replace('{b}', String(n(b.presets))).replace('{ca}', String(m(a.cards))).replace('{cb}', String(m(b.cards)));
    }
    if (c.section === 'shots') {
      const n = (x: unknown) => (Array.isArray(x) ? x.length : 0);
      const m = (x: unknown) => (x && typeof x === 'object' ? Object.keys(x).length : 0);
      return $t('adminDefenceLogShots').replace('{a}', String(n(a.builds))).replace('{b}', String(n(b.builds))).replace('{ca}', String(m(a.cards))).replace('{cb}', String(m(b.cards)));
    }
    if (c.section === 'weapons') {
      const m = (x: unknown) => (x && typeof x === 'object' ? Object.keys(x).length : 0);
      return $t('adminDefenceLogWeapons').replace('{a}', String(m(a))).replace('{b}', String(m(b)));
    }
    if (c.section === 'tree') {
      let diff = 0;
      (b as unknown as unknown[][]).forEach((br, i) => br.forEach((u, k) => JSON.stringify(u) !== JSON.stringify((a as unknown as unknown[][])?.[i]?.[k]) && diff++));
      return $t('adminDefenceLogTree').replace('{n}', String(diff));
    }
    const keys = [...new Set([...Object.keys(a), ...Object.keys(b)])].filter((k) => JSON.stringify(a[k]) !== JSON.stringify(b[k]));
    return keys
      .map((k) => `${c.section === 'pictures' ? k : $t(`adminDefenceField_${k}` as TranslationKey)}: ${show(a[k])} → ${show(b[k])}`)
      .join('; ');
  }
</script>

<p class="text">{$t('adminDefenceLogText')}</p>
<div class="tabs" role="tablist">
  <button type="button" role="tab" aria-selected={section === 'all'} class:on={section === 'all'} onclick={() => (section = 'all')}>{$t('adminDefenceShowAll')}</button>
  {#each SECTIONS as s (s)}
    <button type="button" role="tab" aria-selected={section === s} class:on={section === s} onclick={() => (section = s)}>{$t(NAME[s])}</button>
  {/each}
</div>

{#if !loaded}
  <p>…</p>
{:else}
  <ul>
    {#each shown as c (c.id)}
      <li>
        <span class="when">{when(c.createdAt)}</span>
        <span class="sec">{$t(NAME[c.section])}{c.subject ? ` · ${c.subject}` : ''}</span>
        <span class="sum">{summary(c)}</span>
        {#if c.section !== 'tree' && c.section !== 'shots' && c.section !== 'weapons'}<button type="button" onclick={() => onrestore(c)}>{$t('adminDefenceLogRestore')}</button>{/if}
      </li>
    {:else}
      <li class="none">{$t('adminDefenceLogNone')}</li>
    {/each}
  </ul>
{/if}

<style>
  .text {
    margin-bottom: 0.7rem;
    color: #6f3b24;
  }
  .tabs {
    display: flex;
    flex-wrap: wrap;
    gap: 0.3rem;
    margin-bottom: 0.7rem;
  }
  .tabs button,
  li button {
    padding: 0.3rem 0.7rem;
    border: 1px solid #d8c6b1;
    background: #fffaf2;
    font-size: 0.78rem;
    cursor: pointer;
  }
  .tabs button.on {
    background: #34251c;
    color: #f8f1e7;
    border-color: #34251c;
  }
  li {
    display: grid;
    grid-template-columns: 10rem 12rem minmax(0, 1fr) auto;
    gap: 0.3rem 0.8rem;
    align-items: baseline;
    padding: 0.45rem 0.3rem;
    border-bottom: 1px solid #ecdfce;
    font-size: 0.82rem;
  }
  li.none {
    display: block;
    color: #8a6a55;
  }
  .when {
    color: #8a6a55;
    font-size: 0.75rem;
  }
  .sum {
    word-break: break-word;
  }
  @media (max-width: 820px) {
    li {
      grid-template-columns: 1fr auto;
    }
    .sum {
      grid-column: 1 / -1;
    }
  }
</style>
