<script lang="ts">
  // Редактор волн «Обороны работы» (§ 32). Состояние, история правок и пределы — в
  // `waves/model.svelte.ts`; вид — лента времени (`waves/WaveTimeline.svelte`).
  import { onMount, untrack } from 'svelte';
  import { t } from '$lib/i18n';
  import type { Group } from '$lib/defence/types';
  import { Editor, GAP, sec } from './waves/model.svelte';
  import CheckRows from './CheckRows.svelte';
  import { runChecks, type CheckRow } from './probeTools';
  import WaveTimeline from './waves/WaveTimeline.svelte';

  let {
    saved,
    builtIn,
    busy,
    onsave,
    flash,
    ondirty,
  }: {
    /** Свои волны, сохранённые на сервере; пусто — идут волны движка. */
    saved: Group[][];
    builtIn: Group[][];
    busy: boolean;
    onsave: (waves: Group[][]) => void;
    flash: (message: string, ms?: number) => void;
    ondirty?: (dirty: boolean) => void;
  } = $props();

  const ed = new Editor((m) => flash(m));
  let json = $state('');
  let checkOn = $state(false);
  let checkRows = $state<CheckRow[] | null>(null);
  let checking = $state(false);
  let level = $state(1);
  let hard = $state(false);
  let seq = 0;

  /** Проверка волн ботом идёт сама, пока она открыта: черновик не сохраняется. */
  $effect(() => {
    if (!checkOn) return;
    const waves = ed.custom ? ed.toGroups() : [];
    const [lv, hd] = [level, hard];
    const timer = setTimeout(async () => {
      const mine = ++seq;
      checking = true;
      try {
        const rows = await runChecks({ waves, level: lv, hard: hd });
        if (mine === seq) checkRows = rows;
      } catch (err) {
        if (mine === seq) flash(err instanceof Error ? err.message : String(err));
      }
      if (mine === seq) checking = false;
    }, 500);
    return () => clearTimeout(timer);
  });

  $effect(() => {
    const [s, b] = [saved, builtIn];
    untrack(() => ed.load(s, b));
  });

  $effect(() => ondirty?.(ed.dirty));

  /** Положить волны из журнала в редактор (одним шагом истории, не сохраняя). */
  export function setDraft(waves: Group[][]): boolean {
    if (!waves.length) return (ed.backToEngine(builtIn), true);
    return ed.importJson(JSON.stringify(waves));
  }

  onMount(() => {
    const key = (e: KeyboardEvent) => {
      const tag = (e.target as HTMLElement | null)?.tagName;
      if (tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT') return;
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'z') (e.preventDefault(), e.shiftKey ? ed.redo() : ed.undo());
    };
    window.addEventListener('keydown', key);
    return () => window.removeEventListener('keydown', key);
  });
</script>

