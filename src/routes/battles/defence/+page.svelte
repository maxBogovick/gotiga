<script lang="ts">
  import type { TranslationKey } from '$lib/i18n';
  // «Оборона работы» (TASKS-WORK-DEFENCE.md, § 32). Работа автора в центре
  // комнаты, вредители волнами, игрок водит одну из трёх карт.
  //
  // Партия хранится на сервере. Страница кладёт присланное состояние в модуль
  // движка (WebAssembly из `src-tauri/defence-core`), играет волну у себя,
  // пишет нажатия и в конце волны отдаёт запись серверу: он переигрывает её тем
  // же движком, и его итог — единственный. Между волнами каждое действие
  // («Магазин», дерево, земли, починка, лечение, замена) делает сервер, а
  // страница берёт его состояние. Закрытая вкладка ничего не ломает: волна
  // начнётся заново с того же места.
  //
  // Исключение из § 12 только здесь: реальное время, полоса здоровья, числа
  // урона. Взамен — пауза в любой момент и сама при скрытой вкладке, а при
  // prefers-reduced-motion без покачивания и разлёта, только смена картинки.
  import { onMount, onDestroy } from 'svelte';
  import { t, lang } from '$lib/i18n';
  import { workName } from '$lib/workText';
  import { interact } from '$lib/analytics';
  import { matchChrome } from '$lib/stores/match-chrome.svelte';
  import { soundOn, setSound } from '$lib/sfx';
  import '$lib/defence/ui/shared.css';
  import WaxSeal from '$lib/components/WaxSeal.svelte';
  import BattleWindow from '$lib/components/BattleWindow.svelte';
  import DefenceChoose from '$lib/defence/ui/DefenceChoose.svelte';
  import DefencePrep from '$lib/defence/ui/DefencePrep.svelte';
  import DefenceWaveEnd from '$lib/defence/ui/DefenceWaveEnd.svelte';
  import LifeBar from '$lib/defence/ui/LifeBar.svelte';
  import DefenceSummary from '$lib/defence/ui/DefenceSummary.svelte';
  import { ACTION_KEY, LAND_KEY, PEST_KEY, SIDE_KEY, cardTitle, hpColor, itemKey } from '$lib/defence/ui/view';
  import { DefenceSession } from '$lib/defence/session.svelte';
  import { DefenceField } from '$lib/defence/field.svelte';
  import type { Unlock } from '$lib/defence/engine';
  
  const loginHref = `/login?from=${encodeURIComponent('/battles/defence')}`;
  const RIBBON_SHOWN = 7;

  // Состояние партии, загрузка и команды серверу — в `DefenceSession`, поле
  // (цикл кадров, ввод, холст) — в `DefenceField`. Страница их связывает и
  // показывает.
  const field = new DefenceField();
  const s = new DefenceSession(field.hooks);
  field.attach(s, () => fieldLabels);

  let sound = $state(true);

  /** Подписи прямо на поле: земля, «с», «дальность». */
  const fieldLabels = $derived({
    land: Object.fromEntries(Object.entries(LAND_KEY).map(([k, key]) => [k, $t(key)])),
    sec: $t('defenceSecShort'),
    range: $t('defenceRange'),
    boss: $t('defencePestSunBoss'),
    quench: $t('defenceQuenchHere'),
  });

  onMount(() => {
    sound = soundOn();
    field.mount();
    s.init();
  });

  onDestroy(() => {
    field.destroy();
    matchChrome.uncover();
  });

  $effect(() => s.syncWave());
  $effect(() => field.watchSize());

  function toggleSound() {
    sound = !sound;
    setSound(sound);
  }

  function unlockName(u: Unlock) {
    return u.kind === 'land' ? $t(LAND_KEY[u.key]) : $t(itemKey(u.key));
  }

  const runWorkTitle = $derived(s.runWork ? workName(s.runWork, $lang) : '');
  const workHref = $derived(s.runWork ? `/figurines/${s.runWork.slug ?? s.runWork.id}` : '/figurines');
</script>

