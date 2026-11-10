<script lang="ts">
  /** Вкладка «Дерево улучшений» экрана «Подготовка»: три ветки по четыре
   *  ступени у каждой карты отряда, «Общее усиление». Правила — в движке;
   *  здесь только показ и выбор ступени. Взятие ступени — колбэки. */
  import { t, lang, type TranslationKey } from '$lib/i18n';
  import type { BattleCard } from '$lib/types/api';
  import type { Action, Catalog, DefenceCardLevel, DefenceState, Upgrade } from '$lib/defence/engine';
  import { ACTION_KEY, cardTitle } from './view';

  let {
    game,
    squadCards,
    levelOf,
    catalog,
    busy,
    slot = $bindable(0),
    step = $bindable(null),
    onupgrade,
    onboost,
    onfinish,
    onretake,
  }: {
    game: DefenceState;
    squadCards: BattleCard[];
    levelOf: (cardId: string) => DefenceCardLevel | undefined;
    catalog: Catalog | null;
    busy: boolean;
    /** Чья карта открыта. */
    slot: number;
    /** Выбранная ступень `[ветка, номер]`; без выбора — первая, которую можно взять. */
    step: [number, number] | null;
    onupgrade: (slot: number, branch: number) => Promise<void>;
    onboost: (slot: number) => void;
    onfinish: (slot: number, branch: number, pick: number) => Promise<void>;
    onretake: (slot: number, branch: number) => Promise<void>;
  } = $props();

  /** Дерево карты лежит в состоянии всегда (своё автора или черновик движка). */
  function treeOf(s: number): Upgrade[][] {
    return game.squad[s]?.card.tree ?? [];
  }

  /** Карта с деревом версии 2: эффекты способностей и выбор финала. */
  const v2 = $derived(!!game.squad[slot]?.card.finishes);

  /** С какого уровня обороны открыта ступень — из движка, для нужной версии дерева. */
  const stepLevels = $derived((v2 ? catalog?.stepLevelV2 : null) ?? catalog?.stepLevel ?? []);

  const fxKey = (n: string) => `defenceFx${n[0].toUpperCase()}${n.slice(1)}` as TranslationKey;

  /** Ступень, как её видит игрок: на четвёртой ступени дерева версии 2 это
   *  взятый финал, а пока не взят — первый из двух. */
  function shownUp(s: number, b: number, k: number, up: Upgrade): Upgrade {
    const f = game.squad[s];
    const fin = f.card.finishes;
    if (fin && k === 3 && f.finish?.[b]) return fin[b][f.finish[b] - 1] ?? up;
    return up;
  }

  const retakePrice = $derived((catalog?.retake ?? 10) + (catalog?.retakeStep ?? 5) * (game.retakes ?? 0));

  type StepState = 'done' | 'next' | 'after' | 'closed';
  function stepState(s: number, b: number, k: number): StepState {
    const f = game.squad[s];
    if (k < f.taken[b]) return 'done';
    if (f.card.level < (stepLevels[k] ?? 1)) return 'closed';
    return k === f.taken[b] ? 'next' : 'after';
  }

  function upgradeLine(u: Upgrade, actions: Action[]): string {
    switch (u.kind) {
      case 'hit':
        return $t('defenceUpHit');
      case 'health':
        return $t('defenceUpHealth');
      case 'armor':
        return $t('defenceUpArmor');
      case 'reach':
        return $t('defenceUpReach');
      case 'speed':
        return $t('defenceUpSpeed');
      case 'stillGuard':
        return $t('defenceUpStillGuard');
      case 'faster':
        return $t('defenceUpFaster').replace('{action}', $t(ACTION_KEY[actions[u.slot] ?? 'shot']));
      case 'stronger':
        return $t('defenceUpStronger').replace('{action}', $t(ACTION_KEY[actions[u.slot] ?? 'shot']));
      case 'fx':
        return $t(`${fxKey(u.slot)}Text` as TranslationKey);
      case 'vs':
        return $t('defenceUpVs');
    }
  }

  const isAbility = (u: Upgrade): u is { kind: 'faster' | 'stronger'; slot: number } =>
    u.kind === 'faster' || u.kind === 'stronger';

  /** Ветка названа способностью, которую она усиливает, если такая в ней есть. */
  function branchName(up: Upgrade[], actions: Action[]) {
    const s = up.find(isAbility);
    return s && actions[s.slot] ? $t(ACTION_KEY[actions[s.slot]]) : '';
  }

  const shown = $derived.by((): [number, number] | null => {
    if (!game.squad[slot]) return null;
    if (step) return step;
    const f = game.squad[slot];
    // Ветка, в которой все четыре ступени взяты, брать больше нечего: её «следующей» нет.
    for (let b = 0; b < 3; b++) if (f.taken[b] < 4 && stepState(slot, b, f.taken[b]) === 'next') return [b, f.taken[b]];
    return [0, Math.min(f.taken[0], 3)];
  });

  const SHORT_KEY = {
    hit: 'defenceUpShortHit',
    health: 'defenceUpShortHealth',
    armor: 'defenceUpShortArmor',
    reach: 'defenceUpShortReach',
    speed: 'defenceUpShortSpeed',
    stillGuard: 'defenceUpShortStillGuard',
  } as const;

  /** Подпись под печатью: ветка уже названа способностью, поэтому для неё
   *  хватает числа; ступень про другую способность пишется целиком. */
  function shortLine(u: Upgrade, branch: Upgrade[], actions: Action[]): string {
    if (u.kind === 'fx') return $t(fxKey(u.slot));
    if (u.kind === 'vs') return $t('defenceUpShortVs');
    if (u.kind !== 'faster' && u.kind !== 'stronger') return $t(SHORT_KEY[u.kind]);
    const own = branch.find(isAbility);
    if (own && own.slot !== u.slot) return upgradeLine(u, actions);
    return $t(u.kind === 'faster' ? 'defenceUpShortFaster' : 'defenceUpShortStronger');
  }

  /** Опыт, с которого начинается уровень `l`: то же, что `tree::xp_for`. */
  function xpFor(l: number) {
    return 30 * (l - 1) * l;
  }

  const roman = ['I', 'II', 'III', 'IV'];
  /** Край сургучной печати: круг с четырнадцатью волнами. */
  const SEAL_PATH =
    Array.from({ length: 65 }, (_, i) => {
      const a = (i / 64) * Math.PI * 2;
      const r = 19.5 + 1.6 * Math.cos(a * 14);
      return `${i ? 'L' : 'M'}${(22 + r * Math.cos(a)).toFixed(1)} ${(22 + r * Math.sin(a)).toFixed(1)}`;
    }).join('') + 'Z';
