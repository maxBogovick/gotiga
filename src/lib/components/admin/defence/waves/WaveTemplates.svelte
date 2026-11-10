<script lang="ts">
  // Шаблоны: целые волны, готовые группы и преобразования открытой волны. Панель
  // не закрывается после добавления группы или преобразования, чтобы можно было
  // нажать несколько раз подряд.
  import { t } from '$lib/i18n';
  import { PEST_KEY } from '$lib/defence/ui/view';
  import MiniLanes from './MiniLanes.svelte';
  import type { Group } from '$lib/defence/types';
  import { COLORS, endOf, mixOf, sec, totalOf, type Editor, type Wave } from './model.svelte';
  import { GROUP_TEMPLATES, TRANSFORMS, WAVE_TEMPLATES } from './templates';

  let { ed }: { ed: Editor } = $props();
  let open = $state(false);
  let tab = $state<'waves' | 'groups' | 'change'>('waves');
  let root = $state<HTMLElement>();

  const tabs = [
    { id: 'waves', key: 'adminWaveTplWaves' },
    { id: 'groups', key: 'adminWaveTplGroups' },
    { id: 'change', key: 'adminWaveTplChange' },
  ] as const;
  const asWave = (groups: Group[]): Wave => ({ id: 0, groups: groups.map((x, i) => ({ ...x, id: i })) });
  const stats = (groups: Group[]) => {
    const w = asWave(groups);
    return $t('adminWaveTotal').replace('{n}', String(totalOf(w))).replace('{s}', String(sec(endOf(w))));
  };

  function outside(e: PointerEvent) {
    if (open && root && !root.contains(e.target as Node)) open = false;
  }
</script>

<svelte:window onpointerdown={outside} onkeydown={(e) => e.key === 'Escape' && (open = false)} />

