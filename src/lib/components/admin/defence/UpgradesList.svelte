<script lang="ts">
  /** Все улучшения карт: что есть, какой темы и способности, что нужно взять раньше,
   *  с какого уровня открыто и что даёт один ранг (числа по умолчанию, из движка:
   *  своей таблицы у страницы нет). Числа правят во вкладке «Баланс», группа
   *  «Улучшения». */
  import { onMount } from 'svelte';
  import { t, type TranslationKey } from '$lib/i18n';
  import { loadEngine, type Theme, type Up, type UpgradeInfo } from '$lib/defence/engine';

  let list = $state<UpgradeInfo[]>([]);
  let failed = $state(false);

  onMount(async () => {
    try {
      list = (await loadEngine()).catalog().upgrades ?? [];
    } catch {
      failed = true;
    }
  });

  const cap = (s: string) => s[0].toUpperCase() + s.slice(1);
  const nameKey = (u: Up) => `defenceUp3${cap(u)}` as TranslationKey;
  const textKey = (u: Up) => `defenceUp3${cap(u)}Text` as TranslationKey;
  const themeKey = (th: Theme) => `defenceTheme${cap(th)}` as TranslationKey;
  const actionKey = (a: string) => `defenceAction${cap(a)}` as TranslationKey;

  /** Порядок групп: общие, затем темы, затем сочетания. */
  const THEMES: Theme[] = ['range', 'area', 'move', 'slow', 'guard', 'heal'];
  const groups = $derived([
    { name: $t('defenceGuideGeneral'), rows: list.filter((i) => !i.combo && !i.themes.length) },
    ...THEMES.map((th) => ({ name: $t(themeKey(th)), rows: list.filter((i) => !i.combo && i.themes[0] === th) })),
    { name: $t('defenceGuideCombos'), rows: list.filter((i) => i.combo) },
  ]);

  /** Что даёт один ранг: число и единица из каталога движка. */
  function perRank(i: UpgradeInfo): string {
    const n = i.step;
    switch (i.unit) {
      case 'percent':
        return `${n} %`;
      case 'cells':
        return `${(n / 1000).toLocaleString('ru-RU', { maximumFractionDigits: 1 })} ${$t('adminDefenceUnitCells')}`;
      case 'seconds':
        return `${(n / 30).toLocaleString('ru-RU', { maximumFractionDigits: 1 })} ${$t('adminDefenceUnitSeconds')}`;
      default:
        return `+${n}`;
    }
  }
</script>

<p class="text">{$t('adminDefenceUpgradesText').replace('{n}', String(list.length))}</p>
{#if failed}
  <p class="text">{$t('adminDefenceUpgradesFailed')}</p>
{:else}
  {#each groups as g (g.name)}
    {#if g.rows.length}
      <h3>{g.name} · {g.rows.length}</h3>
      <table>
        <thead>
          <tr>
            <th>{$t('adminDefenceUpgradesName')}</th>
            <th>{$t('adminDefenceUpgradesEffect')}</th>
            <th>{$t('adminDefenceUpgradesStep')}</th>
            <th>{$t('adminDefenceUpgradesRule')}</th>
          </tr>
        </thead>
        <tbody>
          {#each g.rows as i (i.id)}
            <tr>
              <td><strong>{$t(nameKey(i.id))}</strong></td>
              <td>{$t(textKey(i.id))}</td>
              <td class="num">{perRank(i)}</td>
              <td class="rule">
                {$t('defenceGuideMax').replace('{n}', String(i.maxRank))} · {$t('defenceGuideFromLevel').replace('{n}', String(i.unlock))}
                {#if i.ability}<br />{$t(actionKey(i.ability))}{/if}
                {#if i.combo}<br />{i.combo.map((th) => $t(themeKey(th))).join(' + ')}{/if}
                {#if i.requires}<br />{$t('defenceTreeNeedFirst').replace('{name}', $t(nameKey(i.requires)))}{/if}
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
    {/if}
  {/each}
{/if}

<style>
  .text {
    max-width: 52rem;
    color: #6f3b24;
  }
  h3 {
    margin: 1.4rem 0 0.4rem;
    font-size: 0.78rem;
    letter-spacing: 0.1em;
    text-transform: uppercase;
    color: #8a6a55;
  }
  table {
    width: 100%;
    border-collapse: collapse;
    font-size: 0.86rem;
  }
  th,
  td {
    padding: 0.35rem 0.6rem;
    border-bottom: 1px solid #d8c6b1;
    text-align: left;
    vertical-align: top;
  }
  th {
    font-weight: 600;
    color: #6f3b24;
  }
  .num {
    white-space: nowrap;
  }
  .rule {
    color: #8a6a55;
    font-size: 0.8rem;
  }
</style>
