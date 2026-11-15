<script lang="ts">
  import MusicVolume from '$lib/defence/ui/MusicVolume.svelte';
  /** Итог выигранной волны на весь экран: числа волны, награда из трёх,
   *  отряд, переход к «Подготовке» или к следующей волне. */
  import { t, lang } from '$lib/i18n';
  import BattleChoice from '$lib/components/BattleChoice.svelte';
  import WaxSeal from '$lib/components/WaxSeal.svelte';
  import type { BattleCard } from '$lib/types/api';
  import type { Catalog, DefenceState, OfferKind } from '$lib/defence/engine';
  import LifeBar from './LifeBar.svelte';
  import WorkMarks from './WorkMarks.svelte';
  import { MATERIAL_KEY, REWARD_ICON, REWARD_KEY, REWARD_TEXT_KEY, cardTitle, hpColor } from './view';

  let {
    game,
    summary,
    rating,
    levelNotes,
    workImageSrc,
    markSeed,
    workTitle,
    squadCards,
    busy,
    rewardPick = $bindable(null),
    catalog,
    onleave,
    onreward,
    onmore,
    onremove,
    onprep,
    onnext,
  }: {
    game: DefenceState;
    /** Три числа волны; `null`, если партию вернули с сервера посреди забега. */
    summary: { killed: number; dust: number; lost: number } | null;
    /** Оценка волны: звёзды и три условия. */
    rating: { stars: number; flags: boolean[] } | null;
    levelNotes: string[];
    workImageSrc: string | undefined;
    markSeed: number;
    workTitle: string;
    squadCards: BattleCard[];
    busy: boolean;
    /** Номер выбранной награды, пока не подтверждена. */
    rewardPick: number | null;
    catalog: Catalog | null;
    onleave: () => void;
    onreward: (i: number) => void;
    onmore: (of: OfferKind) => void;
    onremove: (of: OfferKind, index: number) => void;
    onprep: () => void;
    onnext: () => void;
  } = $props();

  const morePrice = $derived((catalog?.more ?? 12) + (catalog?.moreStep ?? 8) * (game.moreUsed ?? 0));
  const removed = $derived((game.bannedRewards?.length ?? 0) + (game.bannedItems?.length ?? 0));
  const removeLeft = $derived(Math.max(0, (catalog?.removeMax ?? 3) - removed));
</script>

