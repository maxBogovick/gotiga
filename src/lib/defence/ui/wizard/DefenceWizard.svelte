<script lang="ts">
  /** Мастер начала партии «Обороны работы»: окно-книга на затемнённой комнате.
   *  Шаги: Режим → Работа → Отряд → Готово. Выбор лежит в `DefenceSession`; шаг и адрес
   *  ведёт страница (`go`). Правил боя здесь нет: что открыто и что можно, решает сервер,
   *  мастер только показывает выбор и отправляет его. */
  import { t } from '$lib/i18n';
  import type { TranslationKey } from '$lib/i18n';
  import { sfx } from '$lib/sfx';
  import BattleModes from '$lib/components/BattleModes.svelte';
  import type { DefenceSession, WizardStep } from '$lib/defence/session.svelte';
  import WizardMode from './WizardMode.svelte';
  import WizardWork from './WizardWork.svelte';
  import WizardSquad from './WizardSquad.svelte';
  import WizardReady from './WizardReady.svelte';
  import WizardResume from './WizardResume.svelte';
  import './wizard.css';

  let { s, loginHref, go }: { s: DefenceSession; loginHref: string; go: (step: WizardStep) => void } = $props();

  const NAME: Record<WizardStep, TranslationKey> = {
    resume: 'defenceWizStepResume',
    mode: 'defenceWizStepMode',
    work: 'defenceWizStepWork',
    squad: 'defenceWizStepSquad',
    ready: 'defenceWizStepReady',
  };

  const reduced = typeof matchMedia !== 'undefined' && matchMedia('(prefers-reduced-motion: reduce)').matches;
  let starting = $state(false);
  const at = $derived(Math.max(0, s.steps.indexOf(s.step)));
  const prev = $derived(s.steps[at - 1]);
  /** Работа пришла ссылкой со страницы работы: шаг «Работа» пропускается вперёд, но остаётся доступным. */
  const next = $derived(s.step === 'mode' && s.linked ? 'squad' : s.steps[at + 1]);
  const ready = $derived(!s.loading && !s.fault && s.home?.enabled && s.works.length > 0);
  const roomPic = $derived(s.home?.images?.room);
  const workPic = $derived(s.chosen?.item.faceImageUrl);

  const move = (step: WizardStep | undefined) => {
    if (!step) return;
    sfx.pick();
    go(step);
  };

  async function begin() {
    if (starting || s.busy || !s.chosen) return;
    sfx.seal();
    starting = true;
    if (!reduced) await new Promise((r) => setTimeout(r, 450));
    await s.startGame();
    starting = false;
  }
</script>

<main class="wiz defence">
  <div class="door">
    <a class="back" href="/battles/etude">‹ {$t('battlesRoomEtude')}</a>
    {#if s.home?.enabled}<BattleModes current="defence" runOpen={s.runOpen} defenceOpen={true} base="/battles/etude" />{/if}
  </div>

  {#if s.loading}
    <p class="quiet">{$t('defenceLoading')}</p>
  {:else if s.fault}
    <p class="fault" role="alert">{s.fault}</p>
  {:else if s.home && !s.home.enabled}
    <p class="quiet">{$t('defenceOff')}</p>
  {:else if !s.works.length}
    <p class="quiet">{$t('defenceNoWork')}</p>
  {:else if ready}
    <div class="room" style:background-image={roomPic ? `url(${roomPic})` : undefined}>
      {#if workPic}<div class="room-work" style:background-image="url({workPic})"></div>{/if}

      <div class="bk">
        <h1 class="kicker">{$t('defenceTitle')}</h1>
        <ol class="rib" aria-label={$t('defenceWizStepsLabel')}>
          {#each s.steps as st, i (st)}
            <li class:now={st === s.step} class:past={i < at}>
              <button type="button" aria-current={st === s.step ? 'step' : undefined} disabled={s.step === 'resume' && st !== 'resume'} onclick={() => move(st)}>
                {i + 1}<span class="t">&nbsp;{$t(NAME[st])}</span>
              </button>
            </li>
          {/each}
        </ol>

        {#key s.step}
          {#if s.step === 'resume'}
            <WizardResume {s} ongo={() => go('mode')} />
          {:else if s.step === 'mode'}
            <WizardMode {s} {loginHref} />
          {:else if s.step === 'work'}
            <WizardWork {s} />
          {:else if s.step === 'squad'}
            <WizardSquad {s} {loginHref} />
          {:else}
            <WizardReady {s} />
          {/if}
        {/key}

        {#if s.step !== 'resume'}
          <div class="nav">
            <button type="button" class="btn" disabled={!prev} onclick={() => move(prev)}>{$t('defenceWizBack')}</button>
            {#if s.step === 'ready'}
              <button type="button" class="btn primary" disabled={s.busy || starting || !s.chosen} onclick={begin}>{$t('defenceStart')}</button>
            {:else}
              <button type="button" class="btn primary" onclick={() => move(next)}>{$t('defenceWizNext')}</button>
            {/if}
          </div>
        {/if}
      </div>
    </div>
  {/if}
</main>

{#if starting}<div class="wiz-curtain" aria-hidden="true">{$t('defenceWizStarting')}</div>{/if}
