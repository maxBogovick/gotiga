<script lang="ts">
  // Вкладка «Работы»: какие работы идут в режим и с какими числами. Правки живут
  // в черновике строки; сохранение одной строки не трогает черновики остальных.
  import { onMount } from 'svelte';
  import { t, type TranslationKey } from '$lib/i18n';
  import { api, ApiError } from '$lib/api';
  import type { AdminDefenceWork, Material } from '$lib/defence/types';

  let { flash, ondirty }: { flash: (m: string, ms?: number) => void; ondirty: (n: number) => void } = $props();

  type Draft = { enabled: boolean; health: number; armor: number; material: Material };
  const MATERIALS: Material[] = ['ceramic', 'cloth', 'metal', 'wood', 'resin'];
  const pick = (w: AdminDefenceWork): Draft => ({ enabled: w.enabled, health: w.health, armor: w.armor, material: w.material });

  let server = $state<AdminDefenceWork[]>([]);
  let draft = $state<Record<string, Draft>>({});
  let faces = $state<Record<string, string>>({});
  let loaded = $state(false);
  let busy = $state(false);
  let query = $state('');
  let show = $state<'all' | 'enabled' | 'disabled' | 'suggested' | 'changed'>('all');
  let order = $state<'site' | 'name' | 'enabled' | 'health' | 'material' | 'changed'>('site');
  let saving = $state<string | null>(null);

  const changedOf = (w: AdminDefenceWork) => {
    const d = draft[w.figurineId];
    return !!d && JSON.stringify(d) !== JSON.stringify(pick(w));
  };
  const badOf = (d: Draft | undefined) => !d || !(d.health >= 20 && d.health <= 1000) || !(d.armor >= 0 && d.armor <= 20);

  const dirtyRows = $derived(server.filter(changedOf));
  const shown = $derived.by(() => {
    const q = query.trim().toLowerCase();
    let list = server.filter((w) => {
      if (q && !w.name.toLowerCase().includes(q)) return false;
      if (show === 'enabled') return draft[w.figurineId]?.enabled;
      if (show === 'disabled') return !draft[w.figurineId]?.enabled;
      if (show === 'suggested') return !w.saved;
      if (show === 'changed') return changedOf(w);
      return true;
    });
    const by: Record<string, (a: AdminDefenceWork, b: AdminDefenceWork) => number> = {
      name: (a, b) => a.name.localeCompare(b.name),
      enabled: (a, b) => Number(draft[b.figurineId]?.enabled) - Number(draft[a.figurineId]?.enabled),
      health: (a, b) => (draft[b.figurineId]?.health ?? 0) - (draft[a.figurineId]?.health ?? 0),
      material: (a, b) => (draft[a.figurineId]?.material ?? '').localeCompare(draft[b.figurineId]?.material ?? ''),
      changed: (a, b) => Number(changedOf(b)) - Number(changedOf(a)),
    };
    if (order !== 'site') list = [...list].sort(by[order]);
    return list;
  });
  const allShownOn = $derived(shown.length > 0 && shown.every((w) => draft[w.figurineId]?.enabled));

  $effect(() => ondirty(dirtyRows.length));

  onMount(async () => {
    try {
      const [list, figs] = await Promise.all([api.adminListDefenceWorks(), api.getAllFigurinesAdmin().catch(() => [])]);
      take(list, true);
      faces = Object.fromEntries(figs.filter((f) => f.faceImageUrl).map((f) => [f.id, f.faceImageUrl as string]));
    } catch (err) {
      flash(err instanceof ApiError ? err.message : String(err));
    }
    loaded = true;
  });

  /** Ответ сервера: правда о сохранённом; черновики других строк остаются. */
  function take(list: AdminDefenceWork[], all: boolean, only?: string) {
    const dirty = new Set(server.filter(changedOf).map((w) => w.figurineId));
    server = list;
    for (const w of list) if (all || w.figurineId === only || !dirty.has(w.figurineId)) draft[w.figurineId] = pick(w);
  }

  async function saveOne(w: AdminDefenceWork) {
    const d = draft[w.figurineId];
    if (badOf(d)) return;
    saving = w.figurineId;
    try {
      take(await api.adminSaveDefenceWork({ figurineId: w.figurineId, enabled: d.enabled, health: Number(d.health), armor: Number(d.armor), material: d.material }), false, w.figurineId);
    } catch (err) {
      flash(err instanceof ApiError ? err.message : String(err));
    }
    saving = null;
  }

  async function saveAll() {
    busy = true;
    for (const w of dirtyRows) {
      if (badOf(draft[w.figurineId])) continue;
      await saveOne(w);
    }
    busy = false;
    flash($t('adminDefenceSaved'));
  }

  /** Вернуть прежние числа работы из журнала в черновик; работа ищется по названию. */
  export function restore(name: string, v: Partial<Draft>): boolean {
    const w = server.find((x) => x.name === name);
    if (!w) return false;
    draft[w.figurineId] = { ...draft[w.figurineId], ...v };
    query = name;
    show = 'all';
    return true;
  }

  function setShown(on: boolean) {
    for (const w of shown) draft[w.figurineId].enabled = on;
  }
  function revert(w: AdminDefenceWork) {
    draft[w.figurineId] = pick(w);
  }
