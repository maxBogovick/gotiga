<script lang="ts" module>
  /** Место партии на левой странице. */
  export interface PrepSeat {
    seat: number;
    name: string;
    art: string | null;
    /** Здоровье карты места в процентах и в числах. */
    hpPct: number;
    hpText: string;
    /** Место этого человека: его можно выбрать, чтобы тратить его пыль. */
    mine: boolean;
    /** У места есть невыбранная награда. */
    picking: boolean;
  }
</script>

<script lang="ts">
  /** «Подготовка» совместной партии между волнами, в окне-книге мастера: слева отряд, работа и пыль
   *  (передача пыли у портрета союзника), справа награда, «Магазин», улучшения, услуги и земли своего
   *  места. Компонент рисует обе страницы и нижнюю полосу в `.bk` страницы. Состояние приходит видом
   *  для места (`CoopSession.viewFor`: экономика места в верхних полях), любое действие — колбэком
   *  страницы; правила решает движок на сервере. */
  import { t } from '$lib/i18n';
  import type { TranslationKey } from '$lib/i18n';
  import { COLS, ROWS } from '$lib/defence/engine';
  import type { Catalog, DefenceCommand, DefenceState, LandKind } from '$lib/defence/engine';
  import type { CardWeaponNumbers, WeaponKind } from '$lib/defence/types';
  import { tierOf } from '$lib/defence/weaponfx';
  import WeaponGrid from '../ui/WeaponGrid.svelte';
  import { LANDS, LAND_KEY, LOCKED_LANDS, REWARD_KEY, REWARD_TEXT_KEY, TIER_KEY, itemKey, itemTextKey, weaponKey, weaponTextKey } from '../ui/view';

  let {
    game,
    seat,
    catalog,
    canPlace,
    crew,
    work,
    isOrganizer,
    pending,
    onselect,
    onnext,
    onleave,
    onsend,
    weaponValue,
    weaponNumbers,
    half,
  }: {
    game: DefenceState;
    seat: number;
    catalog: Catalog | null;
    canPlace: (cx: number, cy: number) => boolean;
    crew: PrepSeat[];
    work: { title: string; pic: string | null };
    isOrganizer: boolean;
    /** Награды ещё не все взяты: волну начать нельзя. */
    pending: boolean;
    onselect?: (seat: number) => void;
    onnext: () => void;
    /** Выйти из партии в меню, как кнопка «Выйти из игры» в шапке. */
    onleave: () => void;
    onsend: (cmd: DefenceCommand) => void;
    /** Сколько пыли даст продажа оружия из слота (считает движок). */
    weaponValue: (slot: number, index: number) => number;
    /** Урон оружия для карты (движок). */
    weaponNumbers: (slot: number) => CardWeaponNumbers | null;
    /** Два человека на одном экране: компонент рисует только страницу этого места (`a` — левая, `b` — правая и нижняя полоса). */
    half?: 'a' | 'b';
  } = $props();

  const fighter = $derived(game.squad[seat]);
  const cap = (s: string) => s[0].toUpperCase() + s.slice(1);
  const upName = (u: string) => `defenceUp3${cap(u)}` as TranslationKey;
  const kinds = $derived(LANDS.filter((k) => !LOCKED_LANDS.includes(k) || game.unlockedLands.includes(k)));
  let land = $state<LandKind | null>(null);
  /** Кому передавать пыль: по умолчанию первый из остальных мест не нужен, у каждого союзника свои кнопки. */
  const AMOUNTS = [5, 10, 25];
  const allies = $derived(crew.filter((c) => c.seat !== seat));
  const cost = (n: number) => `${n} · ${$t('defenceDust')}`;
  /** Цена починки растёт с каждой починкой места (как в одиночной «Подготовке»). */
  const repairCost = $derived((catalog?.repair ?? 0) + (catalog?.repairStep ?? 0) * (game.repairs ?? 0));
  const workWhole = $derived(game.work.hp >= game.work.maxHp && game.work.fire === 0);
  const workPct = $derived(Math.max(0, Math.round((game.work.hp / Math.max(1, game.work.maxHp)) * 100)));
  const nobodyHurt = $derived(!fighter || (!fighter.fallen && fighter.hp >= fighter.maxHp));
  const price = (i: string) => catalog?.items[i as keyof Catalog['items']] ?? 0;
  const lack = (n: number) => (game.dust < n ? $t('coopPrepNeed').replace('{n}', String(n - game.dust)) : '');
  const pickingText = $derived($t('coopPrepPicking'));
  const waveNo = $derived(Math.min(game.wave + 1, game.waves));
  const me = $derived(crew.find((c) => c.seat === seat) ?? null);

  /** Вкладки правой страницы. Цифра на вкладке — сколько выборов ещё не сделано. */
  /** Правая страница прокручивается: пока внизу есть непоказанное, над нижней панелью видны затухание и стрелка. */
  let pg = $state<HTMLElement | null>(null);
  let more = $state(false);
  function measure() {
    if (!pg) return;
    more = pg.scrollHeight - pg.clientHeight - pg.scrollTop > 60;
  }
  $effect(() => {
    const el = pg;
    if (!el) return;
    measure();
    const ro = new ResizeObserver(measure);
    ro.observe(el);
    const mo = new MutationObserver(measure);
    mo.observe(el, { childList: true, subtree: true });
    el.addEventListener('scroll', measure, { passive: true });
    return () => {
      ro.disconnect();
      mo.disconnect();
      el.removeEventListener('scroll', measure);
    };
  });
  function scrollDown() {
    pg?.scrollBy({ top: Math.round(pg.clientHeight * 0.8), behavior: matchMedia('(prefers-reduced-motion: reduce)').matches ? 'auto' : 'smooth' });
  }

  type Tab = 'pick' | 'shop' | 'arms' | 'services' | 'lands';
  const upgradePicks = $derived(fighter && (fighter.points > 0 || (game.freePoints ?? 0) > 0) && fighter.menu?.length ? 1 : 0);
  const pickCount = $derived((game.offer.length ? 1 : 0) + upgradePicks);
  let chosen = $state<Tab | null>(null);
  /** Без выбора человека открыта первая вкладка с невыбранным; пустая вкладка уступает магазину. */
  const tab = $derived.by<Tab>(() => {
    const want: Tab = chosen ?? (pickCount > 0 ? 'pick' : game.landPicks > 0 ? 'lands' : 'shop');
    if (want === 'pick' && pickCount === 0) return 'shop';
    if (want === 'lands' && game.landPicks === 0) return 'shop';
    if (want === 'arms' && !(catalog?.weaponsOn && fighter)) return 'shop';
    return want;
  });
  const tabs = $derived<{ id: Tab; name: TranslationKey; count: number }[]>([
    ...(pickCount > 0 ? [{ id: 'pick' as Tab, name: 'defenceRewardsTaken' as TranslationKey, count: pickCount }] : []),
    { id: 'shop', name: 'defenceTabShop', count: 0 },
    ...(catalog?.weaponsOn && fighter ? [{ id: 'arms' as Tab, name: 'defenceTabArms' as TranslationKey, count: 0 }] : []),
    { id: 'services', name: 'coopServices', count: 0 },
    ...(game.landPicks > 0 ? [{ id: 'lands' as Tab, name: 'defenceTabLands' as TranslationKey, count: game.landPicks }] : []),
  ]);

  /** Оружие места: слоты своей карты; покупка и продажа идут за пыль этого места. */
  const armsHeld = $derived(fighter?.weapons ?? []);
  /** Урон оружия для места: пересчитывается при смене набора, пыли и волны. */
  const armsNumbers = $derived.by(() => {
    void armsHeld.length;
    void game.dust;
    void game.wave;
    return weaponNumbers(seat);
  });
  const armsSlots = $derived(fighter?.card.weaponSlots || catalog?.weaponSlots || 2);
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
    const back = swap === null ? 0 : weaponValue(seat, swap);
    if (game.dust + back < price) return $t('defenceNoDust');
    return null;
  }

  /** Значок карточки: по корню названия награды или предмета. */
  const ICONS: Record<string, string> = {
    sword: 'M14.5 4 20 4 20 9.5 9 20.5 3.5 20.5 3.5 15zM13 11l-2 2M6 17l-2 2',
    shield: 'M12 3 4.5 6v5.5c0 4.5 3 7.7 7.5 9.5 4.5-1.8 7.5-5 7.5-9.5V6z',
    heart: 'M12 20S4 14.8 4 9.2A4.2 4.2 0 0 1 12 7.4a4.2 4.2 0 0 1 8 1.8C20 14.8 12 20 12 20z',
    bolt: 'M13 3 5 13.5h6L10 21l8-10.5h-6z',
    reach: 'M4 12h14M13 6l6 6-6 6',
    wrench: 'M14.5 6.5a4 4 0 0 0-5 5L4 17l3 3 5.5-5.5a4 4 0 0 0 5-5l-2.5 2.5-2.5-.5-.5-2.5z',
    eye: 'M2.5 12S6 5.5 12 5.5 21.5 12 21.5 12 18 18.5 12 18.5 2.5 12 2.5 12zM12 9.5a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5z',
    land: 'M4 7l8-3.5L20 7v10l-8 3.5L4 17zM4 7l8 3.5L20 7M12 10.5V20.5',
    star: 'M12 3.5l2.6 5.4 5.9.8-4.3 4.1 1 5.9L12 16.9 6.8 19.7l1-5.9L3.5 9.7l5.9-.8z',
  };
  function iconOf(key: string): string {
    const k = key.toLowerCase();
    if (/damage|sword|weapon|strike/.test(k)) return ICONS.sword;
    if (/armor|shield|ward|defen/.test(k)) return ICONS.shield;
    if (/heal|health|life|mend/.test(k)) return ICONS.heart;
    if (/speed|quick|fast|haste/.test(k)) return ICONS.bolt;
    if (/reach|range|far/.test(k)) return ICONS.reach;
    if (/repair|work|fix/.test(k)) return ICONS.wrench;
    if (/insight|eye|sight/.test(k)) return ICONS.eye;
    if (/land|ground|field/.test(k)) return ICONS.land;
    return ICONS.star;
  }
