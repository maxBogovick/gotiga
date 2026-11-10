<script lang="ts">
  /** Экран «Подготовка» между волнами: вкладки «Магазин», «Дерево улучшений»,
   *  «Земли», «Услуги» и боковая колонка (отряд, что придёт, конец партии).
   *  Состояние партии приходит пропсами, любое действие — колбэком страницы:
   *  сервер и движок вызывает только она. */
  import { t, lang } from '$lib/i18n';
  import BattleCardFace from '$lib/components/BattleCard.svelte';
  import type { BattleCard, BattleFrame } from '$lib/types/api';
  import type {
    Catalog,
    DefenceCardLevel,
    DefenceCommand,
    DefenceRun,
    DefenceState,
    Group,
    Item,
    LandKind,
    PestKind,
    OfferKind,
    Up,
  } from '$lib/defence/engine';
  import DefenceTree from './DefenceTree.svelte';
  import DefenceUpgrades from './DefenceUpgrades.svelte';
  import LifeBar from './LifeBar.svelte';
  import { BONUS_KEY, BONUS_TEXT_KEY, LANDS, LAND_KEY, LAND_TEXT_KEY, LOCKED_LANDS, REWARD_KEY, cardTitle, groupLine, hpColor, itemKey, itemTextKey, type PrepTab } from './view';

  let {
    game,
    run,
    catalog,
    busy,
    seconds,
    squadCards,
    ownCards,
    frames,
    coming,
    levelNotes,
    giveUpArmed,
    levelOf,
    tab = $bindable('shop'),
    treeSlot = $bindable(0),
    treeStep = $bindable(null),
    replacing = $bindable(null),
    onback,
    onleave,
    onnext,
    ongiveup,
    onbuy,
    onupgrade,
    onboost,
    onfinish,
    onretake,
    onmore,
    onremove,
    onsell,
    onpickup,
    onfreeup,
    ontakeup,
    onmoreups,
    upgradesOpen,
    onplace,
    onsend,
    onreplace,
  }: {
    game: DefenceState;
    run: DefenceRun;
    catalog: Catalog | null;
    busy: boolean;
    /** Тики движка в секунды. */
    seconds: (ticks: number) => number;
    /** Карты отряда по местам. */
    squadCards: BattleCard[];
    /** Свои карты игрока: из них выбирают замену помощника. */
    ownCards: BattleCard[];
    frames: BattleFrame[];
    /** Вредители следующей волны. */
    coming: Group[];
    levelNotes: string[];
    giveUpArmed: boolean;
    levelOf: (cardId: string) => DefenceCardLevel | undefined;
    tab: PrepTab;
    treeSlot: number;
    treeStep: [number, number] | null;
    /** Место помощника, которого заменяют; `null` — замена не начата. */
    replacing: number | null;
    /** «К итогу волны» (после волны) . */
    onback: () => void;
    /** «Выйти» к выбору работы (до первой волны). */
    onleave: () => void;
    onnext: () => void;
    ongiveup: () => void;
    /** Номер в `game.shop`. */
    onbuy: (i: number) => void;
    onupgrade: (slot: number, branch: number) => Promise<void>;
    onboost: (slot: number) => void;
    onfinish: (slot: number, branch: number, pick: number) => Promise<void>;
    onretake: (slot: number, branch: number) => Promise<void>;
    onmore: (of: OfferKind) => void;
    onremove: (of: OfferKind, index: number) => void;
    onsell: (index: number) => void;
    onpickup: (slot: number, index: number) => Promise<void>;
    onfreeup: (slot: number, up: Up) => Promise<void>;
    ontakeup: (slot: number, up: Up) => Promise<void>;
    onmoreups: (slot: number) => Promise<void>;
    upgradesOpen: (slot: number) => Up[];
    onplace: (kind: LandKind) => void;
    onsend: (cmd: DefenceCommand) => void;
    onreplace: (cardId: string) => void;
  } = $props();

  /** Какой вредитель, которого предмет бьёт сильнее; для пометки «пригодится». */
  const ITEM_PEST: Partial<Record<Item, PestKind>> = { mothNet: 'moth', mouseBane: 'mouse', sponge: 'damp', curtain: 'sunbeam', catBell: 'cat' };
  /** Вредители, которые выйдут в следующей волне. */
  const nextKinds = $derived(new Set(coming.map((g) => g.kind)));
  /** Предметы «Магазина»: те, что пригодятся в следующей волне, первыми; номер — как в `game.shop`. */
  const shopRows = $derived(
    game.shop
      .map((item, i) => ({ item, i, hot: !!ITEM_PEST[item] && nextKinds.has(ITEM_PEST[item]!) }))
      .sort((a, b) => Number(b.hot) - Number(a.hot)),
  );

  function landOpen(kind: LandKind) {
    return !LOCKED_LANDS.includes(kind) || game.unlockedLands.includes(kind);
  }

  const morePrice = $derived((catalog?.more ?? 12) + (catalog?.moreStep ?? 8) * (game.moreUsed ?? 0));
  const removeLeft = $derived(
    Math.max(0, (catalog?.removeMax ?? 3) - (game.bannedRewards?.length ?? 0) - (game.bannedItems?.length ?? 0)),
  );
  /** Предметы, которые нельзя продать: меняют не только числа. */
  const NOT_SOLD: Item[] = ['workArmor', 'extraLand'];
  const sellValue = (item: Item) => Math.floor(((catalog?.items[item] ?? 0) * (catalog?.sellPercent ?? 50)) / 100);

  const repairPrice = $derived(catalog ? catalog.repair + catalog.repairStep * game.repairs : 0);
  const healPrice = $derived(catalog?.heal ?? 0);
  const replacePrice = $derived(catalog?.replace ?? 0);
  const anyHurt = $derived(game.squad.some((f) => f.fallen || f.hp < f.maxHp));
  const replaceChoices = $derived(ownCards.filter((c) => !run.squad.includes(c.id)));
