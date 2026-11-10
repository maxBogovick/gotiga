<script lang="ts">
  // Четыре дорожки по сторонам комнаты, по горизонтали время. Группа — блок: левый
  // край — секунда выхода, длина — число вредителей. В режиме правки блок тянут
  // (время и сторона), правый край тянут (число), по пустому месту нажимают (новая группа).
  // Нажатие на блок без сдвига открывает форму группы (`GroupPopover`).
  import { tick as settled } from 'svelte';
  import { t } from '$lib/i18n';
  import type { PestKind, Side } from '$lib/defence/types';
  import { PEST_KEY, SIDE_KEY } from '$lib/defence/ui/view';
  import GroupPopover from './GroupPopover.svelte';
  import { COLORS, GAP, NORMAL_SPEED, SIDES, STEPS, horizonOf, sec, type Editor, type Item, type Wave } from './model.svelte';

  let { ed, wave, wi, editable = false, rowH = 22, brush = 'mouse' }: { ed: Editor; wave: Wave; wi: number; editable?: boolean; rowH?: number; brush?: PestKind } = $props();

  let frozen = $state<number | null>(null);
  let width = $state(0);
  let lanes = $state<HTMLElement>();
  let root = $state<HTMLElement>();
  let pop = $state<HTMLElement>();
  let popW = $state(0);
  let rootW = $state(0);
  /** Группа, у которой открыта форма. Открыта, только пока она же выбрана. */
  let popId = $state<number | null>(null);
  let anchor = $state({ x: 0, y: 0 });
  const popGroup = $derived(popId !== null && popId === ed.sel ? (wave.groups.find((g) => g.id === popId) ?? null) : null);
  const popLeft = $derived(Math.max(0, Math.min(anchor.x - popW / 2, rootW - popW)));
  const horizon = $derived(frozen ?? horizonOf(wave));
  const tick = $derived(horizon > 60 * STEPS ? 10 * STEPS : 5 * STEPS);
  const ticks = $derived(Array.from({ length: Math.floor(horizon / tick) + 1 }, (_, i) => i * tick));
  const GAPPX = 4;
  const snap = (steps: number) => Math.round(steps / (STEPS / 2)) * (STEPS / 2);

  function laneAt(y: number): Side {
    const r = lanes!.getBoundingClientRect();
    return SIDES[Math.min(3, Math.max(0, Math.floor((y - r.top) / (rowH + GAPPX))))];
  }

  function press(e: PointerEvent, g: Item, mode: 'move' | 'size') {
    if (popId !== g.id) popId = null;
    ed.sel = g.id;
    if (!editable) return;
    e.preventDefault();
    frozen = horizonOf(wave);
    const x0 = e.clientX;
    const at0 = g.at;
    const count0 = g.count;
    const k = horizon / width;
    let began = false;
    const start = () => {
      if (!began) (ed.begin(), (began = true), (popId = null));
    };
    const move = (ev: PointerEvent) => {
      if (mode === 'size') {
        const count = count0 + Math.round(((ev.clientX - x0) * k) / GAP);
        if (count !== g.count) (start(), ed.patch(g.id, { count }, true));
      } else {
        const at = snap(at0 + (ev.clientX - x0) * k);
        const side = laneAt(ev.clientY);
        if (at !== g.at || side !== g.side) (start(), ed.patch(g.id, { at, side }, true));
      }
    };
    const up = () => {
      window.removeEventListener('pointermove', move);
      window.removeEventListener('pointerup', up);
      window.removeEventListener('pointercancel', up);
      frozen = null;
      if (!began && mode === 'move') toggle(g.id);
    };
    window.addEventListener('pointermove', move);
    window.addEventListener('pointerup', up);
    window.addEventListener('pointercancel', up);
  }

  function toggle(id: number) {
    popId = popId === id && ed.sel === id ? null : id;
    ed.sel = id;
    if (popId !== null) settled().then(() => (measure(), (pop?.focus({ preventScroll: true }), pop?.scrollIntoView({ block: 'nearest', behavior: 'smooth' }))));
  }

  /** Место под блоком, от которого открывается форма. */
  function measure() {
    const seg = popId === null ? null : root?.querySelector<HTMLElement>(`[data-group="${popId}"]`);
    if (!seg || !root) return;
    const a = root.getBoundingClientRect();
    const b = seg.getBoundingClientRect();
    anchor = { x: b.left - a.left + b.width / 2, y: b.bottom - a.top };
  }

  $effect(() => {
    const g = popGroup;
    if (!g) return;
    [g.at, g.side, g.count, width, horizon];
    settled().then(measure);
  });

  function outside(e: PointerEvent) {
    const el = e.target as HTMLElement;
    if (popId !== null && !el.closest('.pop, .seg, .track')) popId = null;
  }

  function paint(e: PointerEvent, side: Side) {
    if (!editable || e.target !== e.currentTarget) return;
    if (popId !== null) return void (popId = null);
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
    const id = ed.addGroup(wi, { at: snap(((e.clientX - r.left) / r.width) * horizon), side, kind: brush });
    if (id) (popId = null, toggle(id));
  }
</script>

<svelte:window onpointerdown={outside} onkeydown={(e) => e.key === 'Escape' && (popId = null)} />

