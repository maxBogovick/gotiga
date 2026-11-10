<script lang="ts">
  // Вкладка «Проба ботом»: отряд с полки играет без человека, по выбранной работе.
  import { onMount } from 'svelte';
  import { t } from '$lib/i18n';
  import { api, ApiError } from '$lib/api';
  import type { AdminDefenceWork, DefenceProbe } from '$lib/defence/types';
  import { harmTotals, harmWord } from './probeTools';

  let { flash }: { flash: (m: string, ms?: number) => void } = $props();

  let works = $state<AdminDefenceWork[]>([]);
  let busy = $state(false);
  let probe = $state<DefenceProbe | null>(null);
  let req = $state({ figurineId: '', hard: false, level: 1, seeds: 10, squadSize: 3 });

  onMount(async () => {
    try {
      works = (await api.adminListDefenceWorks()).filter((w) => w.saved);
    } catch {
      /* без списка работ проба идёт по стандартной работе */
    }
  });

  async function run() {
    busy = true;
    probe = null;
    try {
      probe = await api.adminDefenceProbe({ figurineId: req.figurineId || undefined, hard: req.hard, level: Number(req.level), seeds: Number(req.seeds), squadSize: Number(req.squadSize) });
    } catch (err) {
      flash(err instanceof ApiError ? err.message : String(err));
    }
    busy = false;
  }

  function boss(p: DefenceProbe) {
    const w = p.runs.flatMap((r) => r.waves).filter((x) => (x.bossSeconds ?? 0) > 0);
    if (!w.length) return null;
    const avg = (f: (x: (typeof w)[number]) => number) => Math.round((w.reduce((a, x) => a + f(x), 0) / w.length) * 10) / 10;
    return { seconds: avg((x) => x.bossSeconds ?? 0), reflections: avg((x) => x.reflections ?? 0), fire: avg((x) => x.firePeak ?? 0) };
  }
  const harm = $derived(probe ? harmTotals(probe) : []);
  const harmMax = $derived(Math.max(1, ...harm.map(([, v]) => v)));
  const reachedMax = $derived(Math.max(1, ...(probe?.reached ?? [1])));
</script>

<p class="text">{$t('adminDefenceProbeText')}</p>
<div class="form">
  <select bind:value={req.figurineId}>
    <option value="">{$t('adminDefenceProbeAnyWork')}</option>
    {#each works as w (w.figurineId)}<option value={w.figurineId}>{w.name}</option>{/each}
  </select>
  <label>{$t('adminDefenceProbeLevel')} <input type="number" min="1" max="10" bind:value={req.level} /></label>
  <label>{$t('adminDefenceProbeSeeds')} <input type="number" min="1" max="30" bind:value={req.seeds} /></label>
  <label>{$t('adminDefenceProbeSquadSize')} <input type="number" min="1" max="3" bind:value={req.squadSize} /></label>
  <label class="chk"><input type="checkbox" bind:checked={req.hard} /> {$t('defenceHard')}</label>
  <button type="button" class="primary" disabled={busy} onclick={run}>{busy ? $t('adminBalChecking') : $t('adminDefenceProbeRun')}</button>
</div>

{#if probe}
  <p>
    {$t('adminDefenceProbeSquad')}: {probe.squad.join(', ')} ·
    {$t('adminDefenceProbeWon').replace('{n}', String(probe.won)).replace('{total}', String(probe.runs.length))}
  </p>

  <h4>{$t('adminDefenceProbeReached')}</h4>
  <ul class="bars">
    {#each probe.reached as n, i (i)}
      <li><span>{i + 1}</span><i style="width: {(n / reachedMax) * 100}%"></i><b>{n}</b></li>
    {/each}
  </ul>

  <h4>{$t('adminDefenceProbeHarm')}</h4>
  <ul class="bars">
    {#each harm as [k, v] (k)}
      <li class="wide"><span>{harmWord(k)}</span><i style="width: {(v / harmMax) * 100}%"></i><b>{v}</b></li>
    {/each}
  </ul>

  {#if boss(probe)}
    {@const b = boss(probe)!}
    <p>{$t('adminDefenceProbeBoss').replace('{s}', String(b.seconds)).replace('{r}', String(b.reflections)).replace('{f}', String(b.fire))}</p>
  {/if}

  <table>
    <tbody>
      {#each probe.runs as r (r.seed)}
        <tr>
          <td>#{r.seed}</td>
          <td>{r.won ? '✓' : '✗'} {r.cleared}</td>
          <td>{r.waves.map((w) => `${w.wave + 1}:${w.seconds}s/${w.workHp}`).join('  ')}</td>
        </tr>
      {/each}
    </tbody>
  </table>
{/if}

<style>
  .text {
    margin-bottom: 0.7rem;
    color: #6f3b24;
  }
  .form {
    display: flex;
    flex-wrap: wrap;
    gap: 0.7rem;
    align-items: center;
    margin-bottom: 1rem;
  }
  input,
  select {
    padding: 0.3rem 0.5rem;
    border: 1px solid #d8c6b1;
    background: #fffaf2;
    border-radius: 0;
  }
  input[type='number'] {
    width: 4rem;
  }
  .chk {
    display: flex;
    gap: 0.3rem;
    align-items: center;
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
    opacity: 0.5;
  }
  h4 {
    margin: 1rem 0 0.3rem;
    font-size: 0.8rem;
    color: #6f3b24;
  }
  .bars {
    display: grid;
    gap: 0.2rem;
    max-width: 34rem;
  }
  .bars li {
    display: grid;
    grid-template-columns: 2rem 1fr 3rem;
    gap: 0.5rem;
    align-items: center;
    font-size: 0.8rem;
  }
  .bars li.wide {
    grid-template-columns: 8rem 1fr 3.5rem;
  }
  .bars i {
    display: block;
    height: 0.7rem;
    background: #6f3b24;
  }
  .bars b {
    text-align: right;
    font-weight: 500;
  }
  table {
    margin-top: 1rem;
    font-size: 0.75rem;
  }
  td {
    padding: 0.15rem 0.8rem 0.15rem 0;
    border-top: 1px solid #ecdfce;
  }
</style>
