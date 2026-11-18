<script lang="ts">
  // Вкладка «Рубильник и числа» (§ 32). Черновик живёт здесь и не попадает на
  // сервер, пока не нажато «Сохранить»; другие вкладки его не затрагивают.
  import { t } from '$lib/i18n';
  import type { BattleCard } from '$lib/types/api';

  export type Basic = { enabled: boolean; dailyDustCap: number; guestWaves: number; cameraZoom: number; shakePercent: number; guestCards: string[]; protocol: boolean; hardOpen: boolean; coopEnabled: boolean };

  let {
    draft = $bindable(),
    saved,
    cards,
    busy,
    onsave,
  }: { draft: Basic; saved: Basic; cards: BattleCard[]; busy: boolean; onsave: () => void } = $props();

  const dirty = $derived(JSON.stringify(draft) !== JSON.stringify(saved));
  const flips = $derived(draft.enabled !== saved.enabled);
  const ROLES = ['adminDefenceGuestHero', 'adminDefenceGuestHelper1', 'adminDefenceGuestHelper2'] as const;

  function pick(i: number, slug: string) {
    const next = [...draft.guestCards];
    next[i] = slug;
    draft.guestCards = next.filter(Boolean);
  }
  const revert = () => (draft = { ...saved, guestCards: [...saved.guestCards] });
</script>

<div class="form">
  <p class="now" class:on={saved.enabled}>{saved.enabled ? $t('adminDefenceNowOn') : $t('adminDefenceNowOff')}</p>

  <label class="check">
    <input type="checkbox" bind:checked={draft.enabled} />
    <span><strong>{$t('adminDefenceEnabled')}</strong> — {$t('adminDefenceEnabledText')}</span>
  </label>

  <label class="check">
    <input type="checkbox" bind:checked={draft.protocol} />
    <span><strong>{$t('adminDefenceProtocolOnLabel')}</strong> — {$t('adminDefenceProtocolOnText')}</span>
  </label>

  <label class="check">
    <input type="checkbox" bind:checked={draft.hardOpen} />
    <span><strong>{$t('adminDefenceHardOpenLabel')}</strong> — {$t('adminDefenceHardOpenText')}</span>
  </label>

  <label class="check">
    <input type="checkbox" bind:checked={draft.coopEnabled} />
    <span><strong>{$t('adminDefenceCoopOnLabel')}</strong> — {$t('adminDefenceCoopOnText')}</span>
  </label>

  <label class="num">
    <span>{$t('adminDefenceDailyCap')}</span>
    <span class="in"><input type="number" min="0" max="10000" bind:value={draft.dailyDustCap} /> <em>{$t('adminDefenceDustUnit')}</em></span>
  </label>

  <label class="num">
    <span>{$t('adminDefenceGuestWaves')}</span>
    <span class="in"><input type="number" min="1" max="5" bind:value={draft.guestWaves} /> <em>{$t('adminDefenceGuestWavesOf')}</em></span>
  </label>

  <label class="num">
    <span>{$t('adminDefenceCameraZoom')}</span>
    <span class="in"><input type="range" min="40" max="200" step="5" bind:value={draft.cameraZoom} /> <input type="number" min="40" max="200" step="5" bind:value={draft.cameraZoom} /> <em>%</em></span>
    <small>{$t('adminDefenceCameraZoomText')}</small>
  </label>

  <label class="num">
    <span>{$t('adminDefenceShake')}</span>
    <span class="in"><input type="range" min="0" max="100" step="5" bind:value={draft.shakePercent} /> <input type="number" min="0" max="100" step="5" bind:value={draft.shakePercent} /> <em>%</em></span>
    <small>{$t('adminDefenceShakeText')}</small>
  </label>

  <fieldset>
    <legend>{$t('adminDefenceGuestCards')}</legend>
    <div class="roles">
      {#each ROLES as role, i (role)}
        <label>
          <span>{$t(role)}</span>
          <select value={draft.guestCards[i] ?? ''} onchange={(e) => pick(i, e.currentTarget.value)}>
            <option value="">—</option>
            {#each cards as c (c.id)}<option value={c.slug}>{c.titleRu || c.slug}</option>{/each}
          </select>
        </label>
      {/each}
    </div>
  </fieldset>

  <div class="bar" class:dirty>
    <button type="button" class="primary" disabled={busy || !dirty} onclick={onsave}>
      {flips ? (draft.enabled ? $t('adminDefenceSaveAndOn') : $t('adminDefenceSaveAndOff')) : $t('adminDefenceSave')}
    </button>
    <button type="button" disabled={!dirty} onclick={revert}>{$t('adminDefenceRevert')}</button>
    {#if dirty}<b class="unsaved">{$t('adminDefenceUnsaved')}</b>{/if}
  </div>
</div>

<style>
  .form {
    display: grid;
    gap: 0.9rem;
    max-width: 38rem;
  }
  .now {
    padding: 0.4rem 0.7rem;
    border-left: 4px solid #b3361c;
    background: #fbeae4;
    font-size: 0.85rem;
  }
  .now.on {
    border-left-color: #4a7a3a;
    background: #eef4e6;
  }
  .check {
    display: flex;
    gap: 0.6rem;
    align-items: flex-start;
  }
  .check input {
    margin-top: 0.25rem;
  }
  .num {
    display: grid;
    gap: 0.25rem;
  }
  .in {
    display: inline-flex;
    gap: 0.5rem;
    align-items: baseline;
  }
  input[type='number'],
  select {
    padding: 0.3rem 0.5rem;
    border: 1px solid #d8c6b1;
    background: #fffaf2;
    border-radius: 0;
  }
  input[type='number'] {
    width: 6.5rem;
  }
  em {
    font-style: normal;
    color: #8a6a55;
    font-size: 0.8rem;
  }
  fieldset {
    display: grid;
    gap: 0.4rem;
    border: 0;
    padding: 0;
  }
  legend {
    margin-bottom: 0.3rem;
  }
  .roles {
    display: flex;
    flex-wrap: wrap;
    gap: 0.6rem;
  }
  .roles label {
    display: grid;
    gap: 0.2rem;
    font-size: 0.75rem;
    color: #8a6a55;
  }
  .roles select {
    min-width: 11rem;
    color: #34251c;
    font-size: 0.85rem;
  }
  .bar {
    display: flex;
    gap: 0.5rem;
    align-items: center;
    padding-top: 0.6rem;
    border-top: 1px solid #eadcc7;
  }
  .bar button {
    padding: 0.4rem 0.9rem;
    border: 1px solid #d8c6b1;
    background: #fffaf2;
    cursor: pointer;
  }
  .bar button.primary {
    background: #6f3b24;
    border-color: #6f3b24;
    color: #f8f1e7;
  }
  .bar button:disabled {
    opacity: 0.4;
    cursor: default;
  }
  .unsaved {
    color: #c65f3c;
    font-size: 0.8rem;
  }
</style>
