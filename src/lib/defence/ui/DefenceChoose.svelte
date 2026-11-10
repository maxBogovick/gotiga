<script lang="ts">
  /** Экран выбора: работа, отряд, правила, «Начать». Ничего не запускает сам:
   *  выбор уходит в страницу через `bind:` и колбэки. */
  import { t, lang } from '$lib/i18n';
  import type { TranslationKey } from '$lib/i18n';
  import { workName } from '$lib/workText';
  import BattleCardFace from '$lib/components/BattleCard.svelte';
  import BattleModes from '$lib/components/BattleModes.svelte';
  import type { BattleCard, BattleFrame, FigurineListItem } from '$lib/types/api';
  import { CONDITIONS, type Condition, type DefenceCardLevel, type DefenceHome, type DefenceWork, type Material } from '$lib/defence/engine';
  import { MATERIAL_KEY, PEST_KEY, PEST_TEXT_KEY, cardTitle } from './view';

  let {
    home,
    loading,
    fault,
    guest,
    works,
    chosen,
    guestCards,
    ownCards,
    frames,
    picked,
    squadSize,
    onsize,
    busy,
    runOpen,
    loginHref,
    levelOf,
    workId = $bindable(null),
    hard = $bindable(false),
    endless = $bindable(false),
    condition = $bindable(''),
    ontoggle,
    onstart,
    onresume,
  }: {
    home: DefenceHome | null;
    loading: boolean;
    fault: string | null;
    guest: boolean;
    works: { w: DefenceWork; item: FigurineListItem }[];
    chosen: { w: DefenceWork; item: FigurineListItem } | null;
    guestCards: BattleCard[];
    ownCards: BattleCard[];
    frames: BattleFrame[];
    /** Номера выбранных карт: первая — герой. */
    picked: string[];
    squadSize: number;
    onsize: (n: number) => void;
    busy: boolean;
    runOpen: boolean;
    loginHref: string;
    levelOf: (cardId: string) => DefenceCardLevel | undefined;
    workId: string | null;
    hard: boolean;
    endless: boolean;
    condition: Condition | '';
    ontoggle: (cardId: string) => void;
    onstart: () => void;
    onresume: () => void;
  } = $props();

  const openRun = $derived(home?.current?.status === 'active' ? home.current : null);

  const workTitle = $derived(chosen ? workName(chosen.item, $lang) : '');
  const openWorkName = $derived.by(() => {
    const w = works.find((x) => x.w.figurineId === openRun?.figurineId);
    return w ? workName(w.item, $lang) : '';
  });
  /** Названия карт отряда по порядку выбора: первая — герой. */
  const squadNames = $derived(
    (guest ? guestCards.slice(0, squadSize) : picked.map((id) => ownCards.find((c) => c.id === id)).filter((c): c is BattleCard => !!c)).map((c) => cardTitle(c, $lang)),
  );

  /** Опасные этой работе: у кого урон по её материалу выше обычного
   *  (`PestKind::against`). */
  const DANGER: Record<Material, TranslationKey[]> = {
    cloth: ['defenceDangerMothCloth', 'defenceDangerDampCloth', 'defenceDangerSunbeamCloth'],
    wood: ['defenceDangerMouseWood', 'defenceDangerDampWood'],
    ceramic: ['defenceDangerCatCeramic'],
    metal: ['defenceDangerDampMetal'],
    resin: ['defenceDangerSunbeamResin'],
  };
</script>