<svelte:head>
  <title>{$t('defenceTitle')}</title>
  <meta name="robots" content="noindex" />
</svelte:head>

<svelte:window onkeydown={field.onKeyDown} onkeyup={field.onKeyUp} onblur={field.onBlur} />

{#if s.screen === 'choose'}
  <DefenceChoose
    home={s.home}
    loading={s.loading}
    fault={s.fault}
    guest={s.guest}
    works={s.works}
    chosen={s.chosen}
    guestCards={s.guestCards}
    ownCards={s.ownCards}
    frames={s.frames}
    picked={s.picked}
    squadSize={s.squadSize}
    onsize={s.setSquadSize}
    busy={s.busy}
    runOpen={s.runOpen}
    {loginHref}
    levelOf={s.levelOf}
    bind:workId={s.workId}
    bind:endless={s.endless}
    bind:condition={s.condition}
    bind:hard={s.hard}
    ontoggle={s.toggle}
    onstart={s.startGame}
    onresume={s.resume}
  />
{:else if s.game && s.run}
  <main class="play defence">
    <header class="bar">
      <button type="button" class="link" onclick={s.toChoose}>‹ {$t('defenceLeave')}</button>
      <span class="wave">
        {#if s.between && s.game.wave > 0}
          {$t('defenceWaveCleared').replace('{n}', String(s.game.wave))}
        {:else}
          {$t('defenceWave').replace('{n}', String(Math.min(s.game.wave + 1, s.game.waves))).replace('{total}', String(s.game.waves))}
        {/if}
        {#if s.run.hard}<span class="hardtag">{$t('defenceHard')}</span>{/if}
      </span>
      <span class="segs" aria-hidden="true">
        {#each { length: s.game.waves } as _, i (i)}
          <i class:done={i < s.game.wave} class:now={i === s.game.wave && !s.between} class:boss={(i + 1) % 5 === 0}></i>
        {/each}
      </span>
      {#if s.fighting}
        <span class="pestsleft">{$t('defencePestsLeft').replace('{n}', String(s.pestsLeft)).replace('{total}', String(s.waveTotal))}</span>
      {/if}
      <span class="workname">{runWorkTitle}</span>
      <span class="dust">{$t('defenceDust')}: <strong>{s.game.dust}</strong></span>
      <button type="button" class="tool" aria-pressed={sound} onclick={toggleSound}>{$t('defenceSound')}: {sound ? $t('defenceOn') : $t('defenceOffWord')}</button>
      {#if s.fighting}
        <button type="button" class="tool" onclick={() => field.setPaused(!s.paused)}>{s.paused ? $t('defenceResume') : $t('defencePause')}</button>
      {/if}
    </header>

    {#if s.notice}
      <p class="noticebar" role="status">{s.notice}</p>
    {/if}

    <div class="timeline" inert={s.covered} aria-label={$t('defenceComing')}>
      {#if s.fighting && (s.ribbon.length || s.bossComing)}
        <ol>
          {#each s.ribbon.slice(0, RIBBON_SHOWN) as g, i (g.side + g.kind + g.at)}
            {@const left = Math.max(0, Math.ceil((g.at - s.game.tick) / (s.engine?.stepsPerSecond ?? 30)))}
            <li class:next={i === 0} class:cat={g.kind === 'cat'}>
              <span class="mini {g.side}" aria-hidden="true"><i></i></span>
              <span class="what"><b>{$t(PEST_KEY[g.kind])} ×{g.n}</b><small>{$t(SIDE_KEY[g.side])}</small></span>
              <span class="in">{$t('defenceSecShort').replace('{n}', String(left))}</span>
            </li>
          {/each}
          {#if s.ribbon.length > RIBBON_SHOWN}<li class="more">+{s.ribbon.length - RIBBON_SHOWN}</li>{/if}
          {#if s.bossComing}
            <li class="cat">
              <span class="what"><b>{$t('defencePestSunBoss')}</b><small>{$t('defenceBossAfter')}</small></span>
            </li>
          {/if}
        </ol>
      {:else if s.fighting}
        <span class="quiet">{$t('defenceAllOut')}</span>
      {/if}
    </div>

    <div class="stage" inert={s.covered}>
    <div class="room" bind:this={field.box}>
      <canvas
        bind:this={field.canvas}
        tabindex="0"
        class:placing={!!s.placing}
        aria-label={s.placing ? $t('defencePlaceHint') : $t('defenceFieldLabel')}
        onpointermove={field.onPointerMove}
        onpointerleave={field.onPointerLeave}
        onclick={field.onCanvasClick}
        onkeydown={field.onCanvasKey}
      ></canvas>

      {#if s.placing}
        <div class="placebar" role="status">
          <span>{$t(LAND_KEY[s.placing])}: {$t('defencePlaceHint')} · {$t('defenceLandsLeft').replace('{n}', String(s.game.landPicks))}</span>
          <button type="button" class="link" onclick={() => (s.placing = null)}>{$t('defenceCancel')}</button>
        </div>
      {:else if s.paused && s.fighting}
        <BattleWindow size="sm" title={$t('defencePaused')} titleId="paused-title">
          <p class="quiet">{$t('defenceKeyPause')}</p>
          <button type="button" class="primary" onclick={() => field.setPaused(false)}>{$t('defenceResume')}</button>
        </BattleWindow>
      {:else if s.saving}
        <BattleWindow size="sm" label={$t('defenceSaving')}>
          <p>{$t('defenceSaving')}</p>
        </BattleWindow>
      {:else if s.saveFault}
        <BattleWindow size="sm" label={$t('defenceFaultSave')}>
          <p role="alert">{$t('defenceFaultSave')}</p>
          <button type="button" class="primary" onclick={s.saveWave}>{$t('defenceRetry')}</button>
        </BattleWindow>
      {:else if s.run.status !== 'active'}
        {@const endWon = s.run.status === 'won'}
        {@const sealSize = s.run.guest || !endWon ? '4.5rem' : '5.5rem'}
        {@const endTitle = s.game.endless ? $t('defenceEndlessOver') : s.run.guest && endWon ? $t('defenceTrialOver') : endWon ? $t('defenceWon') : s.game.work.hp > 0 ? $t('defenceGaveUp') : $t('defenceLost')}
        <BattleWindow title={endTitle} titleId="end-title" waves={{ done: endWon ? s.game.waves : s.game.wave, total: s.game.waves }}>
          {#snippet seal()}
            <div class="endseal"><WaxSeal letter="G" size={sealSize} dim={!endWon} /></div>
          {/snippet}
          {#if s.game.endless}
            <p>{$t('defenceEndlessResult').replace('{n}', String(s.game.wave)).replace('{total}', String(s.game.waves))}</p>
            {#if s.game.condition}<p class="quiet">{$t('defenceConditionWas').replace('{name}', $t(`defenceCond${s.game.condition[0].toUpperCase()}${s.game.condition.slice(1)}` as TranslationKey))}</p>{/if}
          {:else if s.run.guest && endWon}
            <p>{$t('defenceTrialOverText')}</p>
            <a class="primary" href={loginHref}>{$t('defenceSignIn')}</a>
          {:else if endWon}
            <p>{$t('defenceWonText').replace('{total}', String(s.game.waves))}</p>
            {#if s.unlockedNow}
              <p class="gain">{$t('defenceUnlocked').replace('{name}', unlockName(s.unlockedNow))}</p>
            {/if}
            {#if !s.run.hard && !s.wonBefore}<p class="quiet">{$t('defenceHardOpened')}</p>{/if}
          {:else}
            <!-- Сданная партия кончается поражением, но работа при этом цела. -->
            <p>{$t('defenceLostText').replace('{n}', String(s.game.wave)).replace('{total}', String(s.game.waves))}</p>
          {/if}
          {#if s.run.paidDust != null && !s.run.guest}
            <p class="paid">{$t('defencePaid').replace('{n}', String(s.run.paidDust))}{#if s.run.paidDust < s.game.dust}{$t('defencePaidCapped').replace('{n}', String(s.home?.dailyDustCap ?? 0))}{/if}</p>
          {/if}
          {#each s.levelNotes as line (line)}<p class="gain">{line}</p>{/each}
          <DefenceSummary game={s.game} squadCards={s.squadCards} />
          <p class="quiet">{$t('defencePhotoClean')}</p>
          <div class="row">
            <button type="button" class="primary" onclick={s.toChoose}>{$t('defenceAgain')}</button>
            <a class="link" href={workHref} onclick={() => interact('world_link', 'defence_to_work')}>{$t('defenceToWork')}</a>
          </div>
        </BattleWindow>
      {/if}

      {#if s.fighting && !s.saving && s.tip}
        <p class="tip" role="status">
          <b>{s.tip === 'mirror' ? $t('defenceTipMirrorTitle') : $t('defenceTipFireTitle')}</b>
          {s.tip === 'mirror' ? $t('defenceTipMirror') : (s.game?.squad.length ?? 0) === 1 ? $t('defenceTipFireSolo') : $t('defenceTipFire')}
        </p>
      {/if}

      {#if s.fighting && !s.saving && s.showHints}
        <ul class="keyhints">
          <li>{$t('defenceHintMove')}</li>
          {#if (s.game?.squad.length ?? 0) > 1}<li>{$t('defenceHintSwitch')}</li>{/if}
          <li>{$t('defenceHintPause')}</li>
        </ul>
      {/if}
    </div>
    </div>

    {#if s.run.status === 'active' && !s.saving}
      <ol class="hand" inert={s.covered}>
        {#each s.game.squad as f, i (i)}
          {@const c = s.squadCards[i]}
          <li class:on={i === s.game.control} class:down={f.fallen} style="--hp:{hpColor(f.hp, f.maxHp)}">
            <div class="hphoto">
              <div class="pic">
                {#if c?.artUrl}<img src={c.artUrl} alt="" draggable="false" />{/if}
                {#if f.fallen}<span class="hfallen">{$t('defenceFallen')}</span>{/if}
              </div>
              <div class="info">
                <span class="hrole">{i === 0 ? $t('defenceHero') : $t('defenceHelper')}{#if f.points > 0} · {$t('defencePoints').replace('{n}', String(f.points))}{/if}</span>
                <strong class="hname">{cardTitle(c, $lang)}</strong>
                <LifeBar {f} />
              </div>
            </div>
            <div class="acts" class:auto={i !== s.game.control}>
              {#each f.actions as a, k (k)}
                <span class="act" class:wait={f.ready[k] > 0} title={$t(ACTION_KEY[a])}>
                  {#if f.ready[k] > 0}<em class="cd">{s.seconds(f.ready[k])}</em>{:else if i === s.game.control}<kbd>{k + 1}</kbd>{/if}
                  <span>{$t(ACTION_KEY[a])}</span>
                </span>
              {/each}
            </div>
          </li>
        {/each}
      </ol>
    {/if}
    {#if s.between && (s.game.wave === 0 || s.prep) && !s.placing && s.run.status === 'active'}
      <DefencePrep
        game={s.game}
        run={s.run}
        catalog={s.catalog}
        busy={s.busy}
        seconds={s.seconds}
        squadCards={s.squadCards}
        ownCards={s.ownCards}
        frames={s.frames}
        coming={s.coming}
        levelNotes={s.levelNotes}
        giveUpArmed={s.giveUpArmed}
        levelOf={s.levelOf}
        bind:tab={s.tab}
        bind:treeSlot={s.treeSlot}
        bind:treeStep={s.treeStep}
        bind:replacing={s.replacing}
        onback={() => (s.prep = false)}
        onleave={s.toChoose}
        onnext={s.beginWave}
        ongiveup={s.giveUp}
        onbuy={s.buy}
        onupgrade={s.upgrade}
        onboost={s.boost}
        onfinish={s.finish}
        onretake={s.retake}
        onmore={s.moreOptions}
        onremove={s.removeOption}
        onsell={s.sell}
        onpickup={s.pickUp}
        onfreeup={s.freeUp}
        ontakeup={s.takeUp}
        onmoreups={s.moreUps}
        upgradesOpen={s.upgradesOpen}
        onplace={s.startPlacing}
        onsend={(cmd) => void s.send(cmd)}
        onreplace={s.replaceWith}
      />
    {/if}

    {#if s.between && s.game.wave > 0 && !s.prep && s.run.status === 'active'}
      <DefenceWaveEnd
        game={s.game}
        summary={s.summary}
        levelNotes={s.levelNotes}
        workImageSrc={field.workImageSrc}
        workTitle={runWorkTitle}
        squadCards={s.squadCards}
        busy={s.busy}
        bind:rewardPick={s.rewardPick}
        onleave={s.toChoose}
        catalog={s.catalog}
        onreward={s.pickReward}
        onmore={s.moreOptions}
        onremove={s.removeOption}
        onprep={() => (s.prep = true)}
        onnext={s.beginWave}
      />
    {/if}
  </main>
{/if}

<style>
/* ── Партия ────────────────────────────────────────────────────────── */
.play {
    position: fixed;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 0.5rem;
    padding: 0.6rem 1rem;
    background: #f8f1e7;
    color: #34251c;
    overflow: hidden;
  }
.bar {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem 1.1rem;
    align-items: center;
    width: 100%;
    max-width: 96rem;
    font-size: 0.9rem;
  }
.wave {
    font-family: Georgia, 'Fraunces', serif;
    font-size: 1.05rem;
    white-space: nowrap;
  }
.bar .link {
    white-space: nowrap;
  }
.hardtag {
    margin-left: 0.4rem;
    padding: 0.05rem 0.4rem;
    border: 1px solid #b0392b;
    color: #b0392b;
    font-size: 0.75rem;
  }
/* Полоса волн: пройденные закрашены, текущая жёлтая, волны с котом выше. */
.segs i.now {
    background: #c99a2e;
  }
.pestsleft {
    font-size: 0.85rem;
    color: #6f3b24;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }
.tool {
    padding: 0.2rem 0.7rem;
    border: 1px solid #d8c6b1;
    border-radius: 0.4rem;
    background: #fffaf2;
    color: #34251c;
    font: inherit;
    font-size: 0.82rem;
    white-space: nowrap;
    cursor: pointer;
  }
.tool:hover {
    border-color: #c65f3c;
  }
.noticebar {
    margin: 0;
    font-size: 0.85rem;
    color: #6f3b24;
  }
/* Сцена занимает всё, что осталось от высоты, и комната вписывается в неё
     целиком: расчёта по высоте окна нет. */
.stage {
    flex: 1;
    min-height: 0;
    width: 100%;
    container-type: size;
    display: flex;
    align-items: center;
    justify-content: center;
  }
.room {
    position: relative;
    width: min(100cqw, 160cqh);
    aspect-ratio: 16 / 10;
    border: 1px solid #d8c6b1;
  }
canvas {
    display: block;
    width: 100%;
    height: 100%;
    cursor: crosshair;
  }
canvas.placing {
    cursor: cell;
  }
canvas:focus-visible {
    outline: 2px solid #6f3b24;
    outline-offset: 2px;
  }
.placebar {
    position: absolute;
    left: 50%;
    bottom: 0.6rem;
    transform: translateX(-50%);
    display: flex;
    gap: 1rem;
    padding: 0.4rem 0.9rem;
    background: #f8f1e7;
    border: 1px solid #6f3b24;
    font-size: 0.85rem;
  }
@keyframes take-in {
    from {
      opacity: 0;
      transform: translateX(-50%) translateY(-6px) scale(0.9);
    }
  }
@keyframes step-ready {
    50% {
      transform: scale(1.08);
    }
  }
/* Окна боя: рамка в BattleWindow, здесь — содержимое */
.rwin-cards {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 0.75rem;
    margin-bottom: 1.4rem;
  }
@media (max-width: 36rem) {
  .rwin-cards {
          grid-template-columns: 1fr;
        }
}
.endseal {
    display: flex;
    justify-content: center;
    margin-bottom: 0.2rem;
  }
.paid {
    margin: 0.4rem 0;
    padding: 0.35rem 0.9rem;
    border-radius: 999px;
    background: #fff3e8;
    border: 1px solid #e7cdb8;
    display: inline-block;
  }
.end {
    display: flex;
    flex-direction: column;
    align-items: center;
  }
.row {
    display: flex;
    flex-wrap: wrap;
    gap: 1rem;
    align-items: center;
    justify-content: center;
    margin-top: 0.6rem;
  }
/* Итог волны на весь экран: работа слева, итог, награда и отряд справа. */
/* Расписание волны над комнатой: ближайшая группа выделена. */
.timeline {
    display: flex;
    align-items: center;
    width: 100%;
    max-width: 96rem;
    min-height: 2.7rem;
  }
.timeline ol {
    display: flex;
    gap: 0.4rem;
    margin: 0;
    padding: 0;
    list-style: none;
    overflow: hidden;
  }
.timeline li {
    display: flex;
    gap: 0.5rem;
    align-items: center;
    padding: 0.25rem 0.7rem 0.25rem 0.4rem;
    border: 1px solid #d8c6b1;
    border-radius: 0.6rem;
    background: rgba(255, 250, 242, 0.9);
    white-space: nowrap;
  }
.timeline li.next {
    border-color: #b0392b;
    background: #fbeae4;
  }
.timeline li.cat .what b::after {
    content: ' ★';
    color: #b0392b;
  }
.timeline li.more {
    padding: 0.25rem 0.6rem;
    color: #6f3b24;
  }
.what {
    display: flex;
    flex-direction: column;
    line-height: 1.15;
  }
.what b {
    font-size: 0.82rem;
  }
.what small {
    font-size: 0.7rem;
    color: #6f3b24;
  }
.in {
    font-size: 0.95rem;
    font-weight: 700;
    font-variant-numeric: tabular-nums;
    color: #6f3b24;
  }
.next .in {
    color: #b0392b;
  }
/* Схема комнаты: тёмная полоса показывает, с какой стороны выход. */
.mini {
    position: relative;
    width: 1.5rem;
    height: 1rem;
    border: 1.5px solid #6f3b24;
    border-radius: 2px;
    background: #f1e6d4;
  }
.mini i {
    position: absolute;
    background: #b0392b;
  }
.mini.top i,
  .mini.bottom i {
    left: 25%;
    width: 50%;
    height: 3px;
  }
.mini.top i {
    top: -1px;
  }
.mini.bottom i {
    bottom: -1px;
  }
.mini.left i,
  .mini.right i {
    top: 20%;
    height: 60%;
    width: 3px;
  }
.mini.left i {
    left: -1px;
  }
.mini.right i {
    right: -1px;
  }
/* Отряд под комнатой: фото фигурки, здоровье цветом, способности. */
.hand {
    display: flex;
    gap: 0.7rem;
    justify-content: center;
    margin: 0;
    padding: 0.5rem 0 0;
    list-style: none;
  }
.hand li {
    flex: 1 1 0;
    min-width: 0;
    max-width: 16rem;
    border: 2px solid #d8c6b1;
    border-radius: 0.8rem;
    background: #fffaf2;
    overflow: hidden;
    box-shadow: 0 3px 10px rgba(52, 37, 28, 0.18);
    transition:
      transform 0.18s,
      border-color 0.18s,
      box-shadow 0.18s;
  }
.hand li.on {
    transform: translateY(-0.35rem);
    border-color: #c99a2e;
    box-shadow:
      0 0 0 2px rgba(201, 154, 46, 0.35),
      0 8px 18px rgba(52, 37, 28, 0.3);
  }
.hand li.down {
    filter: grayscale(1);
    opacity: 0.7;
  }
/* Фото целиком в квадрате слева, справа роль, имя и здоровье. */
.hphoto {
    display: grid;
    grid-template-columns: 6.4rem 1fr;
    gap: 0.6rem;
    padding: 0.5rem;
    align-items: stretch;
  }
.pic {
    position: relative;
    aspect-ratio: 1;
    border-radius: 0.5rem;
    overflow: hidden;
    background: #e4d6bf;
  }
.pic img {
    width: 100%;
    height: 100%;
    object-fit: contain;
  }
.hfallen {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    background: rgba(30, 18, 10, 0.5);
    color: #fffaf2;
    font-family: Georgia, 'Fraunces', serif;
  }
.info {
    display: flex;
    flex-direction: column;
    justify-content: center;
    gap: 0.3rem;
    min-width: 0;
  }
.hrole {
    font-size: 0.66rem;
    letter-spacing: 0.05em;
    text-transform: uppercase;
    color: #6f3b24;
  }
.hname {
    color: #34251c;
    font-family: Georgia, 'Fraunces', serif;
    font-size: 1.05rem;
    line-height: 1.1;
  }
/* Полоса здоровья: цвет зависит от доли, за ней светлый след недавнего урона. */
.acts {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 1px;
    background: #d8c6b1;
    color: #34251c;
  }
.acts.auto {
    color: #7a6656;
  }
.act {
    display: flex;
    gap: 0.25rem;
    align-items: center;
    justify-content: center;
    min-width: 0;
    padding: 0.28rem 0.2rem;
    background: #fffaf2;
    font-size: 0.66rem;
  }
.act > span {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
.act.wait {
    background: #efe4d2;
    color: #8a7766;
  }
kbd {
    flex: none;
    padding: 0 0.3rem;
    border: 1px solid #6f3b24;
    border-radius: 3px;
    background: #f8f1e7;
    font: inherit;
    font-size: 0.66rem;
    font-weight: 700;
  }
.cd {
    flex: none;
    font-style: normal;
    font-weight: 700;
    font-variant-numeric: tabular-nums;
  }
.workname {
    margin: 0 0 0 auto;
    max-width: 16rem;
    overflow: hidden;
    font-size: 0.78rem;
    color: #6f3b24;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
.tip {
    position: absolute;
    left: 50%;
    bottom: 0.8rem;
    z-index: 3;
    max-width: min(34rem, 92%);
    margin: 0;
    padding: 0.55rem 0.9rem;
    transform: translateX(-50%);
    border: 2px solid #c65f3c;
    border-radius: 0.7rem;
    background: rgba(255, 250, 242, 0.96);
    box-shadow: 0 0.3rem 1rem rgba(52, 37, 28, 0.25);
    font-size: 0.88rem;
    line-height: 1.35;
    color: #34251c;
    pointer-events: none;
  }
  .tip b {
    display: block;
    color: #c65f3c;
  }
.keyhints {
    position: absolute;
    right: 0.6rem;
    bottom: 0.6rem;
    z-index: 2;
    margin: 0;
    padding: 0.4rem 0.7rem;
    list-style: none;
    border: 1px solid #d8c6b1;
    border-radius: 0.6rem;
    background: rgba(255, 250, 242, 0.92);
    font-size: 0.75rem;
    color: #6f3b24;
  }
/* Подготовка к волне: весь экран, три колонки. */
@media (max-width: 36rem) {
  .bar {
          flex-wrap: wrap;
          gap: 0.3rem 0.8rem;
          font-size: 0.8rem;
        }
  .bar .link,
    .tool,
    .wave {
          white-space: nowrap;
        }
  .workname,
    .keyhints {
          display: none;
        }
}
@media (max-width: 52rem) {
  .hphoto {
          grid-template-columns: 3.4rem 1fr;
          gap: 0.4rem;
          padding: 0.35rem;
        }
  .hrole {
          display: none;
        }
  .hname {
          font-size: 0.8rem;
        }
  .act > span {
          display: none;
        }
}
@media (prefers-reduced-motion: reduce) {
  .hand li {
          transition: none;
        }
}
</style>
