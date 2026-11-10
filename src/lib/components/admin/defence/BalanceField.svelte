<script lang="ts">
  // Одно число баланса: подпись, ползунок с засечкой значения по умолчанию,
  // поле ввода в понятных единицах, сброс. Красная рамка — число вне разумного
  // диапазона (сохранить можно, форма предупреждает).
  import { t } from '$lib/i18n';
  import type { BalanceField } from '$lib/defence/types';
  import { fromShown, outOfRange, toShown, unitKey } from './balanceTools';

  let {
    field,
    label,
    value,
    saved,
    onchange,
  }: {
    field: BalanceField;
    label: string;
    value: number;
    /** Число, которое сейчас сохранено на сервере: точка у изменённого. */
    saved: number;
    onchange: (v: number) => void;
  } = $props();

  const unit = $derived(field.unit === 'count' || field.unit === 'health' ? '' : $t(unitKey(field) as never));
  const min = $derived(Math.min(field.soft[0], value));
  const max = $derived(Math.max(field.soft[1], value, min + 1));
  const step = $derived(Math.max(1, Math.round((max - min) / 160)));
  const tick = $derived(Math.min(100, Math.max(0, ((field.default - min) / (max - min)) * 100)));
  const odd = $derived(outOfRange(field, value));
  const differs = $derived(value !== field.default);
  const unsaved = $derived(value !== saved);
  const shownStep = $derived(field.unit === 'steps' ? 0.1 : field.unit === 'milli' ? 0.05 : 1);

  function typed(e: Event) {
    const n = Number((e.currentTarget as HTMLInputElement).value.replace(',', '.'));
    if (Number.isFinite(n)) onchange(fromShown(field, n));
  }
</script>

<div class="row" class:odd class:unsaved>
  <div class="name">
    <span class="label">{label}</span>
    <span class="meta">
      {$t('adminBalDefault').replace('{v}', `${toShown(field, field.default)}${unit ? ' ' + unit : ''}`)}
      {#if odd}<b class="warn"> · {$t('adminBalOutOfRange').replace('{a}', String(toShown(field, field.soft[0]))).replace('{b}', String(toShown(field, field.soft[1])))}</b>{/if}
    </span>
  </div>
  <div class="slider">
    <input type="range" {min} {max} {step} {value} aria-label={label} oninput={(e) => onchange(Number((e.currentTarget as HTMLInputElement).value))} />
    <span class="tick" style="left: {tick}%" aria-hidden="true"></span>
  </div>
  <div class="num">
    <input type="number" step={shownStep} min={toShown(field, field.hard[0])} max={toShown(field, field.hard[1])} value={toShown(field, value)} aria-label={label} onchange={typed} />
    <span class="unit">{unit}</span>
    <button type="button" class="reset" disabled={!differs} title={$t('adminBalReset')} aria-label={$t('adminBalReset')} onclick={() => onchange(field.default)}>↺</button>
  </div>
</div>

<style>
  .row {
    display: grid;
    grid-template-columns: minmax(0, 1.4fr) minmax(8rem, 1fr) auto;
    gap: 0.5rem 1rem;
    align-items: center;
    padding: 0.45rem 0.6rem;
    border-bottom: 1px solid #ecdfce;
    border-left: 3px solid transparent;
  }
  .row.unsaved {
    border-left-color: #c65f3c;
    background: #fbf3e8;
  }
  .row.odd {
    background: #fbeae4;
  }
  .label {
    display: block;
    font-size: 0.85rem;
    line-height: 1.25;
  }
  .meta {
    font-size: 0.72rem;
    color: #8a6a55;
  }
  .warn {
    color: #b3361c;
    font-weight: 600;
  }
  .slider {
    position: relative;
    height: 1.4rem;
    display: flex;
    align-items: center;
  }
  .slider input {
    width: 100%;
    accent-color: #6f3b24;
  }
  .tick {
    position: absolute;
    top: 0.15rem;
    bottom: 0.15rem;
    width: 2px;
    margin-left: -1px;
    background: #c65f3c;
    opacity: 0.55;
    pointer-events: none;
  }
  .num {
    display: flex;
    align-items: center;
    gap: 0.3rem;
  }
  .num input {
    width: 5.5rem;
    padding: 0.2rem 0.35rem;
    border: 1px solid #d8c6b1;
    background: #fffaf2;
    text-align: right;
    font-variant-numeric: tabular-nums;
  }
  .odd .num input {
    border-color: #b3361c;
  }
  .unit {
    min-width: 2.2rem;
    font-size: 0.75rem;
    color: #8a6a55;
  }
  .reset {
    width: 1.7rem;
    height: 1.7rem;
    border: 1px solid #d8c6b1;
    background: #fffaf2;
    color: #6f3b24;
    cursor: pointer;
  }
  .reset:disabled {
    opacity: 0.25;
    cursor: default;
  }
  @media (max-width: 720px) {
    .row {
      grid-template-columns: 1fr auto;
    }
    .slider {
      grid-column: 1 / -1;
      order: 3;
    }
  }
</style>