<div class="waves">
  <p class="intro">{$t('adminWaveIntro').replace('{s}', String(sec(GAP)))}</p>

  <div class="bar">
    <span class="state" class:own={ed.custom}>{ed.custom ? $t('adminWaveCustomNote') : $t('adminWaveBuiltInNote')}</span>
    {#if ed.dirty}<b class="unsaved">{$t('adminWaveUnsaved')}</b>{/if}
    {#if ed.note}<span class="note">{ed.note}</span>{/if}
    <span class="tools">
      <button type="button" disabled={!ed.depth} onclick={() => ed.undo()} title="Ctrl+Z">{$t('adminWaveUndo')}</button>
      <button type="button" disabled={!ed.ahead} onclick={() => ed.redo()} title="Ctrl+Shift+Z">{$t('adminWaveRedo')}</button>
      <button type="button" disabled={!ed.custom} onclick={() => ed.backToEngine(builtIn)}>{$t('adminWaveReturn')}</button>
      <button type="button" class="primary" disabled={busy || !ed.dirty} onclick={() => onsave(ed.custom ? ed.toGroups() : [])}>{$t('adminDefenceSave')}</button>
    </span>
  </div>

  <WaveTimeline {ed} />

  <details class="check" bind:open={checkOn}>
    <summary>{$t('adminWaveCheck')}</summary>
    <p class="hint">{$t('adminWaveCheckText')}</p>
    <div class="row">
      <label>{$t('adminDefenceProbeLevel')} <input type="number" min="1" max="10" bind:value={level} /></label>
      <label class="chk"><input type="checkbox" bind:checked={hard} /> {$t('defenceHard')}</label>
      <span class="hint">{checking ? $t('adminBalChecking') : $t('adminBalCheckLive')}</span>
    </div>
    {#if checkRows}<CheckRows rows={checkRows} pending={checking} detail />{/if}
  </details>

  <details class="json">
    <summary>{$t('adminWaveJson')}</summary>
    <textarea rows="5" placeholder={JSON.stringify(builtIn[0] ?? [])} bind:value={json}></textarea>
    <button type="button" disabled={!json.trim()} onclick={() => (ed.importJson(json) ? (json = '') : flash($t('adminDefenceWavesBad')))}>{$t('adminWaveJsonApply')}</button>
  </details>
</div>

<style>
  .waves {
    display: grid;
    gap: 0.9rem;
  }
  .intro {
    max-width: 60rem;
    color: #6f3b24;
    font-size: 0.85rem;
  }
  .bar {
    position: sticky;
    /* Страница даёт полю отступ 1,5 rem; залипание считается от внутренней кромки отступа. */
    top: -1.5rem;
    z-index: 30;
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem 1rem;
    align-items: center;
    padding: 0.55rem 0.7rem;
    background: #fffaf2;
    border: 1px solid #d8c6b1;
    box-shadow: 0 2px 8px rgb(52 37 28 / 0.08);
  }
  @media (max-width: 700px) {
    .bar {
      position: static;
    }
  }
  .state {
    font-size: 0.8rem;
    color: #8a6a55;
  }
  .state.own {
    color: #34251c;
    font-weight: 600;
  }
  .unsaved {
    color: #c65f3c;
    font-size: 0.8rem;
  }
  .note {
    font-size: 0.8rem;
    color: #34251c;
    padding: 0.1rem 0.5rem;
    background: #f1e6d6;
  }
  .tools {
    display: flex;
    flex-wrap: wrap;
    gap: 0.35rem;
    margin-left: auto;
  }
  .tools button,
  .json button {
    padding: 0.35rem 0.8rem;
    border: 1px solid #d8c6b1;
    background: #fffaf2;
    font-size: 0.8rem;
    cursor: pointer;
  }
  .tools button.primary {
    background: #6f3b24;
    color: #f8f1e7;
    border-color: #6f3b24;
  }
  .tools button:disabled,
  .json button:disabled {
    opacity: 0.4;
    cursor: default;
  }
  .check {
    padding: 0.5rem 0.7rem;
    border: 1px solid #d8c6b1;
    background: #fffaf2;
  }
  .check summary {
    cursor: pointer;
    font-size: 0.85rem;
    font-weight: 600;
    color: #6f3b24;
  }
  .check .hint {
    margin: 0.4rem 0;
    font-size: 0.75rem;
    color: #8a6a55;
  }
  .check .row {
    display: flex;
    flex-wrap: wrap;
    gap: 0.8rem;
    align-items: center;
    margin-bottom: 0.5rem;
    font-size: 0.8rem;
  }
  .check input[type='number'] {
    width: 3.5rem;
    padding: 0.2rem 0.4rem;
    border: 1px solid #d8c6b1;
    border-radius: 0;
  }
  .json textarea {
    display: block;
    width: 100%;
    margin: 0.4rem 0;
    padding: 0.4rem;
    border: 1px solid #d8c6b1;
    background: #fff;
    font: 12px ui-monospace, monospace;
  }
  .json summary {
    cursor: pointer;
    font-size: 0.8rem;
    color: #6f3b24;
  }
</style>
