<script lang="ts">
  // Ползунок «Громкость музыки»: стоит на каждом экране, где играет музыка.
  import { onMount } from 'svelte';
  import { t } from '$lib/i18n';
  import { musicVolume, setMusicVolume, initMusicVolume } from '$lib/music-volume.svelte';

  onMount(initMusicVolume);
</script>

<label class="vol">
  <span>{$t('defenceMusicVolume')}: {musicVolume.value ? `${musicVolume.value}%` : $t('defenceOffWord')}</span>
  <input
    type="range"
    min="0"
    max="100"
    step="10"
    value={musicVolume.value}
    oninput={(e) => setMusicVolume(Number(e.currentTarget.value))}
    onchange={(e) => e.currentTarget.blur()}
  />
</label>

<style>
  .vol {
    display: inline-flex;
    align-items: center;
    gap: 0.4rem;
    padding: 0.15rem 0.55rem;
    border: 1px solid #d8c6b1;
    border-radius: 0.4rem;
    background: #fffaf2;
    color: #34251c;
    font: inherit;
    font-size: 0.78rem;
    white-space: nowrap;
  }
  .vol input {
    width: 4.5rem;
    margin: 0;
    accent-color: #c65f3c;
    cursor: pointer;
  }
</style>
