<script lang="ts">
  /** Первый экран при открытой партии: продолжить или начать новую. */
  import { t, lang } from '$lib/i18n';
  import { workName } from '$lib/workText';
  import type { DefenceSession } from '$lib/defence/session.svelte';

  let { s, ongo }: { s: DefenceSession; ongo: () => void } = $props();

  const work = $derived(s.works.find((x) => x.w.figurineId === s.openRun?.figurineId));
</script>

<div class="pg left">
  <h2>{$t('defenceWizResumeHeading')}</h2>
  <p class="sub">{$t('defenceOpenRun').replace('{work}', work ? workName(work.item, $lang) : '').replace('{n}', String((s.openRun?.state.wave ?? 0) + 1))}</p>
  <div class="scene" style:background-image={work?.item.faceImageUrl ? `url(${work.item.faceImageUrl})` : undefined}></div>
</div>
<div class="pg right">
  <div class="resume-actions">
    <button type="button" class="btn primary" disabled={s.busy} onclick={s.resume}>{$t('defenceResume')}</button>
    <button type="button" class="btn" onclick={() => { s.chooseFresh(); ongo(); }}>{$t('defenceStartNew')}</button>
    <p class="note">{$t('defenceStartNewNote')}</p>
  </div>
</div>
