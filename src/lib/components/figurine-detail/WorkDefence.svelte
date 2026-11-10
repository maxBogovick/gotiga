<script lang="ts">
  // «Защитить эту работу»: вход в «Оборону работы» со страницы самой работы.
  // Блок есть, только когда режим включён и автор отобрал эту работу; иначе
  // страница молчит. Защищённая работа сказана словами, без значков и очков.
  //
  // Читается в браузере, а не загрузчиком страницы: страница работы
  // пререндерится, а режим включают и работы отбирают уже после сборки.
  import { onMount } from 'svelte';
  import { t } from '$lib/i18n';
  import { interact } from '$lib/analytics';
  import { authStore } from '$lib/stores/auth.svelte';
  import { loadDefenceWorks, defenceHref, type DefenceWorks } from '$lib/world';

  let { figurineId }: { figurineId: string } = $props();

  let found = $state<DefenceWorks | null>(null);

  onMount(() => {
    loadDefenceWorks(authStore.token)
      .then((w) => (found = w))
      .catch(() => {});
  });

  let work = $derived(found?.enabled ? (found.works.find((w) => w.figurineId === figurineId) ?? null) : null);
</script>

{#if work}
  <section class="wd" aria-labelledby="wd-title">
    <p class="wd-label">{$t('defenceTitle')}</p>
    <h2 id="wd-title" class="wd-title">{$t('worldDefenceTitle')}</h2>
    <p class="wd-text">{$t('worldDefenceText')}</p>
    {#if work.wonHard}
      <p class="wd-won">{$t('worldDefenceWonHard')}</p>
    {:else if work.won}
      <p class="wd-won">{$t('worldDefenceWon')}</p>
    {/if}
    <p class="wd-actions">
      <a class="wd-go" href={defenceHref(figurineId)} onclick={() => interact('world_link', 'work_to_defence')}
        >{$t('worldDefenceGo')} →</a
      >
    </p>
  </section>
{/if}

<style>
  .wd {
    margin: 2.2rem 0 0;
    max-width: 38em;
  }
  .wd-label {
    margin: 0 0 0.5rem;
    font-size: 9px;
    font-weight: 600;
    letter-spacing: 0.18em;
    text-transform: uppercase;
    color: var(--color-ink-tertiary, #8a6a55);
  }
  .wd-title {
    margin: 0 0 0.5rem;
    font-family: 'Cormorant Garamond', Georgia, serif;
    font-size: clamp(22px, 2.4vw, 28px);
    font-weight: 400;
    font-style: italic;
    line-height: 1.2;
    color: var(--color-ink-primary, #34251c);
  }
  .wd-text,
  .wd-won {
    margin: 0 0 0.5rem;
    font-size: 14px;
    line-height: 1.5;
    color: var(--color-ink-secondary, #5b4636);
  }
  .wd-won {
    color: var(--color-ember-deep, #6f3b24);
  }
  .wd-actions {
    margin: 0.7rem 0 0;
  }
  .wd-go {
    font-size: 13px;
    color: var(--color-ember-deep, #6f3b24);
    text-decoration: none;
    border-bottom: 1px solid currentColor;
  }
  .wd-go:hover {
    color: var(--color-ink-primary, #34251c);
  }
</style>