</script>

<p class="hint">{$t('defenceTreeText')}</p>
<div class="squadtabs" role="tablist">
  {#each game.squad as f, s (s)}
    <button type="button" role="tab" class="squadtab" class:on={slot === s} aria-selected={slot === s} onclick={() => { slot = s; step = null; }}>
      {#if squadCards[s]?.artUrl}<img src={squadCards[s].artUrl} alt="" />{/if}
      <span><b>{cardTitle(squadCards[s], $lang)}</b><small>{$t('defenceLevel').replace('{n}', String(f.card.level))}</small></span>
      {#if f.points > 0}<em class="pts" title={$t('defencePoints').replace('{n}', String(f.points))}>{f.points}</em>{/if}
    </button>
  {/each}
</div>
{#if game.squad[slot] && shown}
  {@const f = game.squad[slot]}
  {@const tree = treeOf(slot)}
  {@const [sb, sk] = shown}
  {@const sel = stepState(slot, sb, sk)}
  {@const lv = squadCards[slot] ? levelOf(squadCards[slot].id) : undefined}
  <div class="seals" class:nopoints={f.points === 0}>
    <div class="seals-face">
      {#if squadCards[slot]?.artUrl}<img src={squadCards[slot].artUrl} alt="" />{/if}
    </div>
    <div class="seals-fork" aria-hidden="true"></div>
    <div class="seals-level">
      <b>{$t('defenceLevel').replace('{n}', String(f.card.level))}</b>
      {#if lv?.nextXp != null}
        <small>{$t('defenceXpToNext').replace('{n}', String(lv.level + 1)).replace('{xp}', String(lv.nextXp - lv.xp))}</small>
        <span class="xpbar" title={$t('defenceLevelXp').replace('{xp}', String(lv.xp)).replace('{next}', String(lv.nextXp))}><span style:width="{Math.min(100, Math.max(0, ((lv.xp - xpFor(lv.level)) / (lv.nextXp - xpFor(lv.level))) * 100))}%"></span></span>
      {:else if lv}
        <small>{$t('defenceLevelMax')}</small>
      {:else}
        <small>{$t('defenceNoXpGuest')}</small>
      {/if}
    </div>
    {#each stepLevels as need, k (k)}
      <div class="seals-head" class:closed={f.card.level < need} style:grid-column={k + 4}>
        {$t('defenceStepClosed').replace('{n}', String(need))}
        {#if f.card.level < need}<small>{$t('defenceStepLevelsLeft').replace('{n}', String(need - f.card.level))}</small>{/if}
      </div>
    {/each}
    {#each tree as branch, b (b)}
      <span class="seals-name" class:lit={f.taken[b] > 0} style:grid-row={b + 2}><span>{branchName(branch, f.actions)}</span></span>
      {#each branch as up0, k (k)}
        {@const up = shownUp(slot, b, k, up0)}
        {@const s = stepState(slot, b, k)}
        <button
          type="button"
          class="step {s}"
          class:lit={k < f.taken[b]}
          class:picked={sb === b && sk === k}
          style:grid-row={b + 2}
          style:grid-column={k + 4}
          aria-label="{branchName(branch, f.actions)} · {$t('defenceStepN').replace('{n}', String(k + 1))}: {upgradeLine(up, f.actions)}"
          onclick={(e) => { step = [b, k]; e.currentTarget.scrollIntoView({ block: 'nearest', behavior: 'smooth' }); }}
        >
          <span class="seal">
            <svg viewBox="0 0 44 44" aria-hidden="true"><path d={SEAL_PATH} /></svg>
            <i>{roman[k]}</i>
          </span>
          <small>{shortLine(up, branch, f.actions)}</small>
          {#if s === 'next' && f.points > 0}<em class="cantake">{$t('defenceStepCanTake')}</em>{/if}
        </button>
        {#if s === 'next' && f.points > 0 && sb === b && sk === k && v2 && k === 3 && f.card.finishes}
          <div class="takepop two" style:grid-row={b + 2} style:grid-column={k + 4}>
            {#each f.card.finishes[b] as opt, pick (pick)}
              <button
                type="button"
                class="take"
                disabled={busy}
                title={upgradeLine(opt, f.actions)}
                onclick={async () => { await onfinish(slot, b, pick); step = null; }}
              >
                <span>{shortLine(opt, branch, f.actions)}</span>
                <b>1</b>
              </button>
            {/each}
          </div>
        {:else if s === 'next' && f.points > 0 && sb === b && sk === k}
          <div class="takepop" style:grid-row={b + 2} style:grid-column={k + 4}>
            <button
              type="button"
              class="take"
              disabled={busy}
              title={$t('defencePoints').replace('{n}', String(f.points))}
              onclick={async () => { await onupgrade(slot, b); step = null; }}
            >
              <span>{$t('defenceStepTake')}</span>
              <b>1</b>
            </button>
          </div>
        {/if}
      {/each}
    {/each}
  </div>
  {@const boosts = f.boosts ?? 0}
  <div class="boostrow">
    <p class="pointsline">{$t('defencePointsLeft').replace('{n}', String(f.points))}</p>
    <div class="boost">
      <div>
        <p>{$t('defenceBoost').replace('{p}', String(catalog?.boostPercent ?? 3))}</p>
        <small>{$t('defenceBoostTaken').replace('{n}', String(boosts)).replace('{max}', String(catalog?.boostMax ?? 5))}</small>
      </div>
      {#if boosts < (catalog?.boostMax ?? 5)}
        <button type="button" class="buy" disabled={busy || f.points === 0} onclick={() => onboost(slot)}>{$t('defenceBoostTake')}</button>
      {/if}
    </div>
  </div>
  <div class="stepcard">
    <div>
      {#if v2 && sk === 3 && !f.finish?.[sb] && f.card.finishes}
        <p><b>{$t('defenceFinishChoose')}</b></p>
        {#each f.card.finishes[sb] as opt, i (i)}
          <p>{shortLine(opt, tree[sb], f.actions)}: {upgradeLine(opt, f.actions)}</p>
        {/each}
      {:else}
        <p>{upgradeLine(shownUp(slot, sb, sk, tree[sb][sk]), f.actions)}</p>
      {/if}
      <small>
        {branchName(tree[sb], f.actions)}{branchName(tree[sb], f.actions) ? ' · ' : ''}{$t('defenceStepN').replace('{n}', String(sk + 1))} ·
        {#if sel === 'done'}{$t('defenceStepTaken')}{:else if sel === 'closed'}{$t('defenceStepClosedWhy').replace('{need}', String(stepLevels[sk])).replace('{n}', String(f.card.level))} {lv ? $t('defenceXpHow') : $t('defenceNoXpGuest')}{:else if sel === 'after'}{$t('defenceStepAfter')}{:else if f.points === 0}{$t('defenceStepNoPoints')}{:else}{$t('defencePoints').replace('{n}', String(f.points))}{/if}
      </small>
    </div>
    {#if sel === 'done' && sk === f.taken[sb] - 1}
      <button
        type="button"
        class="buy"
        disabled={busy || f.retaken || game.dust < retakePrice}
        onclick={async () => { await onretake(slot, sb); step = null; }}
      >{$t('defenceRetake').replace('{n}', String(retakePrice))}</button>
      {#if f.retaken}<small>{$t('defenceRetakeUsed')}</small>{:else if game.dust < retakePrice}<small>{$t('defenceRetakeNoDust')}</small>{/if}
    {/if}
  </div>
{/if}

<style>
.squadtabs {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    margin: 0.6rem 0 0.8rem;
    border: 1px solid #d8c6b1;
    border-radius: 0.8rem;
    background: rgba(255, 252, 246, 0.75);
  }
.squadtab {
    position: relative;
    display: flex;
    align-items: center;
    gap: 0.5rem;
    min-width: 0;
    padding: 0.5rem 0.7rem;
    border: 0;
    border-radius: 0;
    background: none;
    color: #34251c;
    text-align: left;
    cursor: pointer;
  }
.squadtab + .squadtab {
    border-left: 1px solid #d8c6b1;
  }
.squadtab:first-child {
    border-radius: 0.75rem 0 0 0.75rem;
  }
.squadtab:last-child {
    border-radius: 0 0.75rem 0.75rem 0;
  }
.squadtab.on {
    box-shadow: inset 0 -3px 0 #c65f3c;
    background: #fff3e4;
  }
.squadtab img {
    width: 2.2rem;
    height: 2.2rem;
    flex: none;
    object-fit: cover;
    border-radius: 4px;
    border: 1px solid #d8c6b1;
  }
.squadtab span {
    min-width: 0;
  }
.squadtab b {
    display: block;
    overflow: hidden;
    font-family: Georgia, 'Fraunces', serif;
    font-size: 0.85rem;
    font-weight: 500;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
.squadtab small {
    font-size: 0.7rem;
    color: #6f3b24;
  }
.squadtab .pts {
    position: absolute;
    top: 0.4rem;
    right: 0.5rem;
    min-width: 1.2rem;
    padding: 0.05rem 0.35rem;
    border-radius: 1rem;
    background: #c65f3c;
    color: #fff;
    font-style: normal;
    font-size: 0.72rem;
    text-align: center;
  }
.seals {
    --row: 5.6rem;
    --wire: 1.75rem;
    display: grid;
    grid-template-columns: 4.2rem 0.9rem minmax(4.5rem, 8rem) repeat(4, minmax(0, 1fr));
    grid-template-rows: auto repeat(3, var(--row));
    padding: 0.5rem 0.8rem 0.2rem;
    border: 3px double #6f3b24;
    background: #fbf5ec;
  }
.seals-level {
    grid-column: 1 / 4;
    grid-row: 1;
    align-self: end;
    padding: 0 0.6rem 0.3rem 0;
  }
.seals-level b {
    display: block;
    font-family: Georgia, 'Fraunces', serif;
    font-size: 1rem;
    font-weight: 500;
    color: #34251c;
  }
.seals-level small {
    display: block;
    font-size: 0.72rem;
    color: #6f3b24;
  }
.xpbar {
    display: block;
    height: 0.35rem;
    margin-top: 0.25rem;
    border: 1px solid #d8c6b1;
    border-radius: 1rem;
    background: #f1e6d8;
    overflow: hidden;
  }
.xpbar span {
    display: block;
    height: 100%;
    background: #c65f3c;
  }
.seals-head small {
    display: block;
    font-size: 0.62rem;
  }
.step .cantake {
    font-style: normal;
    font-size: 0.62rem;
    color: #c65f3c;
  }
.seals-face {
    grid-column: 1;
    grid-row: 3;
    align-self: start;
    margin-top: calc(var(--wire) - 2.4rem);
    width: 3.6rem;
    aspect-ratio: 3 / 4;
    border: 2px solid #6f3b24;
    outline: 1px solid #d8c6b1;
    outline-offset: 2px;
    border-radius: 4px;
    background: #efe2cf;
    overflow: hidden;
  }
.seals-face img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
.seals-fork {
    position: relative;
    grid-column: 2;
    grid-row: 2 / 5;
  }
.seals-fork::before {
    content: '';
    position: absolute;
    left: 50%;
    top: calc(var(--wire) - 1px);
    height: calc(2 * var(--row) + 2px);
    border-left: 2px solid #b9a58f;
  }
.seals-fork::after {
    content: '';
    position: absolute;
    left: -0.4rem;
    right: 50%;
    top: calc(var(--row) + var(--wire) - 1px);
    border-top: 2px solid #b9a58f;
  }
.seals-head {
    grid-row: 1;
    padding-bottom: 0.25rem;
    border-bottom: 1px solid #d8c6b1;
    font-size: 0.7rem;
    text-align: center;
    color: #6f3b24;
  }
.seals-head.closed {
    color: #b9a58f;
  }
.seals-name {
    position: relative;
    grid-column: 3;
    align-self: start;
    display: flex;
    margin-top: calc(var(--wire) - 0.6rem);
    margin-left: -0.45rem;
  }
.seals-name::before {
    content: '';
    position: absolute;
    left: 0;
    right: 0;
    top: calc(0.6rem - 1px);
    border-top: 2px solid #b9a58f;
  }
.seals-name.lit::before {
    border-top: 3px solid #b4492b;
  }
.seals-name span {
    position: relative;
    margin-left: 0.85rem;
    padding: 0 0.35rem;
    background: #fbf5ec;
    font-family: Georgia, 'Fraunces', serif;
    font-size: 0.8rem;
    line-height: 1.2rem;
    color: #6f3b24;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
.step {
    position: relative;
    scroll-margin-bottom: 7.5rem;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 0.15rem;
    padding: calc(var(--wire) - 1.35rem) 0.15rem 0.2rem;
    border: 0;
    border-radius: 6px;
    background: none;
    color: #34251c;
    cursor: pointer;
  }
.step::before {
    content: '';
    position: absolute;
    top: calc(var(--wire) - 1px);
    left: 0;
    right: calc(50% + 1.3rem);
    border-top: 2px solid #d8c6b1;
  }
.takepop {
    position: relative;
    z-index: 6;
    align-self: start;
    justify-self: center;
    width: 0;
    pointer-events: none;
  }
.take {
    position: absolute;
    top: calc(var(--wire) + 1.6rem);
    left: 0;
    transform: translateX(-50%);
    display: inline-flex;
    align-items: center;
    gap: 0.45rem;
    padding: 0.4rem 0.4rem 0.4rem 0.7rem;
    border: 0;
    border-radius: 999px;
    background: linear-gradient(135deg, #8a4a2c, #c65f3c);
    color: #fff8ee;
    font: inherit;
    font-size: 0.85rem;
    letter-spacing: 0.02em;
    white-space: nowrap;
    cursor: pointer;
    pointer-events: auto;
    box-shadow:
      0 8px 20px rgba(111, 59, 36, 0.38),
      0 1px 0 rgba(255, 255, 255, 0.35) inset;
    animation: take-in 0.22s cubic-bezier(0.2, 0.9, 0.3, 1.2);
    transition: filter 0.15s, transform 0.15s;
  }
.take::before {
    content: '';
    position: absolute;
    top: -0.3rem;
    left: 50%;
    width: 0.6rem;
    height: 0.6rem;
    background: #8a4a2c;
    transform: translateX(-50%) rotate(45deg);
    border-radius: 2px;
  }
.take:hover:not(:disabled) {
    filter: brightness(1.1);
    transform: translateX(-50%) translateY(-1px);
  }
.take:active:not(:disabled) {
    transform: translateX(-50%) scale(0.97);
  }
.take:disabled {
    opacity: 0.5;
    cursor: default;
  }
.take:focus-visible {
    outline: 2px solid #fff8ee;
    outline-offset: 2px;
  }
.take b {
    display: grid;
    place-items: center;
    width: 1.35rem;
    height: 1.35rem;
    border-radius: 50%;
    background: rgba(255, 248, 238, 0.22);
    font-weight: 500;
    font-size: 0.78rem;
  }
@media (prefers-reduced-motion: reduce) {
  .take {
        animation: none;
      }
}
.step.lit::before {
    border-top: 3px solid #b4492b;
  }
.step.closed::before {
    border-top: 2px dashed #e0d1bf;
  }
.step.picked {
    background: #f1e4d2;
  }
.seal {
    position: relative;
    display: grid;
    place-items: center;
    width: 2.7rem;
    height: 2.7rem;
  }
.seal svg {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
  }
.seal i {
    position: relative;
    font-family: Georgia, 'Fraunces', serif;
    font-style: normal;
    font-size: 0.85rem;
  }
.step path {
    stroke-width: 1.3;
  }
.step small {
    font-size: 0.68rem;
    line-height: 1.2;
    text-align: center;
  }
.step.done path {
    fill: #b4492b;
    stroke: #7a2e18;
  }
.step.done i {
    color: #fff3e8;
  }
.step.next path {
    fill: #fffaf2;
    stroke: #c65f3c;
    stroke-width: 2.2;
  }
.step.next i {
    color: #c65f3c;
  }
.seals:not(.nopoints) .step.next .seal {
    animation: step-ready 1.8s ease-in-out infinite;
  }
.step.after path {
    fill: #f1e6d8;
    stroke: #d8c6b1;
  }
.step.after i {
    color: #6f3b24;
  }
.step.closed path {
    fill: #f4ece1;
    stroke: #e0d1bf;
  }
.step.closed i,
  .step.closed small {
    color: #bfab94;
  }
@media (prefers-reduced-motion: reduce) {
  .seals:not(.nopoints) .step.next .seal {
        animation: none;
      }
}
.boostrow {
    margin-top: 0.8rem;
  }
.pointsline {
    margin: 0 0 0.4rem;
    font-size: 0.85rem;
    color: #6f3b24;
  }
.boost {
    display: flex;
    align-items: center;
    gap: 0.8rem;
    padding: 0.55rem 0.8rem;
    border: 1px dashed #d8c6b1;
    border-radius: 6px;
  }
.boost p {
    margin: 0;
    font-size: 0.9rem;
  }
.boost small {
    font-size: 0.75rem;
    color: #6f3b24;
  }
.boost .buy {
    margin: 0 0 0 auto;
  }
.stepcard {
    display: flex;
    align-items: center;
    gap: 0.8rem;
    margin-top: 0.8rem;
    padding: 0.55rem 0.8rem;
    border: 1px solid #d8c6b1;
    border-radius: 6px;
    background: #fffaf2;
  }
.stepcard p {
    margin: 0;
    font-size: 0.9rem;
  }
.stepcard small {
    font-size: 0.75rem;
    color: #6f3b24;
  }
@media (max-width: 30rem) {
  .squadtab img {
        display: none;
      }
  .seals {
        grid-template-columns: 0 0 minmax(3.2rem, 4.5rem) repeat(4, minmax(0, 1fr));
        padding-inline: 0.3rem;
      }
  .seals-face,
    .seals-fork {
        display: none;
      }
  .seals-level b {
        font-size: 0.8rem;
      }
  .seals-name span {
        margin-left: 0.45rem;
        font-size: 0.68rem;
      }
  .step small {
        font-size: 0.6rem;
      }
  .seals-head {
        font-size: 0.6rem;
        line-height: 1.2;
      }
}
@keyframes take-in {
    from {
      opacity: 0;
      transform: translateX(-50%) translateY(-6px) scale(0.9);
    }
  }
@keyframes step-ready {
    50% {
      transform: scale(1.08);
    }
  }
/* Два финала: кнопки друг под другом (обычная кнопка одна и висит под печатью). */
.takepop.two .take:nth-child(2) {
    top: calc(var(--wire) + 1.6rem + 2.6rem);
  }
.takepop.two .take:nth-child(2)::before {
    display: none;
  }
</style>