</script>

<p class="text">{$t('adminDefenceWorksText')}</p>

<div class="bar">
  <input type="search" class="q" placeholder={$t('adminDefenceWorksSearch')} bind:value={query} aria-label={$t('adminDefenceWorksSearch')} />
  <select bind:value={show} aria-label={$t('adminDefenceWorksShow')}>
    <option value="all">{$t('adminDefenceShowAll')}</option>
    <option value="enabled">{$t('adminDefenceOnlyEnabled')}</option>
    <option value="disabled">{$t('adminDefenceShowDisabled')}</option>
    <option value="suggested">{$t('adminDefenceShowSuggested')}</option>
    <option value="changed">{$t('adminDefenceShowChanged')}</option>
  </select>
  <select bind:value={order} aria-label={$t('adminDefenceWorksOrder')}>
    <option value="site">{$t('adminDefenceOrderSite')}</option>
    <option value="name">{$t('adminDefenceOrderName')}</option>
    <option value="enabled">{$t('adminDefenceOrderEnabled')}</option>
    <option value="health">{$t('adminDefenceOrderHealth')}</option>
    <option value="material">{$t('adminDefenceOrderMaterial')}</option>
    <option value="changed">{$t('adminDefenceOrderChanged')}</option>
  </select>
  <span class="count">{$t('adminDefenceWorksCount').replace('{n}', String(shown.length)).replace('{total}', String(server.length))}</span>
  <span class="grow"></span>
  <button type="button" disabled={!shown.length} onclick={() => setShown(!allShownOn)}>{allShownOn ? $t('adminDefenceAllOff') : $t('adminDefenceAllOn')}</button>
  <button type="button" class="primary" disabled={busy || !dirtyRows.length} onclick={saveAll}>{$t('adminDefenceSaveChanged').replace('{n}', String(dirtyRows.length))}</button>
</div>

