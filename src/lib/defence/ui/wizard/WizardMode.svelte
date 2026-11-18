<script lang="ts">
  /** Шаг «Режим»: слева название и картинка выбранного, справа выбор с описанием под каждым пунктом.
   *  Левая страница меняется только от нажатия, не от наведения. */
  import { t } from '$lib/i18n';
  import type { TranslationKey } from '$lib/i18n';
  import { sfx } from '$lib/sfx';
  import { CONDITIONS } from '$lib/defence/engine';
  import type { DefenceSession } from '$lib/defence/session.svelte';
  import Stamp from './Stamp.svelte';

  let { s, loginHref }: { s: DefenceSession; loginHref: string } = $props();

  const condKey = (c: string) => `defenceCond${c[0].toUpperCase()}${c.slice(1)}` as TranslationKey;
  const pic = $derived(s.chosen?.item.faceImageUrl);

  function mode(hard: boolean) {
    sfx.pick();
    s.setMode(hard, s.endless);
  }
  function toggleEndless() {
    sfx.pick();
    s.setMode(s.hard, !s.endless);
  }
  function shot(c: 'self' | 'auto') {
    sfx.pick();
    s.setShotControl(c);
  }
  function cond(c: (typeof CONDITIONS)[number] | '') {
    sfx.pick();
    s.pickCondition(c);
  }
</script>

<div class="pg left">
  <h2>{$t('defenceWizModeHeading')}</h2>
  <p class="sub">{$t('defenceLead')}</p>
  <div class="scene" style:background-image={pic ? `url(${pic})` : undefined}></div>
{#if s.guest}
    <p class="note">{$t('defenceTrialNote').replace('{n}', String(s.home?.guestWaves ?? 3))} <a href={loginHref}>{$t('defenceSignIn')}</a></p>
{/if}
  <p class="sub"><b>{s.hard ? $t('defenceHard') : $t('defenceModeCalm')}</b>{s.endless ? ` · ${$t('defenceEndless')}` : ''}{s.condition ? ` · ${$t(condKey(s.condition))}` : ''}</p>
</div>

<div class="pg right">
  <h3>{$t('defenceModeLabel')}</h3>
  <div class="row" role="radiogroup" aria-label={$t('defenceModeLabel')}>
    <button type="button" role="radio" aria-checked={!s.hard} class="card" class:on={!s.hard} onclick={() => mode(false)}>
      <strong>{$t('defenceModeCalm')}</strong>
      <small>{$t('defenceWizCalmShort')}</small>
      {#if !s.hard}<Stamp />{/if}
    </button>
    <button type="button" role="radio" aria-checked={s.hard} class="card hardcard" class:on={s.hard} disabled={!s.hardAvailable} onclick={() => mode(true)}>
      <strong>{$t('defenceHard')}</strong>
      <small>{$t('defenceWizHardShort')}</small>
      {#if s.guest}<span class="lock">{$t('defenceWizLockedGuest')}</span>{:else if !s.hardAvailable}<span class="lock">{$t('defenceModeHardLocked')}</span>{/if}
      {#if s.hard}<Stamp />{/if}
    </button>
  </div>

  <h3>{$t('defenceShotControl')}</h3>
  <div class="chips" role="radiogroup" aria-label={$t('defenceShotControl')}>
    <button type="button" role="radio" aria-checked={s.shotControl === 'self'} class="mini" class:on={s.shotControl === 'self'} onclick={() => shot('self')}>{$t('defenceShotSelf')}</button>
    <button type="button" role="radio" aria-checked={s.shotControl === 'auto'} class="mini" class:on={s.shotControl === 'auto'} onclick={() => shot('auto')}>{$t('defenceShotAuto')}</button>
  </div>
  <p class="note">{$t(s.shotControl === 'auto' ? 'defenceShotAutoText' : 'defenceShotSelfText')}</p>

  {#if s.home?.coopOpen}
    <h3>{$t('coopTitle')}</h3>
    <a class="card" href="/battles/defence/coop">
      <strong>{$t('coopTitle')}</strong>
      <small>{$t('coopIntro')}</small>
    </a>
  {/if}

  <h3>{$t('defenceWizAddons')}</h3>
  <button type="button" class="card" class:on={s.endless} aria-pressed={s.endless} disabled={!s.endlessAvailable} onclick={toggleEndless}>
    <strong>{$t('defenceEndless')}</strong>
    <small>{$t('defenceEndlessText')}</small>
    {#if s.guest}<span class="lock">{$t('defenceWizLockedGuest')}</span>{:else if !s.endlessAvailable}<span class="lock">{$t('defenceWizEndlessLocked')}</span>{/if}
    {#if s.endless}<Stamp />{/if}
  </button>

  <h3>{$t('defenceCondition')}</h3>
  <div class="chips">
    <button type="button" class="mini" class:on={s.condition === ''} disabled={s.guest} onclick={() => cond('')}>{$t('defenceConditionNone')}</button>
    {#each CONDITIONS as c (c)}
      <button type="button" class="mini" class:on={s.condition === c} disabled={s.guest} onclick={() => cond(c)}>{$t(condKey(c))}</button>
    {/each}
  </div>
  <p class="note cond-text" class:reserve={!s.guest}>{s.condition ? $t(`${condKey(s.condition)}Text` as TranslationKey) : ''}</p>
  <button type="button" class="dice" disabled={s.guest} onclick={() => { sfx.pick(); s.randomCondition(); }}>
    <svg viewBox="0 0 24 24" width="18" height="18" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linejoin="round"><rect x="3.5" y="3.5" width="17" height="17" rx="3" /><circle cx="8.5" cy="8.5" r="1.1" fill="currentColor" /><circle cx="15.5" cy="8.5" r="1.1" fill="currentColor" /><circle cx="12" cy="12" r="1.1" fill="currentColor" /><circle cx="8.5" cy="15.5" r="1.1" fill="currentColor" /><circle cx="15.5" cy="15.5" r="1.1" fill="currentColor" /></svg>
    {s.conditionRolled ? $t('defenceWizReroll') : $t('defenceWizDice')}
  </button>
</div>
