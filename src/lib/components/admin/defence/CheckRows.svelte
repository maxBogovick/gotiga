<script lang="ts">
  // Итог пробы по размерам отряда: полоса — сколько волн в среднем пройдено из всех.
  import { t } from '$lib/i18n';
  import type { CheckRow } from './probeTools';

  let { rows, base = null, pending = false, detail = false }: { rows: CheckRow[]; base?: CheckRow[] | null; pending?: boolean; detail?: boolean } = $props();
  const was = (n: number) => base?.find((b) => b.n === n);
</script>

<ul class="rows" class:pending aria-live="polite">
  {#each rows as r (r.n)}
    <li>
      <b>{$t('adminBalCheckSquad').replace('{n}', String(r.n))}</b>
      <span class="bar" title={$t('adminBalCheckRow').replace('{n}', String(r.n)).replace('{won}', String(r.won)).replace('{total}', String(r.total)).replace('{avg}', String(r.avg))}>
        <i style="width: {Math.min(100, (r.avg / Math.max(1, r.waves)) * 100)}%"></i>
      </span>
      <span class="txt">
        {$t('adminBalCheckShort').replace('{won}', String(r.won)).replace('{total}', String(r.total)).replace('{avg}', String(r.avg)).replace('{waves}', String(r.waves))}
        {#if was(r.n)}
          {@const d = Math.round((r.avg - was(r.n)!.avg) * 10) / 10}
          <em class:up={d > 0} class:down={d < 0}>{d === 0 ? $t('adminBalCheckSame') : $t('adminBalCheckWas').replace('{was}', String(was(r.n)!.avg)).replace('{d}', (d > 0 ? '+' : '') + String(d))}</em>
        {/if}
      </span>
      {#if detail}
        <span class="reach" title={$t('adminDefenceProbeReached')}>
          {#each r.reached as n, i (i)}<i style="height: {Math.max(8, (n / Math.max(1, r.total)) * 100)}%" title="{i + 1}: {n}/{r.total}"></i>{/each}
        </span>
      {/if}
    </li>
  {/each}
</ul>

<style>
  .rows {
    display: grid;
    gap: 0.3rem;
  }
  .rows.pending {
    opacity: 0.55;
  }
  li {
    display: grid;
    grid-template-columns: 7rem minmax(6rem, 14rem) 1fr;
    gap: 0.6rem;
    align-items: center;
    font-size: 0.82rem;
  }
  .bar {
    height: 0.7rem;
    background: #efe4d2;
  }
  .bar i {
    display: block;
    height: 100%;
    background: #6f3b24;
  }
  .txt {
    color: #6f3b24;
  }
  .reach {
    grid-column: 2 / -1;
    display: flex;
    gap: 2px;
    align-items: flex-end;
    height: 1.6rem;
  }
  .reach i {
    flex: 1;
    max-width: 1.4rem;
    background: #c9a98b;
  }
  em {
    margin-left: 0.4rem;
    font-style: normal;
    color: #8a6a55;
  }
  em.up {
    color: #4a7a3a;
  }
  em.down {
    color: #b3361c;
  }
</style>