{#if !loaded}
  <p>…</p>
{:else}
  <ul class="rows">
    {#each shown as w (w.figurineId)}
      {@const d = draft[w.figurineId]}
      {#if d}
        <li class:changed={changedOf(w)}>
          <div class="who">
            {#if faces[w.figurineId]}<img src={faces[w.figurineId]} alt="" loading="lazy" />{:else}<span class="ph"></span>{/if}
            <div>
              <b>{w.name}</b>{#if !w.saved}<span class="tag">{$t('adminDefenceSuggested')}</span>{/if}
              <small>{[w.materialText, w.dimensions].filter(Boolean).join(' · ')}</small>
            </div>
          </div>
          <label class="on"><input type="checkbox" bind:checked={d.enabled} /> {$t('adminDefenceInMode')}</label>
          <label>
            <span>{$t('defenceWorkHealth')}</span>
            <input type="number" min="20" max="1000" class:bad={!(d.health >= 20 && d.health <= 1000)} bind:value={d.health} />
          </label>
          <label>
            <span>{$t('defenceWorkArmor')}</span>
            <input type="number" min="0" max="20" class:bad={!(d.armor >= 0 && d.armor <= 20)} bind:value={d.armor} />
          </label>
          <label>
            <span>{$t('defenceMaterial')}</span>
            <select bind:value={d.material}>
              {#each MATERIALS as m (m)}<option value={m}>{$t(`defenceMaterial${m[0].toUpperCase()}${m.slice(1)}` as TranslationKey)}</option>{/each}
            </select>
          </label>
          <div class="acts">
            <button type="button" class="primary" disabled={saving !== null || badOf(d) || (!changedOf(w) && w.saved)} onclick={() => saveOne(w)}>{$t('adminDefenceSave')}</button>
            {#if changedOf(w)}<button type="button" onclick={() => revert(w)}>{$t('adminDefenceRevert')}</button>{/if}
          </div>
        </li>
      {/if}
    {:else}
      <li class="none">{$t('adminDefenceWorksNone')}</li>
    {/each}
  </ul>
{/if}

<style>
  .text {
    margin-bottom: 0.7rem;
    color: #6f3b24;
  }
  .bar {
    position: sticky;
    top: -1.5rem;
    z-index: 10;
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
    align-items: center;
    margin-bottom: 0.6rem;
    padding: 0.5rem 0.7rem;
    background: #fffaf2;
    border: 1px solid #d8c6b1;
  }
  .bar input,
  .bar select,
  li input,
  li select {
    padding: 0.3rem 0.5rem;
    border: 1px solid #d8c6b1;
    background: #fff;
    border-radius: 0;
    font-size: 0.85rem;
  }
  .q {
    width: 13rem;
  }
  .count {
    font-size: 0.78rem;
    color: #8a6a55;
  }
  .grow {
    flex: 1;
  }
  button {
    padding: 0.3rem 0.8rem;
    border: 1px solid #d8c6b1;
    background: #fffaf2;
    font-size: 0.8rem;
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
  .rows {
    display: grid;
    gap: 0;
  }
  li {
    display: grid;
    grid-template-columns: minmax(12rem, 2fr) auto repeat(3, minmax(5.5rem, 1fr)) auto;
    gap: 0.6rem 0.9rem;
    align-items: center;
    padding: 0.45rem 0.6rem;
    border-bottom: 1px solid #ecdfce;
    border-left: 3px solid transparent;
  }
  li.changed {
    border-left-color: #c65f3c;
    background: #fbf3e8;
  }
  li.none {
    display: block;
    color: #8a6a55;
  }
  .who {
    display: flex;
    gap: 0.6rem;
    align-items: center;
    min-width: 0;
  }
  .who img,
  .ph {
    flex: none;
    width: 2.6rem;
    height: 2.6rem;
    object-fit: cover;
    background: #efe4d2;
  }
  .who small {
    display: block;
    font-size: 0.72rem;
    color: #8a6a55;
  }
  .tag {
    margin-left: 0.4rem;
    font-size: 0.68rem;
    color: #c65f3c;
  }
  label {
    display: grid;
    gap: 0.15rem;
    font-size: 0.7rem;
    color: #8a6a55;
  }
  label.on {
    display: flex;
    gap: 0.4rem;
    align-items: center;
    font-size: 0.8rem;
    color: #34251c;
  }
  li input[type='number'] {
    width: 100%;
    max-width: 6rem;
  }
  li input.bad {
    border-color: #b3361c;
    background: #fbeae4;
  }
  .acts {
    display: flex;
    gap: 0.3rem;
  }
  @media (max-width: 820px) {
    li {
      grid-template-columns: 1fr 1fr 1fr;
    }
    .who {
      grid-column: 1 / -1;
    }
    label.on {
      grid-column: 1 / -1;
    }
    .acts {
      grid-column: 1 / -1;
    }
    .bar {
      position: static;
    }
  }
</style>
