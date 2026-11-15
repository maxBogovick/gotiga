<script lang="ts">
  import MusicVolume from '$lib/defence/ui/MusicVolume.svelte';
  /** Экран «Подготовка» между волнами: вкладки «Магазин», «Дерево улучшений»,
   *  «Земли», «Услуги» и боковая колонка (отряд, что придёт, конец партии).
   *  Состояние партии приходит пропсами, любое действие — колбэком страницы:
   *  сервер и движок вызывает только она. */
  import { t, lang } from '$lib/i18n';
  import { TIER_COLOR, tierOf } from '$lib/defence/weaponfx';
  import BattleCardFace from '$lib/components/BattleCard.svelte';
  import WorkMarks from './WorkMarks.svelte';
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
    WeaponKind,
  } from '$lib/defence/engine';
  import DefenceUpgrades from './DefenceUpgrades.svelte';
  import LifeBar from './LifeBar.svelte';
  import { BONUS_KEY, BONUS_TEXT_KEY, LANDS, LAND_KEY, LAND_TEXT_KEY, LOCKED_LANDS, REWARD_KEY, byKind, cardTitle, groupLine, hpColor, kindLine, itemKey, itemTextKey, weaponKey, weaponTextKey, TIER_KEY, type PrepTab } from './view';

  let {
    workImageSrc,
    markSeed,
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
    upgradeSlot = $bindable(0),
    replacing = $bindable(null),
    onback,
    onleave,
    onnext,
    ongiveup,
    onbuy,
    onretake,
    onmore,
    onremove,
    onsell,
    onpickup,
    onfreeup,
    ontakeup,
    onmoreups,
    onremoveup,
    upgradesOpen,
    weaponValue,
    onplace,
    onsend,
    onreplace,
  }: {
    workImageSrc: string | undefined;
    markSeed: number;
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
    upgradeSlot: number;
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
    onretake: (slot: number) => Promise<void>;
    onmore: (of: OfferKind) => void;
    onremove: (of: OfferKind, index: number) => void;
    onsell: (index: number) => void;
    onpickup: (slot: number, index: number) => Promise<void>;
    onfreeup: (slot: number, up: Up) => Promise<void>;
    ontakeup: (slot: number, up: Up) => Promise<void>;
    onmoreups: (slot: number) => Promise<void>;
    onremoveup: (slot: number, index: number) => Promise<void>;
    upgradesOpen: (slot: number) => Up[];
    /** Сколько пыли даст продажа оружия из слота (движок). */
    weaponValue: (slot: number, index: number) => number;
    onplace: (kind: LandKind) => void;
    onsend: (cmd: DefenceCommand) => void;
    onreplace: (cardId: string) => void;
  } = $props();

  /** Какой вредитель, которого предмет бьёт сильнее; для пометки «пригодится». */
  const ITEM_PEST: Partial<Record<Item, PestKind>> = { mothNet: 'moth', mouseBane: 'mouse', sponge: 'damp', curtain: 'sunbeam', catBell: 'cat' };
  /** Расписание следующей волны; в харде — по виду вредителя, без сторон и времени. */
  const comingRows = $derived(game.hard ? byKind(coming) : coming);
  /** Вредители, которые выйдут в следующей волне. */
  const nextKinds = $derived(new Set(coming.map((g) => g.kind)));
  /** Предметы «Магазина»: те, что пригодятся в следующей волне, первыми; номер — как в `game.shop`. */
  const shopRows = $derived(
    game.shop
      .map((item, i) => ({ item, i, hot: !!ITEM_PEST[item] && nextKinds.has(ITEM_PEST[item]!) }))
      .sort((a, b) => Number(b.hot) - Number(a.hot)),
  );

  /** Оружие: карта, для которой смотрим слоты и покупаем; по умолчанию та, которую ведёт игрок. */
  let armsPick = $state<number | null>(null);
  const armsSlot = $derived(armsPick ?? game.control);
  const armsCard = $derived(game.squad[armsSlot] ?? game.squad[0]);
  const armsHeld = $derived(armsCard?.weapons ?? []);
  const armsSlots = $derived(armsCard?.card.weaponSlots || catalog?.weaponSlots || 2);
  /** Какое найденное оружие продастся ради покупки: то же самое, а иначе самое слабое (ступень, уровень, заряды). */
  function armsReplace(kind: WeaponKind): number | null {
    const same = armsHeld.findIndex((h) => h.kind === kind);
    if (same >= 0) return armsHeld[same].bought ? null : same;
    if (armsHeld.length < armsSlots) return null;
    let worst = -1;
    armsHeld.forEach((h, i) => {
      if (h.bought) return;
      const w = worst < 0 ? null : armsHeld[worst];
      if (!w || tierOf(h.kind) < tierOf(w.kind) || (tierOf(h.kind) === tierOf(w.kind) && (h.level < w.level || (h.level === w.level && h.charges < w.charges)))) worst = i;
    });
    return worst >= 0 ? worst : null;
  }
  function armsWhy(kind: WeaponKind, price: number, sealed: boolean, from: number): string | null {
    if (sealed && !game.unlockedWeapons?.includes(kind)) return $t('defenceArmsSealed');
    if (game.wave < from) return $t('defenceArmsFromWave').replace('{n}', String(from + 1));
    const swap = armsReplace(kind);
    if (armsHeld.some((h) => h.kind === kind && h.bought)) return $t('defenceArmsHave');
    if (armsHeld.length >= armsSlots && swap === null) return $t('defenceArmsNoSlot');
    const back = swap === null ? 0 : weaponValue(armsSlot, swap);
    if (game.dust + back < price) return $t('defenceNoDust');
    return null;
  }

  function landOpen(kind: LandKind) {
    return !LOCKED_LANDS.includes(kind) || game.unlockedLands.includes(kind);
  }

  const morePrice = $derived((catalog?.more ?? 12) + (catalog?.moreStep ?? 8) * (game.moreUsed ?? 0));
  const removeLeft = $derived(
    Math.max(0, (catalog?.removeMax ?? 3) - (game.bannedRewards?.length ?? 0) - (game.bannedItems?.length ?? 0) - game.squad.reduce((n, c) => n + (c.banned?.length ?? 0), 0)),
  );
  /** Предметы, которые нельзя продать: меняют не только числа. */
  const NOT_SOLD: Item[] = ['workArmor', 'extraLand'];
  const sellValue = (item: Item) => Math.floor(((catalog?.items[item] ?? 0) * (catalog?.sellPercent ?? 50)) / 100);

  const repairPrice = $derived(catalog ? catalog.repair + catalog.repairStep * game.repairs : 0);
  const healPrice = $derived(catalog?.heal ?? 0);
  const replacePrice = $derived(catalog?.replace ?? 0);
  const workLost = $derived(Math.max(0, game.work.maxHp - game.work.hp));
  /** Сколько починок до полного здоровья и сколько пыли они стоят вместе (цена растёт с каждой). */
  const repairPlan = $derived.by(() => {
    const amount = catalog?.repairAmount ?? 0;
    if (!catalog || amount <= 0 || workLost === 0) return { count: 0, cost: 0 };
    const count = Math.ceil(workLost / amount);
    let cost = 0;
    for (let i = 0; i < count; i++) cost += catalog.repair + catalog.repairStep * (game.repairs + i);
    return { count, cost };
  });
  const anyHurt = $derived(game.squad.some((f) => f.fallen || f.hp < f.maxHp));
  const replaceChoices = $derived(ownCards.filter((c) => !run.squad.includes(c.id)));