<div class="lanes" class:editable bind:this={root} bind:clientWidth={rootW}>
  <div class="rows" bind:this={lanes}>
    {#each SIDES as side (side)}
      <div class="lane" style="height: {rowH}px">
        <span class="side">{$t(SIDE_KEY[side])}</span>
        <div
          class="track"
          role="presentation"
          bind:clientWidth={width}
          style="background-size: {(tick / horizon) * 100}% 100%"
          onpointerdown={(e) => paint(e, side)}
          title={editable ? $t('adminWaveLaneHint') : undefined}
        >
          {#each wave.groups.filter((g) => g.side === side) as g (g.id)}
            <div
              class="seg"
              class:on={ed.sel === g.id}
              role="button"
              tabindex="0"
              data-group={g.id}
              aria-label="{$t(PEST_KEY[g.kind])} ×{g.count}, {sec(g.at)} {$t('adminWaveSecUnit')}{g.speed !== NORMAL_SPEED ? `, ${g.speed}%` : ''}"
              title="{$t(PEST_KEY[g.kind])} ×{g.count} · {sec(g.at)} {$t('adminWaveSecUnit')}{g.speed !== NORMAL_SPEED ? ` · ${g.speed}%` : ''}"
              style="left: {(g.at / horizon) * 100}%; width: max(2.4rem, {(Math.max(0, g.count - 1) * GAP / horizon) * 100}%); background: {COLORS[g.kind]}"
              onpointerdown={(e) => press(e, g, 'move')}
              onkeydown={(e) => (e.key === 'Enter' || e.key === ' ') && (e.preventDefault(), toggle(g.id))}
            >
              <span class="n">{g.count}</span>
              {#if g.speed !== NORMAL_SPEED}<span class="v">{g.speed}%</span>{/if}
              {#if editable}<span class="grip" role="presentation" title={$t('adminWaveGripHint')} onpointerdown={(e) => (e.stopPropagation(), press(e, g, 'size'))}></span>{/if}
            </div>
          {/each}
        </div>
      </div>
    {/each}
  </div>
  <div class="axis">
    {#each ticks as s (s)}<span class:end={s === horizon} style="left: {(s / horizon) * 100}%">{sec(s)}</span>{/each}
  </div>
  <p class="unit">{$t('adminWaveTimeAxis')}</p>

  {#if popGroup}
    <div
      class="pop"
      role="dialog"
      aria-label={$t('adminWaveGroupTitle')}
      tabindex="-1"
      bind:this={pop}
      bind:clientWidth={popW}
      style="left: {popLeft}px; top: {anchor.y + 8}px; --caret: {anchor.x - popLeft}px"
    >
      <GroupPopover {ed} g={popGroup} onclose={() => (popId = null)} />
    </div>
  {/if}
</div>

<style>
  .lanes {
    position: relative;
    display: grid;
    gap: 0.3rem;
    user-select: none;
  }
  .rows {
    display: grid;
    gap: 4px;
  }
  .lane {
    display: grid;
    grid-template-columns: 4.2rem minmax(0, 1fr);
    gap: 0.5rem;
    align-items: stretch;
  }
  .side {
    align-self: center;
    text-align: right;
    font-size: 0.75rem;
    color: #8a6a55;
  }
  .track {
    position: relative;
    background-color: #f6edde;
    background-image: linear-gradient(90deg, #e3d3bd 1px, transparent 1px);
    border-bottom: 1px solid #e3d3bd;
    border-right: 1px solid #e3d3bd;
  }
  .editable .track {
    cursor: copy;
  }
  .seg {
    position: absolute;
    top: 2px;
    bottom: 2px;
    display: flex;
    align-items: center;
    gap: 0.35rem;
    overflow: hidden;
    padding-left: 0.4rem;
    border-radius: 3px;
    color: #fff;
    font-size: 0.75rem;
    font-weight: 600;
    outline-offset: 1px;
  }
  .editable .seg {
    cursor: grab;
  }
  .seg.on {
    outline: 2px solid #34251c;
  }
  .v {
    font-size: 0.62rem;
    font-weight: 500;
    opacity: 0.9;
    white-space: nowrap;
  }
  .grip {
    position: absolute;
    top: 0;
    bottom: 0;
    right: 0;
    width: 0.6rem;
    cursor: ew-resize;
    background: rgb(0 0 0 / 0.22);
    border-radius: 0 3px 3px 0;
  }
  .axis {
    position: relative;
    height: 1.2rem;
    margin-left: 4.7rem;
    font-size: 0.7rem;
    color: #8a6a55;
  }
  .axis span {
    position: absolute;
    transform: translateX(-50%);
  }
  .axis span:first-child {
    transform: none;
  }
  .axis span.end {
    transform: translateX(-100%);
  }
  .pop {
    position: absolute;
    z-index: 20;
    width: min(28rem, 100%);
    padding: 0.8rem 0.9rem;
    background: #fffdf8;
    border: 1px solid #b89b7c;
    box-shadow: 0 10px 28px rgb(52 37 28 / 0.22);
    outline: none;
    user-select: auto;
  }
  .pop::before {
    content: '';
    position: absolute;
    top: -6px;
    left: calc(var(--caret) - 6px);
    width: 10px;
    height: 10px;
    background: #fffdf8;
    border-top: 1px solid #b89b7c;
    border-left: 1px solid #b89b7c;
    transform: rotate(45deg);
  }
  .unit {
    margin-left: 4.7rem;
    font-size: 0.7rem;
    color: #8a6a55;
  }
</style>
