<script lang="ts">
  // Вкладка «Оружие» (§ 32, TASKS-DEFENCE-WEAPONS.md): рубильник оружия и главные числа
  // (сохраняются как числа баланса, с записью в историю), число слотов у каждой карты
  // (сохраняется в настройках). Числа каждого оружия — во вкладке «Баланс», группа «Оружие».
  import { onMount } from 'svelte';
  import { t, lang } from '$lib/i18n';
  import { api, ApiError } from '$lib/api';
  import type { BalanceNumbers } from '$lib/defence/types';
  import type { BattleCard } from '$lib/types/api';
  import { BALANCE_LABELS } from './balanceLabels';

  let {
    cards,
    cardWeaponSlots,
    busy,
    onsaveslots,
    flash,
  }: {
    cards: BattleCard[];
    cardWeaponSlots: Record<string, number>;
    busy: boolean;
    onsaveslots: (slots: Record<string, number>) => Promise<boolean>;
    flash: (message: string, ms?: number) => void;
  } = $props();

  /** Главные числа оружия: путь в группе `weapons`. */
  const MAIN = ['slots', 'dropSmall', 'dropBig', 'dropPity', 'dropPityMax', 'dropLife', 'dropHold', 'pickupReach', 'levelDamage'] as const;

  let balance = $state<BalanceNumbers | null>(null);
  let draft = $state<Record<string, number>>({});
  let saved = $state<Record<string, number>>({});
  let working = $state(false);
  let slots = $state<Record<string, number>>({ ...cardWeaponSlots });

  const ru = $derived($lang === 'ru' || $lang === 'uk');
  const labelOf = (key: string) => {
    const l = BALANCE_LABELS[`weapons.${key}`];
    return l ? (ru ? l.ru : l.en) : key;
  };
  const changed = $derived(['on', ...MAIN].some((k) => draft[k] !== saved[k]));
  const slotsChanged = $derived(JSON.stringify(slots) !== JSON.stringify(cardWeaponSlots));

  async function load() {
    try {
      const view = await api.adminGetDefenceBalance();
      balance = view.balance;
      const w = balance.weapons ?? {};
      const pick: Record<string, number> = {};
      for (const k of ['on', ...MAIN]) pick[k] = w[k] ?? 0;
      draft = { ...pick };
      saved = { ...pick };
    } catch (err) {
      flash(err instanceof ApiError ? err.message : String(err));
    }
  }
  onMount(load);

  async function saveNumbers() {
    if (!balance || working) return;
    working = true;
    try {
      const next: BalanceNumbers = { ...balance, weapons: { ...(balance.weapons ?? {}), ...draft } };
      await api.adminSaveDefenceBalance(next, $t('adminWeaponsNote'));
      await load();
      flash($t('adminBalSaved'));
    } catch (err) {
      flash(err instanceof ApiError ? err.message : String(err));
    }
    working = false;
  }

  function setSlots(slug: string, n: number) {
    const next = { ...slots };
    if (n >= 1 && n <= 4) next[slug] = n;
    else delete next[slug];
    slots = next;
  }

  async function saveSlots() {
    if (await onsaveslots({ ...slots })) slots = { ...cardWeaponSlots, ...slots };
  }
</script>

<div class="form">
  <p>{$t('adminWeaponsIntro')}</p>

  <label class="check">
    <input type="checkbox" checked={draft.on === 1} onchange={(e) => (draft.on = e.currentTarget.checked ? 1 : 0)} />
    <span><strong>{$t('adminWeaponsEnable')}</strong> — {$t('adminWeaponsEnableText')}</span>
  </label>

  <fieldset>
    <legend>{$t('adminWeaponsNumbers')}</legend>
    {#each MAIN as key (key)}
      <label class="num">
        <span>{labelOf(key)}</span>
        <span class="in"><input type="number" bind:value={draft[key]} /></span>
      </label>
    {/each}
    <p class="hint">{$t('adminWeaponsMore')}</p>
    <button type="button" disabled={!changed || working || busy} onclick={saveNumbers}>{$t('adminWeaponsSave')}</button>
  </fieldset>

  <fieldset>
    <legend>{$t('adminWeaponsSlots')}</legend>
    <p class="hint">{$t('adminWeaponsSlotsText')}</p>
    <div class="cards">
      {#each cards as c (c.id)}
        <label>
          <span>{c.titleRu || c.slug}</span>
          <select value={slots[c.slug] ?? 0} onchange={(e) => setSlots(c.slug, Number(e.currentTarget.value))}>
            <option value={0}>{$t('adminWeaponsDefault')}</option>
            {#each [1, 2, 3, 4] as n (n)}<option value={n}>{n}</option>{/each}
          </select>
        </label>
      {/each}
    </div>
    <button type="button" disabled={!slotsChanged || busy} onclick={saveSlots}>{$t('adminWeaponsSave')}</button>
  </fieldset>
</div>

<style>
  .form {
    display: grid;
    gap: 1rem;
  }
  fieldset {
    border: 1px solid #d8c6b1;
    padding: 0.75rem;
    display: grid;
    gap: 0.5rem;
  }
  legend {
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.12em;
    padding: 0 0.4rem;
  }
  .check {
    display: flex;
    gap: 0.5rem;
    align-items: flex-start;
  }
  .num {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 8rem;
    gap: 0.6rem;
    align-items: center;
  }
  .num input,
  select {
    width: 100%;
    border: 1px solid #d8c6b1;
    background: #fffaf2;
    padding: 0.2rem 0.4rem;
  }
  .cards {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(14rem, 1fr));
    gap: 0.5rem 1rem;
  }
  .cards label {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 6rem;
    gap: 0.4rem;
    align-items: center;
  }
  .hint {
    color: #6f3b24;
    font-size: 12px;
  }
  button {
    justify-self: start;
    border: 1px solid #34251c;
    padding: 0.25rem 0.9rem;
    background: #34251c;
    color: #f8f1e7;
  }
  button:disabled {
    opacity: 0.4;
  }
</style>