<div class="tpl" bind:this={root}>
  <button type="button" class="toggle" aria-expanded={open} onclick={() => (open = !open)}>{$t('adminWaveTpl')}</button>
  {#if open}
    <div class="panel" role="dialog" aria-label={$t('adminWaveTpl')}>
      <div class="tabs" role="tablist">
        {#each tabs as x (x.id)}
          <button type="button" role="tab" aria-selected={tab === x.id} class:on={tab === x.id} onclick={() => (tab = x.id)}>{$t(x.key)}</button>
        {/each}
      </div>

      {#if tab === 'waves'}
        <p class="hint">{$t('adminWaveTplWavesHint')}</p>
        <div class="cards">
          {#each WAVE_TEMPLATES as w (w.id)}
            <article>
              <MiniLanes groups={w.groups} />
              <h5>{$t(w.name)}</h5>
              <p class="sum">{stats(w.groups)}</p>
              <div class="mix">
                {#each mixOf(asWave(w.groups)) as [k, n] (k)}<span style="--c: {COLORS[k]}">{$t(PEST_KEY[k])} ×{n}</span>{/each}
              </div>
              <div class="btns">
                <button type="button" onclick={() => (ed.applyTemplate(w.groups, $t(w.name), 'new'), (open = false))}>{$t('adminWaveTplNew')}</button>
                <button type="button" disabled={!ed.waves.length} onclick={() => (ed.applyTemplate(w.groups, $t(w.name), 'replace'), (open = false))}>{$t('adminWaveTplReplace')}</button>
              </div>
            </article>
          {/each}
        </div>
      {:else if tab === 'groups'}
        <p class="hint">{$t('adminWaveTplGroupsHint')}</p>
        <ul class="rows">
          {#each GROUP_TEMPLATES as x (x.id)}
            {@const name = $t(x.name ?? PEST_KEY[x.group.kind])}
            <li>
              <i style="background: {COLORS[x.group.kind]}"></i>
              <b>{name}</b>
              <span>{$t(PEST_KEY[x.group.kind])} ×{x.group.count}{x.group.speed !== 100 ? ` · ${x.group.speed} %` : ''}</span>
              <button type="button" disabled={!ed.waves.length} onclick={() => ed.addPreset(ed.cur, x.group, name)}>{$t('adminWaveTplAdd')}</button>
            </li>
          {/each}
        </ul>
      {:else}
        <p class="hint">{$t('adminWaveTplChangeHint')}</p>
        <div class="acts">
          {#each TRANSFORMS as x (x.id)}
            <button type="button" disabled={!ed.waves[ed.cur]?.groups.length} onclick={() => ed.transform(ed.cur, x.apply, $t(x.name))}>{$t(x.name)}</button>
          {/each}
        </div>
      {/if}
    </div>
  {/if}
</div>

<style>
  .tpl {
    position: relative;
  }
  .toggle {
    padding: 0.35rem 0.8rem;
    border: 1px solid #6f3b24;
    background: #fffaf2;
    color: #6f3b24;
    font-size: 0.8rem;
    font-weight: 600;
    cursor: pointer;
  }
  .toggle[aria-expanded='true'] {
    background: #6f3b24;
    color: #f8f1e7;
  }
  .panel {
    position: absolute;
    right: 0;
    z-index: 25;
    width: min(46rem, calc(100vw - 3rem));
    max-height: 70vh;
    overflow-y: auto;
    margin-top: 2px;
    padding: 0.8rem;
    background: #fffdf8;
    border: 1px solid #b89b7c;
    box-shadow: 0 10px 28px rgb(52 37 28 / 0.22);
  }
  .tabs {
    display: flex;
    gap: 0.3rem;
    margin-bottom: 0.6rem;
    border-bottom: 1px solid #eadcc7;
  }
  .tabs button {
    padding: 0.4rem 0.8rem;
    border: 0;
    border-bottom: 3px solid transparent;
    background: transparent;
    font-size: 0.82rem;
    color: #6f3b24;
    cursor: pointer;
  }
  .tabs button.on {
    border-bottom-color: #6f3b24;
    font-weight: 600;
  }
  .hint {
    margin-bottom: 0.6rem;
    font-size: 0.75rem;
    color: #8a6a55;
  }
  .cards {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(13rem, 1fr));
    gap: 0.6rem;
  }
  article {
    display: grid;
    gap: 0.25rem;
    align-content: start;
    padding: 0.5rem;
    border: 1px solid #e3d3bd;
    background: #fffaf2;
  }
  h5 {
    font-size: 0.88rem;
    font-weight: 600;
    color: #34251c;
  }
  .sum {
    font-size: 0.72rem;
    color: #8a6a55;
  }
  .mix {
    display: flex;
    flex-wrap: wrap;
    gap: 0.2rem;
  }
  .mix span {
    padding: 0 0.4rem;
    border: 1px solid var(--c);
    border-radius: 999px;
    font-size: 0.68rem;
  }
  .btns {
    display: flex;
    gap: 0.3rem;
    margin-top: 0.2rem;
  }
  .btns button,
  .rows button,
  .acts button {
    padding: 0.3rem 0.6rem;
    border: 1px solid #d8c6b1;
    background: #fff;
    font-size: 0.76rem;
    cursor: pointer;
  }
  .btns button:first-child {
    background: #6f3b24;
    border-color: #6f3b24;
    color: #f8f1e7;
  }
  button:hover:not(:disabled) {
    filter: brightness(0.96);
  }
  button:disabled {
    opacity: 0.4;
    cursor: default;
  }
  .rows {
    display: grid;
    gap: 0.3rem;
  }
  .rows li {
    display: grid;
    grid-template-columns: auto 12rem 1fr auto;
    align-items: center;
    gap: 0.6rem;
    padding: 0.35rem 0.5rem;
    border: 1px solid #eadcc7;
    background: #fffaf2;
    font-size: 0.82rem;
  }
  .rows i {
    width: 0.8rem;
    height: 0.8rem;
    border-radius: 50%;
  }
  .rows span {
    color: #8a6a55;
    font-size: 0.75rem;
  }
  .acts {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(15rem, 1fr));
    gap: 0.4rem;
  }
  .acts button {
    padding: 0.55rem 0.7rem;
    text-align: left;
    font-size: 0.82rem;
  }
  @media (max-width: 700px) {
    .panel {
      position: fixed;
      inset: 4rem 0.75rem auto;
      width: auto;
    }
    .rows li {
      grid-template-columns: auto 1fr auto;
    }
    .rows span {
      display: none;
    }
  }
</style>