</script>

{#snippet nextButton()}
  <button type="button" class="primary nextbtn" disabled={busy} onclick={onnext}>
    {$t('defenceToWave').replace('{n}', String(game.wave + 1))}
  </button>
{/snippet}

<section class="prep" aria-label={$t('defencePrepareFor').replace('{n}', String(game.wave + 1))}>
  <header class="repbar">
    {#if game.wave > 0}
      <button type="button" class="link" onclick={onback}>{$t('defenceBackToReport')}</button>
    {:else}
      <button type="button" class="link" onclick={onleave}>‹ {$t('defenceLeave')}</button>
    {/if}
    <h2 class="preptitle">{$t('defencePrepareFor').replace('{n}', String(game.wave + 1))}</h2>
    <span class="dust big">{$t('defenceDust')}: <strong>{game.dust}</strong></span>
  </header>
  <div class="prepgrid" class:tree={tab === 'tree'}>
    <div class="prepnav" role="tablist">
      {#each [['shop', 'defenceTabShop'], ['tree', 'defenceTabTree'], ['lands', 'defenceTabLands'], ['services', 'defenceTabServices']] as const as [id, key] (id)}
        <button type="button" role="tab" aria-selected={tab === id} class="navbtn" class:on={tab === id} onclick={() => (tab = id)}>
          <span>{$t(key)}</span>
          {#if id === 'tree' && game.squad.some((f) => f.points > 0)}<span class="count">{game.squad.reduce((n, f) => n + f.points, 0)}</span>{/if}
          {#if id === 'lands' && game.landPicks > 0}<span class="count">{game.landPicks}</span>{/if}
        </button>
      {/each}
      {#if tab === 'tree'}
        <div class="navfoot">
          {@render nextButton()}
          <button type="button" class="link danger" onclick={ongiveup}>{giveUpArmed ? $t('defenceGiveUpSure') : $t('defenceGiveUp')}</button>
        </div>
      {/if}
    </div>
    <div class="prepmain">
    <div class="tabbody" role="tabpanel">
      {#if tab === 'shop'}
        <p class="hint">{$t('defenceShopText')}</p>
        <p class="choicebar">
          <button type="button" class="link" disabled={busy || game.dust < morePrice} onclick={() => onmore('shop')}>
            {$t('defenceMore').replace('{n}', String(morePrice))}
          </button>
          <small>{$t('defenceRemoveLeft').replace('{n}', String(removeLeft))} · {$t('defenceRemoveHint')}</small>
        </p>
        {#if game.shop.length}
          <ul class="items">
            {#each shopRows as { item, i, hot } (item)}
              {@const price = catalog?.items[item] ?? 0}
              <li class:hot>
                <strong>{$t(itemKey(item))}</strong>
                {#if hot}<span class="forwave">{$t('defenceItemForWave')}</span>{/if}
                <span>{$t(itemTextKey(item))}</span>
                <span class="have">{$t('defenceOwned').replace('{n}', String(game.bought.filter((b) => b === item).length))}</span>
                <button type="button" class="buy" disabled={busy || game.dust < price} onclick={() => onbuy(i)}>
                  {game.dust < price ? $t('defenceNoDust') : $t('defenceBuy').replace('{n}', String(price))}
                </button>
                {#if game.dust >= price}<span class="have">{$t('defenceDustLeft').replace('{n}', String(game.dust - price))}</span>{/if}
                <button type="button" class="link" disabled={busy || removeLeft === 0} onclick={() => onremove('shop', i)}>{$t('defenceRemove')}</button>
              </li>
            {/each}
          </ul>
        {:else}
          <p class="quiet">{game.wave === 0 ? $t('defenceShopAfterWave') : $t('defenceShopEmpty')}</p>
        {/if}
        {#if game.bought.length}
          <h4 class="boughthead">{$t('defenceBoughtHeading')}</h4>
          <ul class="items bought">
            {#each game.bought as item, i (i)}
              <li>
                <strong>{$t(itemKey(item))}</strong>
                {#if NOT_SOLD.includes(item)}
                  <span class="have">{$t('defenceCannotSell')}</span>
                {:else}
                  <button type="button" class="buy" disabled={busy} onclick={() => onsell(i)}>{$t('defenceSell').replace('{n}', String(sellValue(item)))}</button>
                {/if}
              </li>
            {/each}
          </ul>
        {/if}
      {:else if tab === 'tree'}
        {#if game.squad.some((c) => c.card.pool)}
          <DefenceUpgrades {game} {squadCards} {catalog} {busy} bind:slot={treeSlot} open={upgradesOpen} onpick={onpickup} onfree={onfreeup} ontake={ontakeup} onmore={onmoreups} {onretake} />
        {:else}
        <DefenceTree {game} {squadCards} {levelOf} {catalog} {busy} bind:slot={treeSlot} bind:step={treeStep} {onupgrade} {onboost} {onfinish} {onretake} />
        {/if}
      {:else if tab === 'lands'}
        <p class="hint">{$t('defenceLandsText').replace('{n}', String(game.landPicks))}</p>
        <ul class="items">
          {#each LANDS as kind (kind)}
            {@const open = landOpen(kind)}
            <li class:closed={!open}>
              <strong>{$t(LAND_KEY[kind])}</strong>
              <span>{$t(LAND_TEXT_KEY[kind])}</span>
              {#if open}
                <button type="button" class="buy" disabled={busy || game.landPicks === 0} onclick={() => onplace(kind)}>{$t('defenceLandPlace')}</button>
              {:else}
                <em>{$t('defenceLandLocked')}</em>
              {/if}
            </li>
          {/each}
        </ul>
      {:else if tab === 'services'}
        <ul class="items">
          <li>
            <strong>{$t('defenceHealSquad')}</strong>
            <span>{$t('defenceHealSquadText')}</span>
            <button type="button" class="buy" disabled={busy || !anyHurt || game.dust < healPrice} onclick={() => onsend({ type: 'heal' })}>
              {!anyHurt ? $t('defenceNobodyHurt') : $t('defenceBuy').replace('{n}', String(healPrice))}
            </button>
          </li>
          <li>
            <strong>{$t('defenceRepairWork')}</strong>
            <span>{$t('defenceRepairWorkText').replace('{n}', String(catalog?.repairAmount ?? 0))}</span>
            <button type="button" class="buy" disabled={busy || game.work.hp >= game.work.maxHp || game.dust < repairPrice} onclick={() => onsend({ type: 'repair' })}>
              {game.work.hp >= game.work.maxHp ? $t('defenceWorkWhole') : $t('defenceBuy').replace('{n}', String(repairPrice))}
            </button>
          </li>
          {#if !run.guest && game.squad.length > 1}
            <li>
              <strong>{$t('defenceReplace')}</strong>
              <span>{$t('defenceReplaceText').replace('{n}', String(replacePrice))}</span>
              <span class="slots">
                {#each game.squad as _f, slot (slot)}
                  {#if slot > 0}
                    <button type="button" class="buy" aria-pressed={replacing === slot} disabled={busy || game.dust < replacePrice || !replaceChoices.length} onclick={() => (replacing = replacing === slot ? null : slot)}>
                      {$t('defenceReplaceFor').replace('{name}', cardTitle(squadCards[slot], $lang))}
                    </button>
                  {/if}
                {/each}
              </span>
              {#if replacing !== null}
                <ul class="grid small">
                  {#each replaceChoices as c (c.id)}
                    <li>
                      <button type="button" class="pick" onclick={() => onreplace(c.id)}>
                        <span class="face"><BattleCardFace card={c} {frames} owned={true} uniform transition={false} interactive={false} /></span>
                        <span class="name">{cardTitle(c, $lang)}</span>
                      </button>
                    </li>
                  {/each}
                </ul>
              {/if}
            </li>
          {/if}
        </ul>
      {/if}
    </div>
    </div>
    {#if tab !== 'tree'}
      <aside class="prepside" aria-label={$t('defenceComing')}>
        {#each levelNotes as line (line)}<p class="gain">{line}</p>{/each}
        <h3>{$t('defenceSquadHeading')}</h3>
        <ul class="repsquad col">
          {#each game.squad as f, slot (slot)}
            <li class:down={f.fallen} style="--hp:{hpColor(f.hp, f.maxHp)}">
              <span class="rpic">{#if squadCards[slot]?.artUrl}<img src={squadCards[slot].artUrl} alt="" />{/if}</span>
              <span class="rinfo">
                <b>{cardTitle(squadCards[slot], $lang)}{#if f.points > 0} <em class="pts">{$t('defencePoints').replace('{n}', String(f.points))}</em>{/if}</b>
                <LifeBar {f} />
              </span>
            </li>
          {/each}
        </ul>
        {#if game.bonuses?.length}
          <h3>{$t('defenceBonusHeading')}</h3>
          <ul class="bonuses">
            {#each game.bonuses as b (b.kind)}
              <li><b>{$t(BONUS_KEY[b.kind])}</b> <span>{$t(BONUS_TEXT_KEY[b.kind])}</span></li>
            {/each}
          </ul>
        {/if}
        <h3>{$t('defenceComing')}</h3>
        <ul class="coming">
          {#each coming.slice(0, 4) as g, i (i)}
            <li>
              {groupLine(g, $t)}
              {#if g.kind === 'cat'}<span class="boss">{$t('defenceMainEnemy')}</span>{/if}
              {#if g.at > 0}<span class="when">{$t('defenceAtSecond').replace('{n}', String(seconds(g.at)))}</span>{/if}
            </li>
          {/each}
          {#if coming.length > 4}<li class="more">+{coming.length - 4}</li>{/if}
        </ul>
        {#if game.rewards?.length}
          <p class="taken">{$t('defenceRewardsTaken')}: {game.rewards.map((r) => $t(REWARD_KEY[r])).join(', ')}</p>
        {/if}
        <div class="sidefoot">
          {#if game.wave > 0}<span class="footnote">{$t('defenceFallenStandUp')}</span>{/if}
          {@render nextButton()}
          <button type="button" class="link danger" onclick={ongiveup}>{giveUpArmed ? $t('defenceGiveUpSure') : $t('defenceGiveUp')}</button>
        </div>
      </aside>
    {/if}
  </div>
</section>

<style>
.link.danger {
    color: #b0392b;
  }
.grid.small {
    grid-template-columns: repeat(auto-fill, minmax(6.5rem, 1fr));
  }
.pick:focus-visible {
    outline: 2px solid #6f3b24;
    outline-offset: 2px;
  }
.tabbody {
    padding: 0.8rem 0;
    min-height: 10rem;
  }
.items {
    list-style: none;
    padding: 0;
    margin: 0;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(14rem, 1fr));
    gap: 0.6rem;
  }
.items li {
    display: flex;
    flex-direction: column;
    gap: 0.3rem;
    padding: 0.9rem 1rem;
    background: rgba(255, 252, 246, 0.75);
    border: 1px solid #d8c6b1;
    border-radius: 1rem;
    font-size: 0.85rem;
    transition:
      border-color 0.18s,
      background 0.18s;
  }
.items li:hover:not(.closed) {
    border-color: #c65f3c;
    background: #fff;
  }
.items li.closed {
    opacity: 0.55;
  }
.items strong {
    font-family: Georgia, 'Fraunces', serif;
    font-size: 1rem;
  }
.have {
    font-size: 0.75rem;
    color: #6f3b24;
  }
.slots {
    display: flex;
    flex-wrap: wrap;
    gap: 0.4rem;
  }
.buy[aria-pressed='true'] {
    background: #c65f3c;
  }
.coming {
    list-style: none;
    padding: 0;
    margin: 0 0 1rem;
    line-height: 1.6;
    text-align: left;
  }
.boss,
  .when {
    margin-left: 0.5rem;
    font-size: 0.8rem;
    color: #6f3b24;
  }
@media (max-width: 52rem) {
  .repsquad {
        grid-template-columns: 1fr;
      }
}
.prep .items {
    grid-template-columns: repeat(auto-fill, minmax(19rem, 1fr));
    gap: 0.4rem;
  }
.prep .items li {
    display: grid;
    grid-template-columns: 1fr auto;
    gap: 0.1rem 0.7rem;
    align-items: center;
    padding: 0.6rem 0.8rem;
    border-radius: 0.7rem;
  }
.prep .items li > strong,
  .prep .items li > span:not(.have):not(.forwave):not(.slots) {
    grid-column: 1;
  }
.prep .items li .buy {
    grid-column: 2;
    grid-row: 1 / span 3;
    align-self: center;
    margin: 0;
  }
.prep .items li > .have:last-child {
    grid-column: 2;
  }
.items li.hot {
    border-color: #c99a2e;
  }
.forwave {
    justify-self: start;
    padding: 0 0.5rem;
    border: 1px solid #c99a2e;
    border-radius: 999px;
    font-size: 0.72rem;
    color: #8a6a14;
  }
.navbtn .count {
    display: inline-grid;
    place-items: center;
    min-width: 1.2rem;
    height: 1.2rem;
    margin-left: 0.3rem;
    padding: 0 0.25rem;
    border-radius: 0.6rem;
    background: #c65f3c;
    color: #fffaf2;
    font-size: 0.72rem;
    font-weight: 600;
  }
.prep {
    position: absolute;
    inset: 0;
    margin: 0;
    z-index: 20;
    display: flex;
    flex-direction: column;
    gap: 0.8rem;
    padding: 0.6rem 1.4rem 1rem;
    overflow-y: auto;
    background:
      repeating-linear-gradient(0deg, transparent 0 7rem, rgba(216, 198, 177, 0.45) 7rem calc(7rem + 2px)),
      radial-gradient(ellipse at 40% 35%, #fbf5ea 0, #efe3cf 70%, #e4d3b8 100%);
  }
.preptitle {
    margin: 0;
    font-family: Georgia, 'Fraunces', serif;
    font-size: 1.6rem;
    font-weight: 600;
  }
.dust.big {
    font-size: 1.1rem;
  }
.dust.big strong {
    font-size: 1.5rem;
  }
.prepgrid {
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: 15rem minmax(0, 1fr) 21rem;
    gap: 1.4rem;
    width: 100%;
    max-width: 90rem;
    margin: 0 auto;
  }
.prepgrid.tree {
    grid-template-columns: 15rem minmax(0, 1fr);
  }
.prepnav {
    display: flex;
    flex-direction: column;
    gap: 0.6rem;
  }
.navbtn {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.5rem;
    padding: 0.85rem 1.1rem;
    border: 1px solid #d8c6b1;
    border-radius: 0.8rem;
    background: #fffaf2;
    color: #34251c;
    font: 600 1.1rem Georgia, 'Fraunces', serif;
    text-align: left;
    cursor: pointer;
  }
.navbtn.on {
    border-color: #6f3b24;
    background: #6f3b24;
    color: #f8f1e7;
  }
.navfoot {
    display: flex;
    flex-direction: column;
    gap: 0.6rem;
    align-items: stretch;
    margin-top: auto;
    text-align: center;
  }
.prepmain,
  .prepside {
    min-width: 0;
    padding: 1rem 1.2rem;
    border: 1px solid #d8c6b1;
    border-radius: 0.9rem;
    background: rgba(255, 250, 242, 0.95);
    box-shadow: 0 8px 26px rgba(52, 37, 28, 0.18);
    overflow-y: auto;
  }
.prepside {
    display: flex;
    flex-direction: column;
    gap: 0.4rem;
    font-size: 0.88rem;
  }
.prep h3 {
    margin: 0.7rem 0 0.3rem;
    font-size: 0.72rem;
    letter-spacing: 0.18em;
    text-transform: uppercase;
    color: #6f3b24;
  }
.prep .tabbody {
    min-height: 0;
  }
.repsquad.col {
    grid-template-columns: 1fr;
    gap: 0.6rem;
  }
.prepside .coming li.more {
    color: #7a6656;
  }
.sidefoot {
    display: flex;
    flex-direction: column;
    gap: 0.6rem;
    align-items: stretch;
    margin-top: auto;
    padding-top: 0.8rem;
    text-align: center;
  }
.sidefoot .footnote {
    font-size: 0.78rem;
    color: #6f3b24;
  }
.nextbtn {
    padding: 0.8rem 1.4rem;
    font-size: 1.3rem;
  }
@media (max-width: 62rem) {
  .prepgrid,
    .prepgrid.tree {
        grid-template-columns: 1fr;
      }
  .prepnav {
        flex-direction: row;
        flex-wrap: wrap;
      }
}
h2 {
  font-family: Georgia, 'Fraunces', serif;
  font-size: 1.2rem;
  margin: 0 0 0.5rem;
}
section {
  margin-top: 1.6rem;
}
.name {
  font-size: 0.85rem;
}
.grid {
  list-style: none;
  padding: 0;
  margin: 0.8rem 0 0;
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(8.5rem, 1fr));
  gap: 0.8rem;
}
.choicebar {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 0.3rem 1rem;
    margin: 0 0 0.6rem;
  }
.choicebar small {
    flex-basis: 100%;
    color: #8a6a55;
  }
.boughthead {
    margin: 1rem 0 0.4rem;
    font-size: 0.8rem;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: #8a6a55;
  }
.bonuses {
    list-style: none;
    margin: 0 0 0.8rem;
    padding: 0;
    display: grid;
    gap: 0.3rem;
    font-size: 0.8rem;
    color: #5b4636;
  }
.bonuses b {
    color: #34251c;
  }
</style>
