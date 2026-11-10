<script lang="ts">
  // Вкладка «Деревья»: три ветки по четыре ступени у каждой карты. Правки живут в
  // черновике карты; сохранение одной карты не трогает черновики остальных.
  import { onMount } from 'svelte';
  import { t, type TranslationKey } from '$lib/i18n';
  import { api, ApiError } from '$lib/api';
  import type { Action, AdminDefenceTree, DefenceTree, Upgrade } from '$lib/defence/types';

  let { flash, ondirty }: { flash: (m: string, ms?: number) => void; ondirty: (n: number) => void } = $props();

  const KINDS = ['hit', 'health', 'armor', 'reach', 'speed', 'stillGuard', 'faster', 'stronger'] as const;
  const clone = (t: DefenceTree): DefenceTree => JSON.parse(JSON.stringify(t));

  let server = $state<AdminDefenceTree[]>([]);
  let draft = $state<Record<string, DefenceTree>>({});
  let current = $state<string | null>(null);
  let copyFrom = $state('');
  let busy = $state(false);

  const changedId = (x: AdminDefenceTree) => JSON.stringify(draft[x.cardId]) !== JSON.stringify(x.tree);
  const tree = $derived(server.find((x) => x.cardId === current) ?? null);
  const dirtyCount = $derived(server.filter(changedId).length);
  $effect(() => ondirty(dirtyCount));

  onMount(async () => {
    try {
      take(await api.adminListDefenceTrees(), true);
      current = server[0]?.cardId ?? null;
    } catch (err) {
      flash(err instanceof ApiError ? err.message : String(err));
    }
  });

  function take(list: AdminDefenceTree[], all: boolean, only?: string) {
    const dirty = new Set(server.filter(changedId).map((x) => x.cardId));
    server = list;
    for (const x of list) if (all || x.cardId === only || !dirty.has(x.cardId)) draft[x.cardId] = clone(x.tree);
  }

  async function save(x: AdminDefenceTree, reset: boolean) {
    busy = true;
    try {
      take(await api.adminSaveDefenceTree(x.cardId, reset ? null : draft[x.cardId]), false, x.cardId);
      flash($t('adminDefenceSaved'));
    } catch (err) {
      flash(err instanceof ApiError ? err.message : String(err));
    }
    busy = false;
  }

  function setUpgrade(id: string, b: number, k: number, kind: string, slot: number) {
    draft[id][b][k] = kind === 'faster' || kind === 'stronger' ? { kind, slot } : ({ kind } as Upgrade);
  }

  function copy() {
    const from = server.find((x) => x.cardId === copyFrom);
    if (!from || !tree) return;
    draft[tree.cardId] = clone(draft[from.cardId]);
    copyFrom = '';
  }

  /** Вернуть прежнее дерево из журнала в черновик; карта ищется по слагу. */
  export function restore(slug: string, value: DefenceTree): boolean {
    const x = server.find((y) => y.slug === slug);
    if (!x) return false;
    draft[x.cardId] = clone(value);
    current = x.cardId;
    return true;
  }

  const word = (a: Action) => $t(`defenceAction${a[0].toUpperCase()}${a.slice(1)}` as TranslationKey);
</script>

<p class="text">{$t('adminDefenceTreesText')}</p>

<div class="bar">
  <select bind:value={current} aria-label={$t('adminDefenceTrees')}>
    {#each server as x (x.cardId)}<option value={x.cardId}>{x.titleRu || x.slug}{x.saved ? ' ✓' : ''}{changedId(x) ? ' •' : ''}</option>{/each}
  </select>
  {#if tree}
    <span class="meta">{tree.saved ? $t('adminDefenceTreeSaved') : $t('adminDefenceTreeDraft')} · 1 — {word(tree.actions[0])}, 2 — {word(tree.actions[1])}, 3 — {word(tree.actions[2])}</span>
  {/if}
</div>

{#if tree && draft[tree.cardId]}
  {@const d = draft[tree.cardId]}
  <div class="branches">
    {#each d as branch, b (b)}
      <ol>
        {#each branch as up, k (k)}
          <li>
            <span class="n">{k + 1}</span>
            <select value={up.kind} onchange={(e) => setUpgrade(tree.cardId, b, k, e.currentTarget.value, up.kind === 'faster' || up.kind === 'stronger' ? up.slot : b)}>
              {#each KINDS as kind (kind)}<option value={kind}>{$t(`adminDefenceUp_${kind}` as TranslationKey)}</option>{/each}
            </select>
            {#if up.kind === 'faster' || up.kind === 'stronger'}
              <select value={up.slot} onchange={(e) => setUpgrade(tree.cardId, b, k, up.kind, Number(e.currentTarget.value))} aria-label={$t('adminDefenceTreeSlot')}>
                {#each [0, 1, 2] as s (s)}<option value={s}>{s + 1}</option>{/each}
              </select>
            {/if}
          </li>
        {/each}
      </ol>
    {/each}
  </div>

  <div class="acts">
    <button type="button" class="primary" disabled={busy || !changedId(tree)} onclick={() => save(tree, false)}>{$t('adminDefenceSave')}</button>
    <button type="button" disabled={!changedId(tree)} onclick={() => (draft[tree.cardId] = clone(tree.tree))}>{$t('adminDefenceRevert')}</button>
    {#if tree.saved}<button type="button" disabled={busy} onclick={() => save(tree, true)}>{$t('adminDefenceTreeReset')}</button>{/if}
    <span class="grow"></span>
    <select bind:value={copyFrom} aria-label={$t('adminDefenceTreeCopyFrom')}>
      <option value="">{$t('adminDefenceTreeCopyFrom')}</option>
      {#each server.filter((x) => x.cardId !== tree.cardId) as x (x.cardId)}<option value={x.cardId}>{x.titleRu || x.slug}</option>{/each}
    </select>
    <button type="button" disabled={!copyFrom} onclick={copy}>{$t('adminDefenceTreeCopy')}</button>
    {#if changedId(tree)}<b class="unsaved">{$t('adminDefenceUnsaved')}</b>{/if}
  </div>
{/if}

<style>
  .text {
    margin-bottom: 0.7rem;
    color: #6f3b24;
  }
  .bar {
    display: flex;
    flex-wrap: wrap;
    gap: 0.6rem 1rem;
    align-items: center;
    margin-bottom: 0.8rem;
  }
  .meta {
    font-size: 0.75rem;
    color: #6f3b24;
  }
  select {
    padding: 0.3rem 0.5rem;
    border: 1px solid #d8c6b1;
    background: #fffaf2;
    border-radius: 0;
    max-width: 100%;
  }
  .branches {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(14rem, 1fr));
    gap: 0.9rem;
    margin-bottom: 0.9rem;
  }
  ol {
    display: grid;
    gap: 0.35rem;
    align-content: start;
  }
  li {
    display: flex;
    gap: 0.35rem;
    align-items: center;
  }
  .n {
    width: 1.2rem;
    color: #6f3b24;
  }
  .acts {
    display: flex;
    flex-wrap: wrap;
    gap: 0.4rem;
    align-items: center;
  }
  .grow {
    flex: 1;
  }
  button {
    padding: 0.35rem 0.9rem;
    border: 1px solid #d8c6b1;
    background: #fffaf2;
    cursor: pointer;
  }
  button.primary {
    background: #6f3b24;
    border-color: #6f3b24;
    color: #f8f1e7;
  }
  button:disabled {
    opacity: 0.4;
    cursor: default;
  }
  .unsaved {
    color: #c65f3c;
    font-size: 0.8rem;
  }
</style>