</script>

{#snippet seatBody(c: PrepSeat)}
  <span class="pt" style:background-image={c.art ? `url(${c.art})` : undefined}>{#if !c.art}{c.name.slice(0, 1)}{/if}</span>
  <span class="nm">
    <b>{c.name}</b>
    <i class="hp" aria-hidden="true"><u class:ok={c.hpPct > 60} class:low={c.hpPct <= 30} style:width={`${c.hpPct}%`}></u></i>
    <small>{c.hpText}</small>
  </span>
  {#if c.picking}<em class="chip wait">{pickingText}</em>{/if}
{/snippet}

{#snippet ico(key: string)}
  <svg class="gl" viewBox="0 0 24 24" aria-hidden="true"><path d={iconOf(key)} /></svg>
{/snippet}

{#if !half}
<div class="pg left" aria-label={$t('coopPrepTitle')}>
  <p class="kicker">{$t('coopPrepTitle')} · {$t('coopPrepBefore').replace('{n}', String(waveNo)).replace('{total}', String(game.waves))}</p>
  <h2>{work.title}</h2>

  <h3>{$t('coopPrepCrew')}</h3>
  <ul class="party">
    {#each crew as c (c.seat)}
      {@const here = c.seat === seat}
      <li class:here class:mine={c.mine}>
        {#if c.mine}
          <button type="button" class="who" aria-pressed={here} onclick={() => onselect?.(c.seat)}>{@render seatBody(c)}</button>
        {:else}
          <div class="who">{@render seatBody(c)}</div>
        {/if}
        {#if !here && allies.some((a) => a.seat === c.seat)}
          <div class="give" role="group" aria-label={`${$t('coopGift')}: ${c.name}`}>
            <span>{$t('coopGift')}</span>
            {#each AMOUNTS as n (n)}
              <button type="button" class="mini" disabled={game.dust < n} onclick={() => onsend({ type: 'gift', to: c.seat, amount: n })}>{n}</button>
            {/each}
          </div>
        {/if}
      </li>
    {/each}
    <li class="workrow">
      <div class="who">
        <span class="pt" style:background-image={work.pic ? `url(${work.pic})` : undefined}></span>
        <span class="nm">
          <b>{$t('coopWork')}</b>
          <i class="hp" aria-hidden="true"><u class="ok" style:width={`${workPct}%`}></u></i>
          <small>{game.work.hp} / {game.work.maxHp}</small>
        </span>
      </div>
    </li>
  </ul>

</div>
{/if}

<div class="pg right" class:half bind:this={pg}>
  <div class="head">
    {#if me}
      <span class="pt sm" style:background-image={me.art ? `url(${me.art})` : undefined}>{#if !me.art}{me.name.slice(0, 1)}{/if}</span>
      <span class="nm">
        <b>{me.name}</b>
        <i class="hp" aria-hidden="true"><u class:ok={me.hpPct > 60} class:low={me.hpPct <= 30} style:width={`${me.hpPct}%`}></u></i>
      </span>
      <small class="hpn">{me.hpText}</small>
      {#if me.picking}<em class="chip wait">{pickingText}</em>{/if}
    {/if}
    <div class="purse" aria-label={$t('defenceDust')}>
      <svg class="coin" viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="10" /><circle cx="12" cy="12" r="6.2" /></svg>
      <b>{game.dust}</b>
      <span>{$t('defenceDust')}</span>
    </div>
  </div>
  <div class="split">
    <div class="rail" role="tablist" aria-orientation="vertical">
      {#each tabs as tb (tb.id)}
        <button type="button" role="tab" class="tabbtn" class:on={tab === tb.id} aria-selected={tab === tb.id} onclick={() => (chosen = tb.id)}>
          {$t(tb.name)}{#if tb.count > 0}<span class="badge">{tb.count}</span>{/if}
        </button>
      {/each}
      {#if half}
        {#each allies as c (c.seat)}
          <div class="give" role="group" aria-label={`${$t('coopGift')}: ${c.name}`}>
            <span>{$t('coopGift')} · {c.name}</span>
            <span class="amounts">
              {#each AMOUNTS as n (n)}
                <button type="button" class="mini" disabled={game.dust < n} onclick={() => onsend({ type: 'gift', to: c.seat, amount: n })}>{n}</button>
              {/each}
            </span>
          </div>
        {/each}
      {/if}
    </div>
    <div class="content">

  {#if tab === 'pick' && game.offer.length}
    <h3>{$t('defenceRewardHeading')}</h3>
    <div class="tiles three">
      {#each game.offer as r, i (i)}
        <button type="button" class="tile pick" onclick={() => onsend({ type: 'reward', index: i })}>
          {@render ico(r)}
          <strong>{$t(REWARD_KEY[r])}</strong>
          <span>{$t(REWARD_TEXT_KEY[r])}</span>
        </button>
      {/each}
    </div>
  {/if}

  {#if tab === 'shop' && game.shop.length}
    <h3>{$t('defenceTabShop')}</h3>
    <div class="tiles">
      {#each game.shop as item, i (i)}
        {@const p = price(item)}
        <button type="button" class="tile" class:no={game.dust < p} disabled={game.dust < p} onclick={() => onsend({ type: 'buy', index: i })}>
          {@render ico(item)}
          <strong>{$t(itemKey(item))}</strong>
          <span>{$t(itemTextKey(item))}</span>
          <em class="price">{cost(p)}</em>
          {#if lack(p)}<small class="need">{lack(p)}</small>{/if}
        </button>
      {/each}
    </div>
  {/if}

  {#if tab === 'shop' && !game.shop.length}
    <p class="note">{game.wave === 0 ? $t('defenceShopAfterWave') : $t('defenceShopEmpty')}</p>
  {/if}

  {#if tab === 'arms' && catalog?.weaponsOn && fighter}
    <h3>{$t('defenceTabArms')}</h3>
    <WeaponGrid
      offers={catalog.weapons}
      held={armsHeld}
      numbers={armsNumbers}
      slots={armsSlots}
      dust={game.dust}
      busy={false}
      why={(w) => armsWhy(w.kind, w.price, w.sealed, w.from)}
      swapOf={armsReplace}
      sellValue={(i) => weaponValue(seat, i)}
      onbuy={(kind, swap) => onsend({ type: 'buyWeapon', kind, slot: seat, ...(swap === null ? {} : { replace: swap }) })}
      onsell={(i) => onsend({ type: 'sellWeapon', slot: seat, index: i })}
      ondiscard={(i) => onsend({ type: 'discardWeapon', slot: seat, index: i })}
    />
  {/if}

  {#if tab === 'pick' && fighter && upgradePicks > 0 && fighter.menu}
    <h3>{$t('defenceUpgradesPick')}</h3>
    <div class="tiles three">
      {#each fighter.menu as up, i (i)}
        <button type="button" class="tile pick" onclick={() => onsend({ type: 'pick', slot: seat, index: i })}>
          {@render ico(up)}
          <strong>{$t(upName(up))}</strong>
          <span>{$t(`${upName(up)}Text` as TranslationKey)}</span>
        </button>
      {/each}
    </div>
  {/if}

  {#if tab === 'services'}
  <h3>{$t('coopServices')}</h3>
  <div class="tiles">
    <button type="button" class="tile" class:no={!catalog || nobodyHurt || game.dust < (catalog?.heal ?? 0)} disabled={!catalog || nobodyHurt || game.dust < (catalog?.heal ?? 0)} onclick={() => onsend({ type: 'heal' })}>
      {@render ico('heal')}
      <strong>{$t('coopHealOwn')}</strong>
      <em class="price">{cost(catalog?.heal ?? 0)}</em>
      {#if !nobodyHurt && lack(catalog?.heal ?? 0)}<small class="need">{lack(catalog?.heal ?? 0)}</small>{/if}
    </button>
    <button type="button" class="tile" class:no={!catalog || workWhole || game.dust < repairCost} disabled={!catalog || workWhole || game.dust < repairCost} onclick={() => onsend({ type: 'repair' })}>
      {@render ico('repair')}
      <strong>{$t('defenceRepairWork')}</strong>
      <em class="price">{cost(repairCost)}</em>
      {#if !workWhole && lack(repairCost)}<small class="need">{lack(repairCost)}</small>{/if}
    </button>
  </div>

  {/if}

  {#if tab === 'lands' && game.landPicks > 0}
    <h3>{$t('coopLands').replace('{n}', String(game.landPicks))}</h3>
    <div class="tiles three">
      {#each kinds as k (k)}
        <button type="button" class="tile" class:pick={land === k} aria-pressed={land === k} onclick={() => (land = land === k ? null : k)}>
          {@render ico('land')}
          <strong>{$t(LAND_KEY[k])}</strong>
        </button>
      {/each}
    </div>
    {#if land}
      <p class="note">{$t('coopPrepLandHint')}</p>
      <div class="grid" style:grid-template-columns={`repeat(${COLS}, 1fr)`} role="group" aria-label={$t('coopLandGrid')}>
        {#each Array.from({ length: ROWS * COLS }, (_, n) => n) as n (n)}
          {@const cx = n % COLS}
          {@const cy = Math.floor(n / COLS)}
          <button type="button" class="cell" disabled={!canPlace(cx, cy)} aria-label={`${cx + 1}, ${cy + 1}`} onclick={() => land && onsend({ type: 'place', land, cx, cy })}></button>
        {/each}
      </div>
    {/if}
  {/if}
    </div>
  </div>
</div>

{#if half !== 'a'}
<div class="nav">
  <button type="button" class="btn" onclick={onleave}>{$t('defenceWizBack')}</button>
  <span class="note state">{isOrganizer ? (pending ? $t('coopErrRewards') : '') : $t('coopWaitOrganizer')}</span>
  {#if isOrganizer}
    <button type="button" class="btn primary" disabled={pending} onclick={onnext}>{game.wave === 0 ? $t('coopPrepStart') : $t('defenceNextWave')}</button>
  {/if}
</div>
{/if}

{#if more}
  <div class="fade" class:la={half === 'a'} aria-hidden="true"></div>
  <button type="button" class="more" class:la={half === 'a'} aria-label={$t('defenceScrollMore')} title={$t('defenceScrollMore')} onclick={scrollDown}>
    <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 9l6 6 6-6" /></svg>
  </button>
{/if}

<style>
  .party { list-style: none; margin: 0; padding: 0; display: grid; grid-template-columns: minmax(0, 1fr); gap: 0.45rem; }
  .party li { display: grid; grid-template-columns: minmax(0, 1fr); gap: 0.3rem; min-width: 0; }
  .who { display: flex; align-items: center; gap: 0.8rem; width: 100%; padding: 0.55rem 0.7rem; border: 2px solid #d8c6b1; background: #fffaf2; color: inherit; font: inherit; text-align: left; }
  button.who { cursor: pointer; }
  button.who:hover { border-color: #c65f3c; }
  .here .who { border-color: #c65f3c; background: #f6e6d6; }
  .pt { flex: none; width: 4.4rem; aspect-ratio: 4 / 5; background: #e4d6bf center / cover no-repeat; border: 1px solid #d8c6b1; display: grid; place-items: center; font-family: Georgia, serif; font-size: 1.3rem; color: #6f3b24; }
  .nm { display: grid; gap: 0.15rem; min-width: 0; flex: 1; }
  .nm b { font-family: Georgia, 'Fraunces', serif; font-weight: 400; font-size: 1.1rem; line-height: 1.15; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .nm small { font-size: 0.82rem; color: #6f3b24; }
  .hp { display: block; height: 0.6rem; background: #e4d6bf; border-radius: 3px; overflow: hidden; }
  .hp u { display: block; height: 100%; background: #c9a23a; text-decoration: none; transition: width 0.3s; }
  .hp u.ok { background: #5f8a3a; }
  .hp u.low { background: #b0392b; }
  .chip { flex: none; font-style: normal; font-size: 0.66rem; letter-spacing: 0.06em; text-transform: uppercase; padding: 0.1rem 0.45rem; border: 1px solid #c9a23a; color: #8a6a10; }
  .give { display: flex; align-items: center; gap: 0.4rem; padding-left: 0.2rem; font-size: 0.78rem; color: #6f3b24; }
  .give span { margin-right: 0.2rem; font-size: 0.8rem; }
  .mini { min-width: 2.4rem; padding: 0.25rem 0.55rem; background: #fffaf2; border: 1px solid #d8c6b1; font: inherit; font-size: 0.85rem; color: inherit; cursor: pointer; }
  .mini:hover:not(:disabled) { border-color: #c65f3c; background: #f6e6d6; }
  .mini:disabled { opacity: 0.45; cursor: not-allowed; }

  .purse { flex: none; margin-left: auto; display: flex; align-items: center; gap: 0.4rem; padding: 0.15rem 0.6rem; background: #f6e6d6; border: 2px solid #c65f3c; }
  .purse b { font-family: Georgia, 'Fraunces', serif; font-weight: 400; font-size: 1.3rem; line-height: 1; }
  .purse span { font-size: 0.7rem; letter-spacing: 0.1em; text-transform: uppercase; color: #6f3b24; }
  .head { display: flex; align-items: center; gap: 0.6rem; min-width: 0; }
  .head .nm { flex: 1; }
  .head .nm b { font-size: 1rem; }
  .head .hpn { flex: none; font-size: 0.82rem; color: #6f3b24; }
  .pt.sm { width: 2.4rem; font-size: 1rem; }
  .split { display: flex; align-items: flex-start; gap: 0.7rem; min-width: 0; }
  .rail { position: sticky; top: 0; flex: none; width: 7.4rem; display: flex; flex-direction: column; gap: 0.2rem; padding-right: 0.5rem; border-right: 2px solid #d8c6b1; }
  .content { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 0.45rem; }
  .rail .give span:first-child { font-size: 0.72rem; line-height: 1.25; }
  .rail .give { flex-direction: column; align-items: flex-start; gap: 0.2rem; margin-top: 0.5rem; padding: 0.4rem 0 0; border-top: 1px solid #d8c6b1; }
  .rail .give .amounts { display: flex; gap: 0.2rem; }
  .rail .mini { min-width: 1.8rem; padding: 0.15rem 0.3rem; font-size: 0.8rem; }
  .tabbtn { display: flex; align-items: center; justify-content: space-between; gap: 0.3rem; padding: 0.4rem 0.5rem; margin-right: -2px; font-family: Georgia, 'Fraunces', serif; font-size: 0.95rem; color: #6f3b24; background: transparent; border: 2px solid transparent; border-right: 0; cursor: pointer; text-align: left; }
  .tabbtn:hover { background: #f1e6d4; }
  .tabbtn.on { background: #fffaf2; border-color: #d8c6b1; color: #34251c; border-right: 2px solid #fffaf2; }
  .tabbtn:focus-visible { outline: 3px solid #c65f3c; outline-offset: 2px; }
  .badge { min-width: 1.3rem; padding: 0 0.4rem; border-radius: 999px; background: #c65f3c; color: #f8f1e7; font-family: system-ui, sans-serif; font-size: 0.74rem; line-height: 1.3rem; text-align: center; }
  .coin { width: 1.9rem; height: 1.9rem; fill: #c65f3c; stroke: #6f3b24; stroke-width: 1.2; }
  .coin circle:last-child { fill: none; stroke: #f8f1e7; stroke-width: 1.4; }

  .tiles { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 0.5rem; }
  .tiles.three { grid-template-columns: repeat(3, minmax(0, 1fr)); }
  .tile { position: relative; display: flex; flex-direction: column; align-items: flex-start; gap: 0.2rem; padding: 0.6rem 0.65rem; text-align: left; background: #fffaf2; border: 2px solid #d8c6b1; color: #34251c; font: inherit; cursor: pointer; transition: transform 0.12s, border-color 0.12s; }
  .tile:hover:not(:disabled) { border-color: #c65f3c; transform: translateY(-2px); }
  .tile:focus-visible { outline: 3px solid #c65f3c; outline-offset: 2px; }
  .tile.pick { border-color: #c65f3c; background: #f6e6d6; }
  .tile.no { opacity: 0.55; cursor: not-allowed; }
  .tile strong { font-family: Georgia, 'Fraunces', serif; font-weight: 400; font-size: 1.05rem; line-height: 1.15; }
  .tile span { font-size: 0.82rem; color: #6f5646; line-height: 1.3; }
  .price { margin-top: 0.15rem; font-style: normal; font-size: 0.72rem; letter-spacing: 0.04em; padding: 0.05rem 0.5rem; background: #c65f3c; color: #f8f1e7; }
  .tile.no .price { background: #8a6a55; }
  .need { font-size: 0.72rem; color: #8a6a55; }
  .gl { width: 1.7rem; height: 1.7rem; fill: none; stroke: #6f3b24; stroke-width: 1.5; stroke-linejoin: round; stroke-linecap: round; margin-bottom: 0.1rem; }
  .tile.pick .gl { stroke: #c65f3c; }

  .arms { list-style: none; margin: 0 0 0.5rem; padding: 0; display: grid; gap: 0.35rem; }
  .arms li { display: flex; flex-wrap: wrap; align-items: center; gap: 0.5rem; padding: 0.4rem 0.6rem; background: #fffaf2; border: 1px solid #d8c6b1; }
  .arms li strong { font-family: Georgia, 'Fraunces', serif; font-weight: 400; }
  .arms li span { flex: 1; font-size: 0.76rem; color: #6f5646; }
  .arms li.free { color: #8a6a55; border-style: dashed; }
  .state { flex: 1; align-self: center; text-align: center; font-size: 0.76rem; line-height: 1.25; }
  .fade, .more { display: none; }
  @media (min-width: 52.01rem) {
    .fade { display: block; position: absolute; left: 50%; right: 0; bottom: 5.2rem; height: 3.2rem; z-index: 3; pointer-events: none; background: linear-gradient(to bottom, rgba(248, 241, 231, 0), #f8f1e7); }
    .more { display: grid; place-items: center; position: absolute; left: 75%; bottom: 5.7rem; z-index: 4; width: 2.5rem; height: 2.5rem; margin-left: -1.25rem; padding: 0; border-radius: 50%; background: #fffaf2; border: 2px solid #c65f3c; color: #c65f3c; cursor: pointer; box-shadow: 0 0.2rem 0.6rem rgba(52, 37, 28, 0.25); animation: more-bob 1.6s ease-in-out infinite; }
    .more:hover { background: #c65f3c; color: #fffaf2; }
    .more:focus-visible { outline: 3px solid #6f3b24; outline-offset: 2px; }
    .more svg { width: 1.4rem; height: 1.4rem; fill: none; stroke: currentColor; stroke-width: 2.4; stroke-linecap: round; stroke-linejoin: round; }
  }
  .fade.la { left: 0; right: 50%; }
  .more.la { left: 25%; }
  .pg.half { padding: 0.7rem 0.9rem 4.6rem; }
  @keyframes more-bob { 0%, 100% { transform: translateY(0); } 50% { transform: translateY(3px); } }
  @media (prefers-reduced-motion: reduce) { .more { animation: none; } }
  .grid { display: grid; gap: 2px; margin-top: 0.4rem; max-width: 30rem; }
  .cell { aspect-ratio: 1; border: 1px solid #d8c6b1; background: #fffaf2; cursor: pointer; padding: 0; }
  .cell:disabled { background: #e9ddcb; cursor: not-allowed; }
  .cell:hover:not(:disabled) { background: #f4d8cc; }

  @media (max-width: 34rem) {
    .who { flex-wrap: wrap; }
    .chip { margin-left: 5.2rem; }
    .give { flex-wrap: wrap; }
    .split { flex-direction: column; }
    .rail { position: static; width: auto; flex-direction: row; flex-wrap: wrap; padding: 0 0 0.3rem; border-right: 0; border-bottom: 2px solid #d8c6b1; }
    .tabbtn { padding: 0.45rem 0.4rem; font-size: 0.8rem; gap: 0.2rem; margin: 0 0 -2px; border: 2px solid transparent; border-bottom: 0; }
    .tabbtn.on { border-bottom: 2px solid #fffaf2; }
    .badge { min-width: 1.1rem; padding: 0 0.25rem; font-size: 0.68rem; line-height: 1.1rem; }
    .nav .state { order: -1; flex-basis: 100%; }
    .nav { flex-wrap: nowrap; flex-direction: row; align-items: center; flex-flow: row wrap; }
    .nav :global(.btn) { white-space: nowrap; padding: 0.5rem 0.8rem; font-size: 0.95rem; }
    .nav :global(.btn.primary) { flex: 1; }
  }
  @media (max-width: 34rem) { .tiles.three { grid-template-columns: repeat(2, minmax(0, 1fr)); } }
  @media (prefers-reduced-motion: reduce) { .tile { transition: none; } }
</style>
