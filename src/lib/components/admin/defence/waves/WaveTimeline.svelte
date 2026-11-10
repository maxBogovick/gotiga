<script lang="ts">
  // Волна рисуется прямо на дорожках, как в видеоредакторе: нажатие создаёт группу,
  // перетаскивание меняет секунду и сторону, правый край — число. Числа точнее — под лентой.
  import { t } from '$lib/i18n';
  import type { PestKind } from '$lib/defence/types';
  import { PEST_KEY } from '$lib/defence/ui/view';
  import Lanes from './Lanes.svelte';
  import PestPick from './PestPick.svelte';
  import WaveMenu from './WaveMenu.svelte';
  import WaveTemplates from './WaveTemplates.svelte';
  import { COLORS, endOf, mixOf, sec, totalOf, type Editor } from './model.svelte';

  let { ed }: { ed: Editor } = $props();
  let brush = $state<PestKind>('mouse');
  const wave = $derived(ed.waves[ed.cur]);
</script>

<div class="b">
  <div class="tabs" role="tablist">
    {#each ed.waves as w, wi (w.id)}
      <button type="button" role="tab" aria-label={$t('adminWaveTabLabel').replace('{n}', String(wi + 1)).replace('{c}', String(totalOf(w)))} title={$t('adminWaveTabLabel').replace('{n}', String(wi + 1)).replace('{c}', String(totalOf(w)))} aria-selected={wi === ed.cur} class:on={wi === ed.cur} onclick={() => ((ed.cur = wi), (ed.sel = null))}>
        <b>{wi + 1}</b><small>{totalOf(w)}</small>
      </button>
    {/each}
    <button type="button" class="plus" onclick={() => ed.addWave()}>+ {$t('adminWaveAdd')}</button>
  </div>

  {#if wave}
    <header>
      <h3>{$t('adminWaveTitle').replace('{n}', String(ed.cur + 1))}</h3>
      <span class="dim">{$t('adminWaveTotal').replace('{n}', String(totalOf(wave))).replace('{s}', String(sec(endOf(wave))))}</span>
      <span class="chips">
        {#each mixOf(wave) as [k, n] (k)}<span class="chip" style="--c: {COLORS[k]}">{$t(PEST_KEY[k])} ×{n}</span>{/each}
      </span>
      {#if ed.cur === 0}<span class="boss">{$t('adminWaveBossNote')}</span>{/if}
      <span class="grow"></span>
      <WaveTemplates {ed} />
      <WaveMenu {ed} wi={ed.cur} />
    </header>

    <div class="brush">
      <span class="cap">{$t('adminWaveBrush')}</span>
      <PestPick value={brush} label={$t('adminWaveBrush')} onpick={(k) => (brush = k)} />
      <button type="button" class="addg" onclick={() => ed.addGroup(ed.cur, { kind: brush })}>+ {$t('adminWaveGroupAdd')}</button>
    </div>
    <p class="how">{$t('adminWaveHow')}</p>

    <Lanes {ed} {wave} wi={ed.cur} editable rowH={42} {brush} />
    {#if wave.groups.length === 0}<p class="dim">{$t('adminWaveEmpty')}</p>{/if}
  {/if}
</div>

<style>
  .b {
    display: grid;
    gap: 0.9rem;
  }
  .tabs {
    display: flex;
    flex-wrap: wrap;
    gap: 0.3rem;
  }
  .tabs button {
    display: grid;
    justify-items: center;
    min-width: 3.1rem;
    padding: 0.3rem 0.5rem;
    border: 1px solid #d8c6b1;
    background: #fffaf2;
    cursor: pointer;
  }
  .tabs b {
    font-size: 1.05rem;
    color: #6f3b24;
  }
  .tabs small {
    font-size: 0.68rem;
    color: #8a6a55;
  }
  .tabs .on {
    background: #6f3b24;
    border-color: #6f3b24;
  }
  .tabs .on b,
  .tabs .on small {
    color: #f8f1e7;
  }
  .tabs .plus {
    align-content: center;
    border-style: dashed;
    font-size: 0.82rem;
    color: #6f3b24;
  }
  header {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem 0.9rem;
    align-items: center;
  }
  h3 {
    font-size: 1.3rem;
    font-weight: 600;
  }
  .dim {
    font-size: 0.8rem;
    color: #8a6a55;
  }
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 0.3rem;
  }
  .chip {
    padding: 0.05rem 0.55rem;
    border: 1px solid var(--c);
    border-radius: 999px;
    font-size: 0.75rem;
  }
  .boss {
    font-size: 0.75rem;
    color: #8a6a55;
  }
  .grow {
    flex: 1;
  }
  .brush {
    display: flex;
    flex-wrap: wrap;
    gap: 0.6rem;
    align-items: center;
  }
  .cap {
    font-size: 0.75rem;
    color: #8a6a55;
  }
  .addg {
    height: 2.2rem;
    padding: 0 0.8rem;
    border: 1px dashed #b89b7c;
    background: transparent;
    color: #6f3b24;
    font-size: 0.82rem;
    cursor: pointer;
  }
  .addg:hover {
    background: #f6ecdc;
  }
  .how {
    font-size: 0.8rem;
    color: #6f3b24;
  }
</style>
