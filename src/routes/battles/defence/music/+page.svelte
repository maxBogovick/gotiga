<script lang="ts">
  import MusicVolume from '$lib/defence/ui/MusicVolume.svelte';
  import { onDestroy } from 'svelte';
  import { t, type TranslationKey } from '$lib/i18n';
  import { music } from '$lib/music';
  import { ALL_TRACKS, hasScenes, loadTrackId, saveTrackId, type TrackId } from '$lib/music-tracks';

  const LEVELS = [
    { n: 0, key: 'defenceMusicCalm' },
    { n: 1, key: 'defenceMusicFight' },
    { n: 2, key: 'defenceMusicBoss' },
  ] as const;
  const SCENES = [
    { n: 3, key: 'defenceMusicReward' },
    { n: 4, key: 'defenceMusicPrep' },
    { n: 5, key: 'defenceMusicWin' },
    { n: 6, key: 'defenceMusicLose' },
  ] as const;

  let playing = $state<{ id: TrackId; level: number } | null>(null);
  let chosen = $state<TrackId>(loadTrackId());

  function play(id: TrackId, level: number) {
    if (playing && playing.id === id && playing.level === level) {
      music.stop();
      playing = null;
      return;
    }
    music.setTrack(id);
    music.start({ force: true });
    music.setLevel(level);
    playing = { id, level };
  }

  function choose(id: TrackId) {
    chosen = id;
    saveTrackId(id);
  }

  onDestroy(() => music.stop());
</script>

<svelte:head><title>{$t('defenceMusicListen')}</title></svelte:head>

<main class="listen">
  <h1>{$t('defenceMusicListen')}</h1>
  <p class="volrow"><MusicVolume /></p>
  <ul>
    {#each ALL_TRACKS as tr (tr.id)}
      <li class:chosen={chosen === tr.id}>
        <div class="head">
          <strong>{$t(tr.nameKey as TranslationKey)}</strong>
          <span class="bpm">{tr.bpm}</span>
          <button type="button" class="pick" aria-pressed={chosen === tr.id} onclick={() => choose(tr.id)}>{$t('defenceMusic')}</button>
        </div>
        <div class="levels">
          {#each hasScenes(tr.id) ? [...LEVELS, ...SCENES] : LEVELS as lv (lv.n)}
            {@const on = playing?.id === tr.id && playing.level === lv.n}
            <button type="button" aria-pressed={on} onclick={() => play(tr.id, lv.n)}>
              {on ? $t('defenceMusicStop') : $t('defenceMusicPlay')}: {$t(lv.key)}
            </button>
          {/each}
        </div>
      </li>
    {/each}
  </ul>
</main>

<style>
  .listen { max-width: 40rem; margin: 2rem auto; padding: 0 1rem; color: #34251c; }
  h1 { font-family: Georgia, serif; margin: 0 0 1rem; }
  .volrow { margin: 0 0 1rem; }
  ul { list-style: none; margin: 0; padding: 0; display: grid; gap: 0.75rem; }
  li { border: 1px solid #d8c6b1; border-radius: 6px; padding: 0.75rem 1rem; background: #f8f1e7; }
  li.chosen { border-color: #c65f3c; }
  .head { display: flex; align-items: baseline; gap: 0.75rem; margin-bottom: 0.5rem; }
  .bpm { color: #6f3b24; font-size: 0.85rem; }
  .pick { margin-left: auto; }
  .levels { display: flex; flex-wrap: wrap; gap: 0.5rem; }
  button { font: inherit; padding: 0.35rem 0.8rem; border: 1px solid #d8c6b1; border-radius: 4px; background: transparent; color: inherit; cursor: pointer; }
  button[aria-pressed='true'] { background: #c65f3c; border-color: #c65f3c; color: #fff; }
</style>
