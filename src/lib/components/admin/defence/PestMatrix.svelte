<script lang="ts">
  // Вредители одной таблицей: строка — вредитель, столбец — свойство. Те же числа,
  // что в списке ниже, но вся сила врагов видна на одном экране.
  import { t } from '$lib/i18n';
  import type { BalanceField, PestKind } from '$lib/defence/types';
  import { PEST_KEY } from '$lib/defence/ui/view';
  import { PEST_COLS, PEST_ROWS, fromShown, matrixPath, outOfRange, toShown, unitKey } from './balanceTools';

  let {
    byPath,
    draft,
    saved,
    colName,
    onchange,
  }: {
    byPath: Map<string, BalanceField>;
    draft: Record<string, number>;
    saved: Record<string, number>;
    colName: (col: string) => string;
    onchange: (path: string, v: number) => void;
  } = $props();

  const unitOf = (col: string) => {
    const f = PEST_ROWS.map((r) => byPath.get(matrixPath(r, col))).find(Boolean);
    return !f || f.unit === 'count' || f.unit === 'health' ? '' : $t(unitKey(f) as never);
  };
  const cols = $derived(PEST_COLS.filter((c) => PEST_ROWS.some((r) => byPath.has(matrixPath(r, c)))));

  function typed(f: BalanceField, e: Event) {
    const n = Number((e.currentTarget as HTMLInputElement).value.replace(',', '.'));
    if (Number.isFinite(n)) onchange(f.path, fromShown(f, n));
  }
</script>

<div class="wrap">
  <table>
    <thead>
      <tr>
        <th></th>
        {#each cols as c (c)}<th>{colName(c)}{#if unitOf(c)}<small>{unitOf(c)}</small>{/if}</th>{/each}
      </tr>
    </thead>
    <tbody>
      {#each PEST_ROWS as r (r)}
        <tr>
          <th scope="row">{$t(PEST_KEY[r as PestKind])}</th>
          {#each cols as c (c)}
            {@const f = byPath.get(matrixPath(r, c))}
            <td>
              {#if f}
                {@const v = draft[f.path] ?? f.default}
                <input
                  type="number"
                  step="any"
                  class:odd={outOfRange(f, v)}
                  class:unsaved={v !== (saved[f.path] ?? f.default)}
                  class:differs={v !== f.default}
                  value={toShown(f, v)}
                  min={toShown(f, f.hard[0])}
                  max={toShown(f, f.hard[1])}
                  aria-label="{$t(PEST_KEY[r as PestKind])}: {colName(c)}"
                  title={$t('adminBalDefault').replace('{v}', String(toShown(f, f.default)))}
                  onchange={(e) => typed(f, e)}
                />
              {:else}
                <span class="none">—</span>
              {/if}
            </td>
          {/each}
        </tr>
      {/each}
    </tbody>
  </table>
</div>

<style>
  .wrap {
    overflow-x: auto;
    border: 1px solid #ecdfce;
  }
  table {
    border-collapse: collapse;
    min-width: 100%;
    font-size: 0.8rem;
  }
  th,
  td {
    padding: 0.3rem 0.4rem;
    border-bottom: 1px solid #ecdfce;
    text-align: center;
  }
  thead th {
    font-weight: 500;
    color: #6f3b24;
    white-space: normal;
    min-width: 5.2rem;
  }
  thead small {
    display: block;
    font-size: 0.65rem;
    color: #8a6a55;
  }
  tbody th {
    text-align: left;
    white-space: nowrap;
    font-weight: 600;
    position: sticky;
    left: 0;
    background: #fffaf2;
  }
  input {
    width: 4.6rem;
    padding: 0.25rem 0.3rem;
    border: 1px solid #d8c6b1;
    background: #fff;
    border-radius: 0;
    text-align: right;
    font-size: 0.8rem;
  }
  input.differs {
    background: #fbf3e8;
  }
  input.unsaved {
    border-color: #c65f3c;
    box-shadow: inset 3px 0 0 #c65f3c;
  }
  input.odd {
    background: #fbeae4;
    border-color: #b3361c;
  }
  .none {
    color: #c9b79e;
  }
</style>