<main class="choose defence">
  <div class="door">
    <a class="back" href="/battles/etude">‹ {$t('battlesRoomEtude')}</a>
    {#if home?.enabled}<BattleModes current="defence" {runOpen} defenceOpen={true} base="/battles/etude" />{/if}
  </div>
  <h1>{$t('defenceTitle')}</h1>
  <p class="lead">{$t('defenceLead')}</p>

  {#if openRun}
    <section class="openrun" aria-label={$t('defenceResume')}>
      <p>{$t('defenceOpenRun').replace('{work}', openWorkName).replace('{n}', String(openRun.state.wave + 1))}</p>
      <button type="button" class="primary" disabled={busy} onclick={onresume}>{$t('defenceResume')}</button>
    </section>
  {/if}

  {#if loading}
    <p class="quiet">{$t('defenceLoading')}</p>
  {:else if fault}
    <p class="fault" role="alert">{fault}</p>
  {:else if home && !home.enabled}
    <p class="quiet">{$t('defenceOff')}</p>
  {:else if !works.length}
    <p class="quiet">{$t('defenceNoWork')}</p>
  {:else}
    {#if guest}
      <p class="note">
        {$t('defenceTrialNote').replace('{n}', String(home?.guestWaves ?? 3))}
        <a href={loginHref}>{$t('defenceSignIn')}</a>
      </p>
    {/if}

    <div class="cols">
      <section class="works-col" aria-labelledby="works-h">
        <h2 id="works-h">{$t('defenceWorksHeading')}</h2>
        <ul class="works">
          {#each works as x (x.w.figurineId)}
            {@const on = chosen?.w.figurineId === x.w.figurineId}
            <li>
              <button
                type="button"
                class="workpick"
                class:on
                aria-pressed={on}
                onclick={() => {
                  workId = x.w.figurineId;
                  if (!x.w.won) {
                    hard = false;
                    endless = false;
                  }
                }}
              >
                {#if x.item.faceImageUrl}<img src={x.item.faceImageUrl} alt="" width="96" height="96" />{/if}
                <span class="wtext">
                  <span class="wname">{workName(x.item, $lang)}</span>
                  <span class="wmeta">{$t(MATERIAL_KEY[x.w.material])} · {$t('defenceWorkHealth')} {x.w.health}</span>
                  {#if x.w.wonHard}
                    <span class="won">{$t('defenceWorkDefendedHard')}</span>
                  {:else if x.w.won}
                    <span class="won">{$t('defenceWorkDefended')}</span>
                  {/if}
                </span>
              </button>
            </li>
          {/each}
        </ul>
        {#if chosen}
          <div class="workinfo">
            <dl>
              <div><dt>{$t('defenceMaterial')}</dt><dd>{$t(MATERIAL_KEY[chosen.w.material])}</dd></div>
              <div><dt>{$t('defenceWorkHealth')}</dt><dd>{chosen.w.health}</dd></div>
              <div><dt>{$t('defenceWorkArmor')}</dt><dd>{chosen.w.armor}</dd></div>
            </dl>
            {#if DANGER[chosen.w.material].length}
              <p class="danger"><strong>{$t('defenceDanger')}:</strong> {DANGER[chosen.w.material].map((k) => $t(k)).join('; ')}</p>
            {/if}
            {#if !guest}
              <label class="hard" class:closed={!chosen.w.won}>
                <input type="checkbox" bind:checked={hard} disabled={!chosen.w.won} />
                <span><strong>{$t('defenceHard')}</strong> — {$t('defenceHardText')}</span>
              </label>
              <label class="hard" class:closed={!chosen.w.won}>
                <input type="checkbox" bind:checked={endless} disabled={!chosen.w.won} />
                <span><strong>{$t('defenceEndless')}</strong> — {$t('defenceEndlessText')}</span>
              </label>
              {#if chosen.w.bestEndless}<p class="danger">{$t('defenceEndlessBest').replace('{n}', String(chosen.w.bestEndless))}</p>{/if}
              <label class="cond">
                <span><strong>{$t('defenceCondition')}</strong></span>
                <select bind:value={condition}>
                  <option value="">{$t('defenceConditionNone')}</option>
                  {#each CONDITIONS as c (c)}<option value={c}>{$t(`defenceCond${c[0].toUpperCase()}${c.slice(1)}` as TranslationKey)}</option>{/each}
                </select>
                {#if condition}<small>{$t(`defenceCond${condition[0].toUpperCase()}${condition.slice(1)}Text` as TranslationKey)}</small>{/if}
              </label>
            {/if}
          </div>
        {/if}
      </section>

      <section class="squad" aria-labelledby="squad-h">
        <h2 id="squad-h">{$t('defenceSquadHeading')}</h2>
        <div class="size" role="group" aria-label={$t('defenceSquadSize')}>
          <span class="size-label">{$t('defenceSquadSize')}</span>
          {#each [1, 2, 3] as n (n)}
            <button type="button" class="size-btn" class:on={squadSize === n} aria-pressed={squadSize === n} onclick={() => onsize(n)}>{n}</button>
          {/each}
        </div>
        {#if guest}
          <p class="note">{$t('defenceGuestSquad')}</p>
          <ul class="grid">
            {#each guestCards as c, i (c.id)}
              <li class="pick on">
                <span class="face"><BattleCardFace card={c} {frames} owned={true} uniform transition={false} interactive={false} /></span>
                <span class="name">{cardTitle(c, $lang)}</span>
                <span class="role">{i === 0 ? $t('defenceHero') : $t('defenceHelper')}</span>
              </li>
            {/each}
          </ul>
        {:else}
          <p class="note">{$t('defenceSquadText').replace('{n}', String(squadSize))}</p>
          {#if ownCards.length < squadSize}
            <p class="note">{$t('defenceSquadLoan').replace('{n}', String(squadSize))}</p>
          {/if}
          {#if ownCards.length}
            <ul class="grid">
              {#each ownCards as c (c.id)}
                {@const at = picked.indexOf(c.id)}
                {@const lv = levelOf(c.id)}
                <li>
                  <button
                    type="button"
                    class="pick"
                    class:on={at >= 0}
                    aria-pressed={at >= 0}
                    disabled={at < 0 && picked.length >= squadSize}
                    onclick={() => ontoggle(c.id)}
                  >
                    <span class="face"><BattleCardFace card={c} {frames} owned={true} uniform transition={false} interactive={false} /></span>
                    <span class="name">{cardTitle(c, $lang)}</span>
                    <span class="level">
                      {$t('defenceLevel').replace('{n}', String(lv?.level ?? 1))}
                      {#if lv?.nextXp != null}
                        · {$t('defenceLevelXp').replace('{xp}', String(lv.xp)).replace('{next}', String(lv.nextXp))}
                      {:else if lv}
                        · {$t('defenceLevelMax')}
                      {/if}
                    </span>
                    {#if at >= 0}
                      <span class="role">{at === 0 ? $t('defenceHero') : $t('defenceHelper')}</span>
                    {/if}
                  </button>
                </li>
              {/each}
            </ul>
          {/if}
        {/if}
      </section>

      <aside class="summary" aria-labelledby="sum-h">
        <h2 id="sum-h">{$t('defenceRunHeading')}</h2>
        <dl>
          <div><dt>{$t('defenceWorksHeading')}</dt><dd>{workTitle}</dd></div>
          <div><dt>{$t('defenceHero')}</dt><dd>{squadNames[0] ?? '—'}</dd></div>
          <div><dt>{$t('defenceHelper')}</dt><dd>{squadNames.slice(1).join(', ') || '—'}</dd></div>
        </dl>
        {#if !guest}
          <p class="count">{$t('defencePicked').replace('{n}', String(picked.length)).replace('{total}', String(squadSize))}</p>
        {/if}
        <button type="button" class="primary" disabled={busy || !chosen} onclick={onstart}>{openRun ? $t('defenceStartNew') : $t('defenceStart')}</button>
        {#if openRun}<p class="note">{$t('defenceStartNewNote')}</p>{/if}
      </aside>
    </div>

    <details class="more">
      <summary>{$t('defencePestsHeading')}</summary>
      <ul>
        {#each ['mouse', 'moth', 'damp', 'sunbeam', 'cat'] as const as kind (kind)}
          <li><strong>{$t(PEST_KEY[kind])}</strong> — {$t(PEST_TEXT_KEY[kind])}</li>
        {/each}
      </ul>
    </details>

    <details class="more">
      <summary>{$t('defenceKeysHeading')}</summary>
      <ul>
        <li>{$t('defenceKeyMove')}</li>
        {#if squadSize > 1 || guest}<li>{$t('defenceKeySwitch')}</li>{/if}
        <li>{$t('defenceKeyActions')}</li>
        <li>{$t('defenceKeyPause')}</li>
      </ul>
      <p>{$t('defenceStandingNote')}</p>
      <p>{$t('defenceBetweenNote')}</p>
    </details>
  {/if}
</main>

<style>
.choose {
    max-width: 72rem;
    margin: 0 auto;
    padding: 1.5rem 1rem 4rem;
    color: #34251c;
  }
.door {
    display: flex;
    flex-wrap: wrap;
    gap: 0.6rem;
    align-items: center;
  }
.back {
    color: #6f3b24;
    font: inherit;
    font-size: 0.9rem;
    background: none;
    border: 0;
    padding: 0;
    cursor: pointer;
    text-decoration: underline;
    text-underline-offset: 3px;
  }
h1 {
    font-family: Georgia, 'Fraunces', serif;
    font-size: 2rem;
    margin: 0.6rem 0 0.4rem;
  }
.lead {
    max-width: 48rem;
    font-size: 1rem;
    line-height: 1.5;
    margin: 0 0 0.6rem;
  }
.note,
  .quiet {
    color: #6f3b24;
    font-size: 0.9rem;
    margin: 0.3rem 0;
  }
.note a {
    color: #c65f3c;
  }
.openrun {
    margin: 1rem 0;
    padding: 0.7rem 1rem;
    background: #fffaf2;
    border: 2px solid #c65f3c;
    display: flex;
    flex-wrap: wrap;
    gap: 0.8rem;
    align-items: center;
    justify-content: space-between;
  }
.openrun p {
    margin: 0;
    flex: 1 1 18rem;
  }
.fault {
    color: #b0392b;
  }
h2 {
  font-family: Georgia, 'Fraunces', serif;
  font-size: 1.1rem;
  margin: 0 0 0.5rem;
}
.cols {
    display: grid;
    gap: 1.2rem;
    margin-top: 1rem;
    grid-template-columns: minmax(0, 1fr);
    grid-template-areas: 'squad' 'works' 'sum';
    align-items: start;
  }
.works-col { grid-area: works; }
.squad { grid-area: squad; }
.summary { grid-area: sum; }
@media (min-width: 60rem) {
  .cols {
    grid-template-columns: 15rem minmax(0, 1fr) 16rem;
    grid-template-areas: 'works squad sum';
  }
  .summary {
    position: sticky;
    top: 1rem;
  }
}
.works {
    list-style: none;
    padding: 0;
    margin: 0;
    display: grid;
    gap: 0.5rem;
  }
.workpick {
    display: flex;
    align-items: center;
    gap: 0.6rem;
    width: 100%;
    padding: 0.5rem;
    background: #fffaf2;
    border: 2px solid #d8c6b1;
    font: inherit;
    color: inherit;
    cursor: pointer;
    text-align: left;
  }
.workpick.on {
    border-color: #c65f3c;
  }
.workpick img {
    width: 3.2rem;
    height: 3.2rem;
    object-fit: cover;
    flex: none;
  }
.wtext {
    display: grid;
    gap: 0.1rem;
    min-width: 0;
  }
.wname {
    font-family: Georgia, 'Fraunces', serif;
  }
.wmeta,
  .won,
  .level {
    font-size: 0.75rem;
    color: #6f3b24;
  }
.won {
    color: #5f8a3a;
  }
.workinfo {
    margin-top: 0.8rem;
    padding: 0.7rem;
    border: 1px solid #d8c6b1;
    background: #fffaf2;
  }
.workinfo dl {
    display: flex;
    flex-wrap: wrap;
    gap: 0.4rem 1.2rem;
    margin: 0;
  }
.workinfo dt,
  .summary dt {
    font-size: 0.7rem;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: #6f3b24;
  }
.workinfo dd {
    margin: 0;
    font-size: 1.05rem;
  }
.danger {
    margin: 0.6rem 0 0;
    font-size: 0.85rem;
    line-height: 1.4;
  }
.hard {
    display: flex;
    gap: 0.5rem;
    align-items: flex-start;
    margin-top: 0.7rem;
    font-size: 0.85rem;
  }
.hard.closed {
    opacity: 0.55;
  }
.grid {
  list-style: none;
  padding: 0;
  margin: 0.6rem 0 0;
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(8rem, 1fr));
  gap: 0.7rem;
}
.pick {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: 0.2rem;
    width: 100%;
    padding: 0.4rem;
    background: #fffaf2;
    border: 2px solid #d8c6b1;
    font: inherit;
    color: inherit;
    text-align: center;
    cursor: pointer;
  }
.pick:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }
li.pick {
    cursor: default;
  }
.pick.on {
    border-color: #c65f3c;
    background: #fffaf2;
  }
.pick:focus-visible,
  .workpick:focus-visible {
    outline: 2px solid #6f3b24;
    outline-offset: 2px;
  }
.size {
  display: flex;
  align-items: center;
  gap: 0.4rem;
  margin: 0.4rem 0 0.6rem;
}
.size-label {
  margin-right: 0.3rem;
  font-size: 0.9rem;
}
.size-btn {
  min-width: 2.4rem;
  padding: 0.35rem 0.7rem;
  background: #fffaf2;
  border: 2px solid #d8c6b1;
  font: inherit;
  color: inherit;
  cursor: pointer;
}
.size-btn.on {
  border-color: #c65f3c;
  background: #f1dcc9;
}
.size-btn:focus-visible {
  outline: 2px solid #6f3b24;
  outline-offset: 2px;
}
.name {
  font-size: 0.85rem;
}
.role {
    position: absolute;
    top: 0.6rem;
    left: 50%;
    transform: translateX(-50%);
    padding: 0.1rem 0.5rem;
    background: #c65f3c;
    color: #f8f1e7;
    font-size: 0.72rem;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    white-space: nowrap;
  }
.summary {
    padding: 0.9rem;
    background: #fffaf2;
    border: 2px solid #d8c6b1;
  }
.summary dl {
    margin: 0 0 0.8rem;
    display: grid;
    gap: 0.5rem;
  }
.summary dd {
    margin: 0;
    font-size: 0.95rem;
  }
.count {
    margin: 0 0 0.5rem;
    font-size: 0.85rem;
    color: #6f3b24;
  }
.summary .primary {
    width: 100%;
  }
.more {
    margin-top: 1rem;
    border-top: 1px solid #d8c6b1;
    padding-top: 0.6rem;
  }
.more summary {
    cursor: pointer;
    font-family: Georgia, 'Fraunces', serif;
  }
.more ul {
    margin: 0.5rem 0;
    padding-left: 1.2rem;
    line-height: 1.6;
  }
@media (max-width: 59.99rem) {
  /* Узкий экран: сводка и «Начать» прижаты к низу на сплошном фоне, над
     нижней панелью сайта (`--section-bar-h` ставит раскладка). */
  .summary {
    position: sticky;
    bottom: var(--section-bar-h, 0px);
    z-index: 5;
    display: grid;
    grid-template-columns: 1fr auto;
    gap: 0.4rem 0.8rem;
    align-items: center;
    background: #f8f1e7;
  }
  .summary h2,
  .summary dt,
  .summary .note,
  .summary dl > div:nth-child(n + 2) { display: none; }
  .summary dl { margin: 0; }
  .count { display: none; }
}
.cond {
    display: grid;
    gap: 0.25rem;
    margin-top: 0.5rem;
    font-size: 0.85rem;
  }
.cond small {
    color: #8a6a55;
  }
</style>