<section class="waveend" aria-labelledby="rep-title">
  <header class="repbar">
    <button type="button" class="link" onclick={onleave}>‹ {$t('defenceLeave')}</button>
    <span class="segs" aria-hidden="true">
      {#each { length: game.waves } as _, i (i)}
        <i class:done={i < game.wave} class:boss={(i + 1) % 5 === 0}></i>
      {/each}
    </span>
    <MusicVolume />
    <span class="dust">{$t('defenceDust')}: <strong>{game.dust}</strong></span>
  </header>
  <div class="repbody">
    <div class="repwork">
      <figure class="wesheet">
        <div class="wesheetpic">{#if workImageSrc}<img src={workImageSrc} alt="" />{/if}<WorkMarks stage={game.work.marks} material={game.work.material} seed={markSeed} /></div>
        <figcaption><h3>{workTitle}</h3><span>{$t(MATERIAL_KEY[game.work.material])}</span></figcaption>
      </figure>
      <div class="hpbig" style="--hp:{hpColor(game.work.hp, game.work.maxHp)}" role="img" aria-label="{game.work.hp} / {game.work.maxHp}">
        <span class="fill" style="width:{(100 * game.work.hp) / game.work.maxHp}%"></span>
        <span class="num">{game.work.hp} / {game.work.maxHp}</span>
      </div>
    </div>
    <div class="repmain">
      <div class="reptitle">
        <WaxSeal letter="G" size="3.6rem" />
        <h2 id="rep-title">{$t('defenceWaveCleared').replace('{n}', String(game.wave))}</h2>
      </div>
      {#if summary}
        <div class="wechips">
          <span class="chipx">{summary.killed} {$t('defenceStatKilled')}</span>
          <span class="chipx">+{Math.max(0, summary.dust)} {$t('defenceStatDust')}</span>
          <span class="chipx" class:bad={summary.lost > 0}>{summary.lost > 0 ? '−' : ''}{summary.lost} {$t('defenceStatWork')}</span>
        </div>
      {/if}
      {#if rating}
        <div class="werating" aria-label={$t('defenceRatingTitle')}>
          <span class="stars" aria-hidden="true">{'★'.repeat(rating.stars)}{'☆'.repeat(3 - rating.stars)}</span>
          <ul>
            <li class:ok={rating.flags[0]}>{rating.flags[0] ? '✓' : '·'} {$t('defenceRatingNoDamage')}</li>
            <li class:ok={rating.flags[1]}>{rating.flags[1] ? '✓' : '·'} {$t('defenceRatingStreak').replace('{n}', '8')}</li>
            <li class:ok={rating.flags[2]}>{rating.flags[2] ? '✓' : '·'} {$t('defenceRatingStanding')}</li>
          </ul>
        </div>
      {/if}
      {#each levelNotes as line (line)}<p class="gain">{line}</p>{/each}
      {#if game.offer.length}
        <h3 class="cap">{$t('defenceRewardHeading')}</h3>
        <div class="werewards" role="radiogroup" aria-label={$t('defenceRewardHeading')}>
          {#each game.offer as r, i (r)}
            <BattleChoice
              title={$t(REWARD_KEY[r])}
              text={$t(REWARD_TEXT_KEY[r])}
              path={REWARD_ICON[r]}
              selected={rewardPick === i}
              disabled={busy}
              onclick={() => (rewardPick = i)}
            />
          {/each}
        </div>
        <button type="button" class="primary wetake" disabled={rewardPick === null || busy} onclick={() => rewardPick !== null && onreward(rewardPick)}>
          {$t('defenceRewardTake')}
        </button>
        <div class="wechoice">
          <button type="button" class="link" disabled={busy || game.dust < morePrice} onclick={() => onmore('rewards')}>
            {$t('defenceMore').replace('{n}', String(morePrice))}
          </button>
          <button type="button" class="link" disabled={busy || rewardPick === null || removeLeft === 0} onclick={() => rewardPick !== null && onremove('rewards', rewardPick)}>
            {$t('defenceRemove')}
          </button>
          <small>{$t('defenceRemoveLeft').replace('{n}', String(removeLeft))} · {$t('defenceRemoveHint')}</small>
        </div>
      {:else if game.rewards?.length}
        <p class="taken">{$t('defenceRewardsTaken')}: {game.rewards.map((r) => $t(REWARD_KEY[r])).join(', ')}</p>
      {/if}
      <h3 class="cap">{$t('defenceSquadHeading')}</h3>
      <ul class="repsquad">
        {#each game.squad as f, slot (slot)}
          <li class:down={f.fallen} style="--hp:{hpColor(f.hp, f.maxHp)}">
            <span class="rpic">{#if squadCards[slot]?.artUrl}<img src={squadCards[slot].artUrl} alt="" />{/if}</span>
            <span class="rinfo">
              <b>{cardTitle(squadCards[slot], $lang)}{#if f.points > 0} <em class="pts">{$t('defencePoints').replace('{n}', String(f.points))}</em>{/if}</b>
              <LifeBar {f} />
            </span>
          </li>
        {/each}
      </ul>
      <div class="repfoot">
        <button type="button" class="primary bigprep" disabled={busy || game.offer.length > 0} onclick={onprep}>
          <span>{$t('defencePrepareGo').replace('{n}', String(game.wave + 1))}</span>
          {#if game.squad.some((f) => f.points > 0)}<em>{$t('defencePoints').replace('{n}', String(game.squad.reduce((n, f) => n + f.points, 0)))}</em>{/if}
          {#if game.landPicks > 0}<em>{$t('defenceTabLands')}: {game.landPicks}</em>{/if}
        </button>
        <button type="button" class="link" disabled={busy || game.offer.length > 0} onclick={onnext}>
          {$t('defenceToWave').replace('{n}', String(game.wave + 1))}
        </button>
      </div>
    </div>
  </div>
</section>

<style>
.waveend {
    position: absolute;
    inset: 0;
    margin: 0;
    z-index: 20;
    display: flex;
    flex-direction: column;
    gap: 0.6rem;
    padding: 0.6rem 1.2rem 1rem;
    overflow-y: auto;
    background:
      repeating-linear-gradient(0deg, transparent 0 7rem, rgba(216, 198, 177, 0.45) 7rem calc(7rem + 2px)),
      radial-gradient(ellipse at 40% 35%, #fbf5ea 0, #efe3cf 70%, #e4d3b8 100%);
  }
.repbody {
    flex: 1;
    display: grid;
    grid-template-columns: minmax(0, 5fr) minmax(0, 7fr);
    gap: 2.4rem;
    align-items: center;
    width: 100%;
    max-width: 72rem;
    margin: 0 auto;
  }
.repwork {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 1rem;
  }
.wesheet {
    margin: 0;
    width: min(100%, 26rem, 48dvh);
    padding: 0.9rem;
    border: 1px solid #d8c6b1;
    outline: 1px solid #d8c6b1;
    outline-offset: -0.45rem;
    background: #fbf5ea;
    box-shadow: 0 14px 34px rgba(52, 37, 28, 0.28);
    transform: rotate(-1.2deg);
  }
.werating {
    display: flex;
    align-items: center;
    gap: 0.9rem;
    margin: 0.2rem 0 0.6rem;
  }
.werating .stars {
    font-size: 1.7rem;
    letter-spacing: 0.1em;
    color: #c65f3c;
  }
.werating ul {
    margin: 0;
    padding: 0;
    list-style: none;
    font-size: 0.85rem;
    color: #7a6556;
  }
.werating li.ok {
    color: #34251c;
    font-weight: 600;
  }
.wesheetpic {
    position: relative;
    aspect-ratio: 1;
    background: #2a2018;
  }
.wesheetpic img {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: contain;
  }
.wesheet figcaption {
    padding-top: 0.6rem;
    text-align: center;
  }
.wesheet h3 {
    margin: 0;
    font-family: Georgia, 'Fraunces', serif;
    font-size: 1.2rem;
    font-weight: 600;
  }
.wesheet figcaption span {
    color: #6f3b24;
    font-size: 0.85rem;
  }
.hpbig {
    position: relative;
    width: min(100%, 26rem, 48dvh);
    height: 1.5rem;
    border-radius: 999px;
    background: rgba(52, 37, 28, 0.2);
    overflow: hidden;
  }
.hpbig .fill {
    position: absolute;
    inset: 0 auto 0 0;
    border-radius: 999px;
    background: linear-gradient(to bottom, color-mix(in srgb, var(--hp) 70%, white), var(--hp) 55%, color-mix(in srgb, var(--hp) 80%, black));
  }
.hpbig .num {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    color: #fffaf2;
    font-weight: 700;
    font-variant-numeric: tabular-nums;
    text-shadow: 0 0 3px rgba(0, 0, 0, 0.9);
  }
.repmain {
    display: flex;
    flex-direction: column;
    gap: 0.8rem;
    min-width: 0;
  }
.reptitle {
    display: flex;
    gap: 1rem;
    align-items: center;
  }
.reptitle h2 {
    margin: 0;
    font-family: Georgia, 'Fraunces', serif;
    font-size: 2.1rem;
    font-weight: 600;
  }
.wechips {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
  }
.chipx {
    padding: 0.25rem 0.8rem;
    border: 1px solid #d8c6b1;
    border-radius: 0.6rem;
    background: #fffaf2;
    font-variant-numeric: tabular-nums;
  }
.chipx.bad {
    border-color: #b0392b;
    background: #fbeae4;
  }
.waveend .cap {
    margin: 0.3rem 0 0;
    color: #6f3b24;
    font: 600 0.75rem Inter, system-ui, sans-serif;
    letter-spacing: 0.14em;
    text-transform: uppercase;
  }
.werewards {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 0.7rem;
  }
.wetake {
    align-self: flex-start;
  }
.repfoot {
    display: flex;
    flex-wrap: wrap;
    gap: 1.4rem;
    align-items: center;
    justify-content: space-between;
    margin-top: 0.6rem;
  }
.repfoot .link:disabled {
    opacity: 0.45;
    cursor: default;
  }
@media (max-width: 52rem) {
  .repbody {
          grid-template-columns: 1fr;
          gap: 1rem;
        }
  .wesheet {
          width: min(100%, 14rem);
        }
  .werewards,
    .repsquad {
          grid-template-columns: 1fr;
        }
}
.bigprep {
    display: inline-flex;
    flex-wrap: wrap;
    gap: 0.6rem;
    align-items: center;
    justify-content: center;
    padding: 0.9rem 2.4rem;
    font-size: 1.5rem;
  }
.bigprep em {
    padding: 0.1rem 0.7rem;
    border-radius: 999px;
    background: #c99a2e;
    color: #34251c;
    font: 700 0.8rem Inter, system-ui, sans-serif;
  }
h2 {
  font-family: Georgia, 'Fraunces', serif;
  font-size: 1.2rem;
  margin: 0 0 0.5rem;
}
section {
  margin-top: 1.6rem;
}
.wechoice {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 0.4rem 1rem;
    margin: 0.4rem 0 0.8rem;
  }
  .wechoice small {
    flex-basis: 100%;
    color: #8a6a55;
  }
</style>