</script>

{#snippet workHealth(full: boolean)}
  {@const share = Math.max(0, Math.min(1, game.work.hp / game.work.maxHp))}
  {@const amount = catalog?.repairAmount ?? 0}
  <div class="workhp" class:full style="--hp:{hpColor(game.work.hp, game.work.maxHp)}">
    <div class="whead">
      <span class="wlabel">{$t('defenceWorkHealth')}</span>
      <span class="wnum"><b>{game.work.hp}</b> / {game.work.maxHp}</span>
    </div>
    <div class="wbar" role="meter" aria-label={$t('defenceWorkHealth')} aria-valuemin="0" aria-valuemax={game.work.maxHp} aria-valuenow={game.work.hp}>
      <span class="wfill" style="width:{share * 100}%"></span>
      {#if workLost > 0 && amount > 0}
        <span class="wgain" style="left:{share * 100}%;width:{Math.min(amount, workLost) / game.work.maxHp * 100}%"></span>
      {/if}
      {#if amount > 0}
        {#each Array.from({ length: Math.max(0, Math.ceil(game.work.maxHp / amount) - 1) }, (_, i) => i + 1) as i (i)}
          <i class="wtick" style="left:{(i * amount / game.work.maxHp) * 100}%"></i>
        {/each}
      {/if}
    </div>
    <div class="wfoot">
      {#if workLost === 0}
        <span class="whole">{$t('defenceWorkWhole')}</span>
      {:else}
        <span class="lost">{$t('defenceWorkMissing').replace('{n}', String(workLost))}</span>
        {#if full}
          <span>{$t('defenceWorkRepairsToFull').replace('{n}', String(repairPlan.count)).replace('{cost}', String(repairPlan.cost))}</span>
          {#if game.dust < repairPlan.cost}<em>{$t('defenceWorkRepairShort')}</em>{/if}
        {/if}
      {/if}
    </div>
  </div>
{/snippet}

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
    <MusicVolume />
    <span class="dust big">{$t('defenceDust')}: <strong>{game.dust}</strong></span>
  </header>
  <div class="prepgrid" class:upgrades={tab === 'upgrades'}>
    <div class="prepnav" role="tablist">
      {#each [['shop', 'defenceTabShop'], ['arms', 'defenceTabArms'], ['upgrades', 'defenceTabTree'], ['lands', 'defenceTabLands'], ['services', 'defenceTabServices']] as const as [id, key] (id)}
        {#if id !== 'arms' || catalog?.weaponsOn}
        <button type="button" role="tab" aria-selected={tab === id} class="navbtn" class:on={tab === id} onclick={() => (tab = id)}>
          <span>{$t(key)}</span>
          {#if id === 'upgrades' && game.squad.some((f) => f.points > 0)}<span class="count">{game.squad.reduce((n, f) => n + f.points, 0)}</span>{/if}
          {#if id === 'lands' && game.landPicks > 0}<span class="count">{game.landPicks}</span>{/if}
        </button>
        {/if}
      {/each}
      {#if tab === 'upgrades'}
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
      {:else if tab === 'arms' && catalog?.weaponsOn}
        <p class="hint">{$t('defenceArmsText')}</p>
        <p class="hint">{$t('defenceArmsHint')}</p>
        <div class="armscards" role="tablist">
          {#each game.squad as f, i (f.slot)}
            <button type="button" role="tab" class="navbtn" aria-selected={armsSlot === i} class:on={armsSlot === i} onclick={() => (armsPick = i)}>
              {$t('defenceArmsFor')} {squadCards[i] ? cardTitle(squadCards[i], $lang) : i + 1}
              <span class="count">{f.weapons?.length ?? 0}/{f.card.weaponSlots || catalog?.weaponSlots || 2}</span>
            </button>
          {/each}
        </div>
        <p class="have">{$t('defenceArmsSlots').replace('{n}', String(armsHeld.length)).replace('{m}', String(armsSlots))}</p>
        <ul class="items bought">
          {#each armsHeld as h, i (i)}
            <li>
              <strong>{$t(weaponKey(h.kind))}</strong>
              <span>{$t('defenceArmsLevel').replace('{n}', String(h.level))} · {h.bought ? $t('defenceArmsBoughtTag') : $t('defenceArmsFoundTag').replace('{n}', String(h.charges))}</span>
              <button type="button" class="buy" disabled={busy} onclick={() => onsend({ type: 'sellWeapon', slot: armsSlot, index: i })}>{$t('defenceSell').replace('{n}', String(weaponValue(armsSlot, i)))}</button>
              {#if !h.bought}
                <button type="button" class="link" disabled={busy} onclick={() => onsend({ type: 'discardWeapon', slot: armsSlot, index: i })}>{$t('defenceArmsDiscard')}</button>
              {/if}
            </li>
          {/each}
          {#each Array(Math.max(0, armsSlots - armsHeld.length)) as _, i (i)}
            <li class="closed"><em>{$t('defenceArmsFree')}</em></li>
          {/each}
        </ul>
        <ul class="items">
          {#each catalog.weapons as w (w.kind)}
            {@const why = armsWhy(w.kind, w.price, w.sealed, w.from)}
            {@const swap = armsReplace(w.kind)}
            <li class:closed={!!why && why !== $t('defenceNoDust')}>
              <strong style:border-bottom="3px solid {TIER_COLOR[w.tier] ?? TIER_COLOR[0]}">{$t(weaponKey(w.kind))}</strong>
              <span class="have">{$t(TIER_KEY[w.tier] ?? TIER_KEY[0])}</span>
              <span>{$t(weaponTextKey(w.kind))}</span>
              {#if why}<em>{why}</em>{/if}
              <button type="button" class="buy" disabled={busy || !!why} onclick={() => onsend({ type: 'buyWeapon', kind: w.kind, slot: armsSlot, ...(swap === null ? {} : { replace: swap }) })}>
                {swap === null || !armsHeld[swap]
                  ? $t('defenceBuy').replace('{n}', String(w.price))
                  : $t('defenceArmsReplace').replace('{n}', String(w.price)).replace('{name}', $t(weaponKey(armsHeld[swap].kind)))}
              </button>
            </li>
          {/each}
        </ul>
      {:else if tab === 'upgrades'}
        <DefenceUpgrades {game} {squadCards} {catalog} {busy} bind:slot={upgradeSlot} open={upgradesOpen} onpick={onpickup} onfree={onfreeup} ontake={ontakeup} onmore={onmoreups} onremove={onremoveup} {removeLeft} {onretake} />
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
        {@render workHealth(true)}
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
            {#if workImageSrc}<span class="rthumb"><img src={workImageSrc} alt="" /><WorkMarks stage={game.work.marks} material={game.work.material} seed={markSeed} shine={game.repairs} /></span>{/if}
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
    {#if tab !== 'upgrades'}
      <aside class="prepside" aria-label={$t('defenceComing')}>
        {#each levelNotes as line (line)}<p class="gain">{line}</p>{/each}
        {@render workHealth(false)}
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
          {#each comingRows.slice(0, game.hard ? 8 : 4) as g, i (i)}
            <li>
              {game.hard ? kindLine(g, $t) : groupLine(g, $t)}
              {#if g.kind === 'cat'}<span class="boss">{$t('defenceMainEnemy')}</span>{/if}
              {#if g.at > 0}<span class="when">{$t('defenceAtSecond').replace('{n}', String(seconds(g.at)))}</span>{/if}
            </li>
          {/each}
          {#if comingRows.length > (game.hard ? 8 : 4)}<li class="more">+{comingRows.length - (game.hard ? 8 : 4)}</li>{/if}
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
.rthumb {
    position: relative;
    display: block;
    width: 96px;
    aspect-ratio: 1;
    margin: 0.4rem 0;
    border-radius: 6px;
    overflow: hidden;
    background: #2a2018;
  }
.rthumb img {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: contain;
  }
.workhp {
    display: flex;
    flex-direction: column;
    gap: 0.4rem;
    margin-bottom: 0.9rem;
    padding: 0.7rem 0.9rem 0.8rem;
    border: 1px solid #d8c6b1;
    border-radius: 0.9rem;
    background: linear-gradient(180deg, #fffaf2, #f6ecdb);
    box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.7);
  }
.workhp.full {
    padding: 1rem 1.2rem 1.1rem;
    gap: 0.55rem;
  }
.whead {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 0.6rem;
  }
.wlabel {
    font: 600 0.72rem Inter, sans-serif;
    letter-spacing: 0.12em;
    text-transform: uppercase;
    color: #6f3b24;
  }
.wnum {
    font: 500 0.95rem Georgia, 'Fraunces', serif;
    color: #6f3b24;
  }
.wnum b {
    font-size: 1.5rem;
    color: var(--hp);
  }
.full .wnum b {
    font-size: 2.1rem;
  }
.wbar {
    position: relative;
    height: 0.9rem;
    border-radius: 999px;
    background: #e4d3b8;
    box-shadow: inset 0 1px 3px rgba(52, 37, 28, 0.35);
    overflow: hidden;
  }
.full .wbar {
    height: 1.4rem;
  }
.wfill {
    position: absolute;
    inset: 0 auto 0 0;
    border-radius: 999px;
    background: linear-gradient(180deg, color-mix(in srgb, var(--hp) 70%, #fff), var(--hp));
    box-shadow: inset 0 -2px 3px rgba(0, 0, 0, 0.18);
    transition: width 0.5s ease, background 0.5s;
  }
.wgain {
    position: absolute;
    top: 0;
    bottom: 0;
    background: repeating-linear-gradient(45deg, rgba(201, 154, 46, 0.55) 0 4px, rgba(201, 154, 46, 0.2) 4px 8px);
    border-left: 1px solid #c99a2e;
  }
.wtick {
    position: absolute;
    top: 0;
    bottom: 0;
    width: 1px;
    background: rgba(52, 37, 28, 0.35);
  }
.wfoot {
    display: flex;
    flex-wrap: wrap;
    gap: 0.2rem 0.8rem;
    font-size: 0.8rem;
    color: #34251c;
  }
.wfoot .lost {
    font-weight: 600;
    color: #b0392b;
  }
.wfoot .whole {
    font-weight: 600;
    color: #3b7a3a;
  }
.wfoot em {
    flex-basis: 100%;
    font-style: normal;
    color: #8a6a14;
  }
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
.armscards {
  display: flex;
  flex-wrap: wrap;
  gap: 0.4rem;
  margin: 0.4rem 0;
}
.armscards .navbtn {
  width: auto;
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
.prepgrid.upgrades {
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
    .prepgrid.upgrades {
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
