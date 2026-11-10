<script lang="ts">
  import { t } from '$lib/i18n';
  // Число с кнопками «−» и «+» вместо мелких стрелок поля number.
  let {
    value,
    min,
    max,
    step = 1,
    unit = '',
    label,
    onchange,
  }: { value: number; min: number; max: number; step?: number; unit?: string; label: string; onchange: (n: number) => void } = $props();

  const fmt = (n: number) => String(Math.round(n * 10) / 10).replace('.', ',');
  const fit = (n: number) => Math.min(max, Math.max(min, Math.round(n * 10) / 10));

  function typed(e: Event) {
    const input = e.currentTarget as HTMLInputElement;
    const n = Number(input.value.replace(',', '.'));
    const next = Number.isFinite(n) ? fit(n) : value;
    input.value = fmt(next);
    if (next !== value) onchange(next);
  }

  function key(e: KeyboardEvent) {
    if (e.key === 'ArrowUp') (e.preventDefault(), onchange(fit(value + step)));
    if (e.key === 'ArrowDown') (e.preventDefault(), onchange(fit(value - step)));
  }
</script>

<div class="st" role="group" aria-label={label}>
  <button type="button" aria-label="{label}: {$t('adminWaveLess')}" title={$t('adminWaveLess')} disabled={value <= min} onclick={() => onchange(fit(value - step))}>−</button>
  <input inputmode="decimal" aria-label={label} value={fmt(value)} onchange={typed} onkeydown={key} onfocus={(e) => e.currentTarget.select()} />
  {#if unit}<span class="u">{unit}</span>{/if}
  <button type="button" aria-label="{label}: {$t('adminWaveMore')}" title={$t('adminWaveMore')} disabled={value >= max} onclick={() => onchange(fit(value + step))}>+</button>
</div>

<style>
  .st {
    display: inline-flex;
    align-items: stretch;
    border: 1px solid #d8c6b1;
    background: #fffaf2;
    height: 2.2rem;
  }
  button {
    width: 2rem;
    border: 0;
    background: transparent;
    font-size: 1.1rem;
    line-height: 1;
    cursor: pointer;
    color: #6f3b24;
  }
  button:hover:not(:disabled) {
    background: #f1e6d6;
  }
  button:disabled {
    opacity: 0.3;
    cursor: default;
  }
  input {
    width: 3.9rem;
    border: 0;
    border-inline: 1px solid #eadcc7;
    background: transparent;
    border-radius: 0;
    outline: none;
    text-align: center;
    font-size: 0.95rem;
    color: #34251c;
  }
  .u {
    align-self: center;
    padding: 0 0.15rem 0 0.3rem;
    font-size: 0.8rem;
    color: #8a6a55;
  }
  input:focus-visible {
    background: #fff;
    box-shadow: inset 0 -2px 0 #6f3b24;
  }
  .u + button {
    border-left: 1px solid #eadcc7;
  }
</style>
