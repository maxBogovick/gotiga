<script lang="ts">
  // Форма одной группы: открывается нажатием на блок. Кто, сколько, когда, откуда
  // и скорость вредителей этой группы (проценты от обычной).
  import { t } from '$lib/i18n';
  import { PEST_KEY } from '$lib/defence/ui/view';
  import { GAP, MAX_AT, MAX_COUNT, MAX_SPEED, MIN_SPEED, NORMAL_SPEED, sec, toSteps, type Editor, type Item } from './model.svelte';
  import PestPick from './PestPick.svelte';
  import SidePick from './SidePick.svelte';
  import Stepper from './Stepper.svelte';

  let { ed, g, onclose }: { ed: Editor; g: Item; onclose: () => void } = $props();

  let sliding = false;

  const PRESETS = [
    { key: 'adminWaveSpeedSlow', value: 60 },
    { key: 'adminWaveSpeedNormal', value: NORMAL_SPEED },
    { key: 'adminWaveSpeedFast', value: 160 },
  ] as const;
</script>

<div class="gf">
  <header>
    <h4>{$t('adminWaveGroupTitle')}: {$t(PEST_KEY[g.kind])} ×{g.count}</h4>
    <button type="button" class="x" aria-label={$t('adminWaveClose')} title={$t('adminWaveClose')} onclick={onclose}>×</button>
  </header>

  <section>
    <span class="cap">{$t('adminWaveWho')}</span>
    <PestPick value={g.kind} label={$t('adminWaveWho')} onpick={(kind) => ed.patch(g.id, { kind })} />
  </section>

  <div class="two">
    <section>
      <span class="cap" title={$t('adminWaveGapHint').replace('{s}', String(sec(GAP)))}>{$t('adminWaveCount')}</span>
      <Stepper value={g.count} min={1} max={MAX_COUNT} label={$t('adminWaveCount')} onchange={(count) => ed.patch(g.id, { count })} />
    </section>
    <section>
      <span class="cap">{$t('adminWaveAtCap')}</span>
      <Stepper value={sec(g.at)} min={0} max={sec(MAX_AT)} step={0.5} unit={$t('adminWaveSecUnit')} label={$t('adminWaveAt')} onchange={(s) => ed.patch(g.id, { at: toSteps(s) })} />
    </section>
  </div>

  <section>
    <span class="cap">{$t('adminWaveSideCap')}</span>
    <SidePick value={g.side} label={$t('adminWaveSide')} onpick={(side) => ed.patch(g.id, { side })} />
  </section>

  <section>
    <span class="cap">{$t('adminWaveSpeed')}</span>
    <div class="speed">
      <input
        type="range"
        min={MIN_SPEED}
        max={MAX_SPEED}
        step="10"
        value={g.speed}
        aria-label={$t('adminWaveSpeed')}
        oninput={(e) => {
          // Протяжка ползунка — один шаг истории, а не по шагу на каждое значение.
          if (!sliding) (ed.begin(), (sliding = true));
          ed.patch(g.id, { speed: Number(e.currentTarget.value) }, true);
        }}
        onchange={() => (sliding = false)}
      />
      <Stepper value={g.speed} min={MIN_SPEED} max={MAX_SPEED} step={10} unit="%" label={$t('adminWaveSpeed')} onchange={(speed) => ed.patch(g.id, { speed })} />
    </div>
    <div class="presets">
      {#each PRESETS as p (p.value)}
        <button type="button" class:on={g.speed === p.value} aria-pressed={g.speed === p.value} onclick={() => ed.patch(g.id, { speed: p.value })}>{$t(p.key)} · {p.value} %</button>
      {/each}
    </div>
    <p class="hint">{$t('adminWaveSpeedHint')}</p>
  </section>

  <footer>
    <button type="button" onclick={() => ed.duplicateGroup(g.id)}>{$t('adminWaveDuplicate')}</button>
    <button type="button" class="danger" onclick={() => (ed.removeGroup(g.id), onclose())}>{$t('adminWaveDelete')}</button>
  </footer>
</div>

<style>
  .gf {
    display: grid;
    gap: 0.8rem;
  }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.5rem;
  }
  h4 {
    font-size: 0.9rem;
    font-weight: 600;
    color: #34251c;
  }
  .x {
    width: 1.8rem;
    height: 1.8rem;
    border: 0;
    background: transparent;
    font-size: 1.3rem;
    line-height: 1;
    color: #6f3b24;
    cursor: pointer;
  }
  .x:hover {
    background: #f1e6d6;
  }
  /* Пять видов вредителей в одну строку формы. */
  .gf :global(.pp button) {
    padding: 0 0.4rem;
    gap: 0.25rem;
    font-size: 0.8rem;
  }
  section {
    display: grid;
    gap: 0.3rem;
    align-content: start;
  }
  .two {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 0.8rem;
  }
  .two section {
    justify-items: start;
  }
  .cap {
    font-size: 0.72rem;
    color: #8a6a55;
  }
  .speed {
    display: flex;
    align-items: center;
    gap: 0.7rem;
  }
  .speed input[type='range'] {
    flex: 1;
    min-width: 0;
    accent-color: #6f3b24;
  }
  .presets {
    display: flex;
    flex-wrap: wrap;
    gap: 0.3rem;
  }
  .presets button,
  footer button {
    height: 2rem;
    padding: 0 0.7rem;
    border: 1px solid #d8c6b1;
    background: #fffaf2;
    font-size: 0.78rem;
    color: #34251c;
    cursor: pointer;
  }
  .presets button:hover,
  footer button:hover {
    background: #f6ecdc;
  }
  .presets button.on {
    background: #6f3b24;
    border-color: #6f3b24;
    color: #f8f1e7;
  }
  .hint {
    font-size: 0.72rem;
    color: #8a6a55;
  }
  footer {
    display: flex;
    gap: 0.4rem;
    padding-top: 0.6rem;
    border-top: 1px solid #eadcc7;
  }
  footer .danger {
    margin-left: auto;
    color: #b3361c;
  }
</style>
