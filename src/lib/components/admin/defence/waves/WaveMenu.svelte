<script lang="ts">
  // Действия над волной словами, без значков: что нажать, то и написано.
  import { t } from '$lib/i18n';
  import type { Editor } from './model.svelte';

  let { ed, wi }: { ed: Editor; wi: number } = $props();
  let el = $state<HTMLDetailsElement>();
  const done = (f: () => void) => () => {
    f();
    if (el) el.open = false;
  };
</script>

<details class="menu" bind:this={el}>
  <summary>{$t('adminWaveActions')}</summary>
  <div class="list">
    <button type="button" onclick={done(() => ed.duplicateWave(wi))}>{$t('adminWaveCopyWave')}</button>
    <button type="button" disabled={wi === 0} onclick={done(() => ed.moveWave(wi, wi - 1))}>{$t('adminWaveEarlier').replace('{n}', String(wi))}</button>
    <button type="button" disabled={wi === ed.waves.length - 1} onclick={done(() => ed.moveWave(wi, wi + 1))}>{$t('adminWaveLater').replace('{n}', String(wi + 2))}</button>
    <button type="button" class="danger" onclick={done(() => ed.removeWave(wi))}>{$t('adminWaveRemove')}</button>
  </div>
</details>

<style>
  .menu {
    position: relative;
  }
  summary {
    list-style: none;
    cursor: pointer;
    padding: 0.35rem 0.7rem;
    border: 1px solid #d8c6b1;
    background: #fffaf2;
    font-size: 0.8rem;
    white-space: nowrap;
  }
  summary::-webkit-details-marker {
    display: none;
  }
  summary::after {
    content: ' ▾';
  }
  .list {
    position: absolute;
    right: 0;
    z-index: 20;
    min-width: 17rem;
    margin-top: 2px;
    display: grid;
    background: #fffdf8;
    border: 1px solid #c9b79e;
    box-shadow: 0 6px 18px rgb(52 37 28 / 0.18);
  }
  .list button {
    text-align: left;
    padding: 0.55rem 0.8rem;
    border: 0;
    border-bottom: 1px solid #f0e4d2;
    background: transparent;
    font-size: 0.82rem;
    cursor: pointer;
  }
  .list button:hover:not(:disabled) {
    background: #f6ecdc;
  }
  .list button:disabled {
    opacity: 0.35;
    cursor: default;
  }
  .danger {
    color: #b3361c;
  }
</style>
