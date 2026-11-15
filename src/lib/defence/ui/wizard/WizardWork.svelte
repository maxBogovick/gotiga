<script lang="ts">
  /** Шаг «Работа»: справа плитки, слева выбранная работа крупно и её сведения. */
  import { t, lang } from '$lib/i18n';
  import { sfx } from '$lib/sfx';
  import { workName } from '$lib/workText';
  import type { DefenceSession } from '$lib/defence/session.svelte';
  import { DANGER, MATERIAL_KEY } from '../view';
  import Stamp from './Stamp.svelte';

  let { s }: { s: DefenceSession } = $props();
  const c = $derived(s.chosen);
</script>

<div class="pg left">
  <h2>{$t('defenceWizWorkHeading')}</h2>
  <div class="scene" style:background-image={c?.item.faceImageUrl ? `url(${c.item.faceImageUrl})` : undefined}></div>
  {#if c}
    <h3>{workName(c.item, $lang)}</h3>
    <dl>
      <div><dt>{$t('defenceMaterial')}</dt><dd>{$t(MATERIAL_KEY[c.w.material])}</dd></div>
      <div><dt>{$t('defenceWorkHealth')}</dt><dd>{c.w.health}</dd></div>
      <div><dt>{$t('defenceWorkArmor')}</dt><dd>{c.w.armor}</dd></div>
    </dl>
    <p class="note"><b>{$t('defenceDanger')}:</b> {DANGER[c.w.material].map((k) => $t(k)).join('; ')}</p>
    {#if c.w.wonHard}<p class="note">{$t('defenceWorkDefendedHard')}</p>{:else if c.w.won}<p class="note">{$t('defenceWorkDefended')}</p>{/if}
    {#if (s.hard ? c.w.bestHardStars : c.w.bestStars)}
      <p class="note">{$t(s.hard ? 'profileDefendedHardStars' : 'defenceStarsBest').replace('{n}', String(s.hard ? c.w.bestHardStars : c.w.bestStars))}</p>
    {/if}
  {/if}
</div>

<div class="pg right">
  <p class="sub">{$t('defenceWizWorkLead')}</p>
  <ul class="works">
    {#each s.works as x (x.w.figurineId)}
      {@const on = c?.w.figurineId === x.w.figurineId}
      {@const open = s.workAllowed(x.w)}
      <li>
        <button
          type="button" class="work" class:on aria-pressed={on} disabled={!open} title={open ? undefined : $t('defenceWizWorkNeedWin')}
          onclick={() => { sfx.pick(); s.workId = x.w.figurineId; }}
        >
          <span class="pic" style:background-image={x.item.faceImageUrl ? `url(${x.item.faceImageUrl})` : undefined}></span>
          <span class="cap">{workName(x.item, $lang)}<small>{$t(MATERIAL_KEY[x.w.material])} · {x.w.health}</small></span>
          {#if on}<Stamp />{/if}
        </button>
      </li>
    {/each}
  </ul>
  {#if c && !s.workAllowed(c.w)}<p class="note">{$t('defenceWizWorkNeedWin')}</p>{/if}
</div>
