<script lang="ts">
  // Разбор партии «Обороны работы» для человека (§ 32, `defence-core/src/analysis.rs`):
  // вердикт, выводы простыми словами, график здоровья, таблицы волн, карт и вредителей,
  // что делал игрок и что значит каждая находка. Всё считает сервер; здесь только показ.
  import { t, lang, type TranslationKey } from '$lib/i18n';
  import type { RunAnalysis, AnalysisInsight, AnalysisPoint } from '$lib/defence/types';

  let { analysis, onShow }: { analysis: RunAnalysis; onShow?: (wave: number, tick: number, code: string) => void } = $props();

  const a = $derived(analysis);
  const cap = (s: string) => s.charAt(0).toUpperCase() + s.slice(1);

  /** Название по идентификатору: ищет перевод в словаре игры, иначе показывает сам идентификатор. */
  function nm(prefix: string, id: string): string {
    if (!id) return '';
    const key = (prefix + cap(id)) as TranslationKey;
    const v = $t(key);
    return v === key ? id : v;
  }
  const pest = (id: string) => nm('defencePest', id);
  function source(id: string): string {
    if (id === 'other') return $t('adminDefenceAnOther');
    const key = ('adminDefenceAnSrc' + cap(id)) as TranslationKey;
    const v = $t(key);
    return v === key ? pest(id) : v;
  }
  const card = (slot: number) => (slot === 0 ? $t('adminDefenceAnHero') : $t('adminDefenceAnHelper').replace('{n}', String(slot)));
  const wno = (w: number) => String(w + 1);
  const when = (w: number, tick: number) => `${wno(w)} · ${Math.round(tick / 30)} s`;

  function fill(key: TranslationKey, v: Record<string, string | number>): string {
    let s = $t(key);
    for (const [k, x] of Object.entries(v)) s = s.split(`{${k}}`).join(String(x));
    return s;
  }

  function insightText(i: AnalysisInsight): string {
    const v = { wave: i.wave === null ? '' : wno(i.wave), n: i.n, m: i.m, kind: i.kind ? source(i.kind) : '', slot: i.slot === null ? '' : card(i.slot) };
    const keys: Record<string, TranslationKey> = {
      won: 'adminDefenceAnInsWon',
      lost: 'adminDefenceAnInsLost',
      workHurt: 'adminDefenceAnInsWorkHurt',
      cardsFell: 'adminDefenceAnInsCardsFell',
      weakCard: 'adminDefenceAnInsWeakCard',
      boostsLapsed: 'adminDefenceAnInsBoostsLapsed',
      fire: 'adminDefenceAnInsFire',
      pageMismatch: 'adminDefenceAnInsPageMismatch',
      pageSlow: 'adminDefenceAnInsPageSlow',
    };
    const k = keys[i.code];
    return k ? fill(k, v) : i.code;
  }

  const verdictText = $derived(
    a.verdict.level === 'ok'
      ? fill('adminDefenceAnVerdictOk', { n: a.verdict.checks })
      : a.verdict.level === 'warn'
        ? fill('adminDefenceAnVerdictWarn', { w: a.verdict.warns })
        : fill('adminDefenceAnVerdictBad', { e: a.verdict.errors, w: a.verdict.warns }),
  );
  const outcomeText = $derived(
    $t(a.verdict.outcome === 'won' ? 'adminDefenceAnOutcomeWon' : a.verdict.outcome === 'lost' ? 'adminDefenceAnOutcomeLost' : 'adminDefenceAnOutcomeOpen'),
  );

  const stepKinds: Record<string, TranslationKey> = {
    pick: 'adminDefenceAnStepPick',
    bought: 'adminDefenceAnStepBought',
    sold: 'adminDefenceAnStepSold',
    reward: 'adminDefenceAnStepReward',
    boost: 'adminDefenceAnStepBoost',
    retake: 'adminDefenceAnStepRetake',
    replace: 'adminDefenceAnStepReplace',
    repair: 'adminDefenceAnStepRepair',
    heal: 'adminDefenceAnStepHeal',
    more: 'adminDefenceAnStepMore',
    remove: 'adminDefenceAnStepRemove',
    land: 'adminDefenceAnStepLand',
  };
  const stepPrefix: Record<string, string> = { pick: 'defenceUp3', bought: 'defenceItem', sold: 'defenceItem', reward: 'defenceReward', boost: 'defenceBoost', land: 'defenceLand' };
  function stepText(s: { kind: string; name: string; slot: number | null; rank: number | null; price: number | null }): string {
    const parts = [$t(stepKinds[s.kind] ?? 'adminDefenceAnStepMore')];
    if (s.name) parts.push(stepPrefix[s.kind] ? nm(stepPrefix[s.kind], s.name) : s.name === 'rewards' ? $t('adminDefenceAnOfRewards') : s.name === 'shop' ? $t('adminDefenceAnOfShop') : nm('defenceUp3', s.name));
    if (s.rank) parts.push(`×${s.rank}`);
    if (s.slot !== null) parts.push(`(${card(s.slot)})`);
    if (s.price !== null) parts.push(`${s.price} ${$t('adminDefenceAnDust')}`);
    return parts.join(' ');
  }
  const stepsByWave = $derived.by(() => {
    const m = new Map<number, typeof a.steps>();
    for (const s of a.steps) m.set(s.wave, [...(m.get(s.wave) ?? []), s]);
    return [...m.entries()].sort((x, y) => x[0] - y[0]);
  });

  // ── График: здоровье работы и карт по ходу партии ──
  const W = 900;
  const H = 170;
  const PAD = 6;
  const pts = $derived(a.timeline);
  const x = (i: number) => PAD + (pts.length <= 1 ? 0 : (i / (pts.length - 1)) * (W - PAD * 2));
  const y = (frac: number) => PAD + (1 - Math.max(0, Math.min(1, frac))) * (H - PAD * 2);
  const workLine = $derived(pts.map((p, i) => `${x(i).toFixed(1)},${y(p.workMax ? p.work / p.workMax : 0).toFixed(1)}`).join(' '));
  const slotMax = $derived.by(() => {
    const mx: number[] = [];
    for (const p of pts) p.squad.forEach((hp, s) => (mx[s] = Math.max(mx[s] ?? 1, hp)));
    return mx;
  });
  const cardLines = $derived(
    (pts[0]?.squad ?? []).map((_, s) => pts.map((p, i) => `${x(i).toFixed(1)},${y((p.squad[s] ?? 0) / (slotMax[s] || 1)).toFixed(1)}`).join(' ')),
  );
  const waveMarks = $derived.by(() => {
    const out: { i: number; wave: number }[] = [];
    pts.forEach((p: AnalysisPoint, i) => {
      if (i === 0 || p.wave !== pts[i - 1].wave) out.push({ i, wave: p.wave });
    });
    return out;
  });
  const fireMarks = $derived(pts.map((p, i) => ({ i, f: p.fire })).filter((m) => m.f > 0));

  const maxWork = (w: { workDamageBy: { kind: string; amount: number }[] }) => [...w.workDamageBy].sort((p, q) => q.amount - p.amount)[0];
  const pct = (n: number, d: number) => (d > 0 ? Math.round((n * 100) / d) : 0);
  const title = (e: { titleRu: string; titleEn: string }) => ($lang === 'ru' || $lang === 'uk' ? e.titleRu : e.titleEn);
  const meaning = (e: { meaningRu: string; meaningEn: string }) => ($lang === 'ru' || $lang === 'uk' ? e.meaningRu : e.meaningEn);
</script>

<div class="an">
  <div class="verdict {a.verdict.level}">
    <strong>{verdictText}</strong>
    <span>
      {outcomeText} · {fill('adminDefenceAnWavesPlayed', { n: a.verdict.wavesPlayed })} · {a.verdict.records}
      {$t('adminDefenceProtocolColRecords').toLowerCase()}
    </span>
  </div>

  {#if a.insights.length}
    <ul class="insights">
      {#each a.insights as i, k (k)}
        <li class={i.tone}>{insightText(i)}</li>
      {/each}
    </ul>
  {/if}

  {#if a.explained.length}
    <h4>{$t('adminDefenceAnFindings')}</h4>
    <div class="expl">
      {#each a.explained as e (e.code)}
        <article class:bad={e.sev === 'error'}>
          <header>
            <span class="tag">{e.sev === 'error' ? $t('adminDefenceProtocolError') : $t('adminDefenceProtocolWarn')}</span>
            <strong>{title(e)}</strong>
            <span class="count">{fill('adminDefenceAnCount', { n: e.count })}</span>
          </header>
          <p>{meaning(e)}</p>
          <p class="where">
            {fill('adminDefenceAnWhere', { wave: wno(e.wave), tick: e.tick })} · <code>{e.code}</code>
          </p>
          <p class="msg">{e.message}</p>
          {#if onShow}<button type="button" onclick={() => onShow?.(e.wave, e.tick, e.code)}>{$t('adminDefenceProtocolShowStep')}</button>{/if}
        </article>
      {/each}
    </div>
  {/if}

  {#if pts.length > 1}
    <h4>{$t('adminDefenceAnChart')}</h4>
    <svg viewBox="0 0 {W} {H}" role="img" aria-label={$t('adminDefenceAnChart')} class="chart">
      {#each waveMarks as m (m.i)}
        <line x1={x(m.i)} x2={x(m.i)} y1={PAD} y2={H - PAD} class="sep" />
        <text x={x(m.i) + 3} y={PAD + 9} class="lbl">{wno(m.wave)}</text>
      {/each}
      {#each fireMarks as m (m.i)}
        <rect x={x(m.i)} y={H - PAD - 4} width={Math.max(1, W / pts.length)} height="4" class="fire" />
      {/each}
      {#each cardLines as line, s (s)}
        <polyline points={line} class="card c{s % 3}" />
      {/each}
      <polyline points={workLine} class="work" />
    </svg>
    <p class="legend"><i class="sw work"></i>{$t('adminDefenceAnLegendWork')} <i class="sw c0"></i>{$t('adminDefenceAnLegendCards')} <i class="sw fire"></i>{$t('adminDefenceAnLegendFire')}</p>
  {/if}

  <h4>{$t('adminDefenceAnWaves')}</h4>
  <div class="scroll">
    <table class="dtable">
      <thead>
        <tr>
          <th>{$t('adminDefenceProtocolWave')}</th>
          <th>{$t('adminDefenceAnTime')}</th>
          <th>{$t('adminDefenceAnWork')}</th>
          <th>{$t('adminDefenceAnLost')}</th>
          <th>{$t('adminDefenceAnMainSource')}</th>
          <th>{$t('adminDefenceAnPests')}</th>
          <th>{$t('adminDefenceAnDust')}</th>
          <th>{$t('adminDefenceAnFell')}</th>
          <th>★</th>
          <th></th>
        </tr>
      </thead>
      <tbody>
        {#each a.waves as w (w.wave)}
          {@const main = maxWork(w)}
          <tr class:bad={w.result === 'lost'}>
            <td>{wno(w.wave)}</td>
            <td>{w.seconds}</td>
            <td>{w.workStart} → {w.workEnd} / {w.workMax}</td>
            <td class:bad={w.workDamage > 0 && pct(w.workDamage, w.workMax) >= 25}>{w.workDamage}</td>
            <td>{main ? `${source(main.kind)} · ${main.amount}` : '—'}</td>
            <td>{w.killed} / {w.spawned}</td>
            <td>{w.dust}</td>
            <td>{w.falls || '—'}</td>
            <td>{w.stars ?? '—'}</td>
            <td class="flags">
              {#if w.result === 'cleared'}<span class="ok">✓</span>{:else if w.result === 'lost'}<span class="bad">✗</span>{/if}
              {#if w.boss}<span class="chip">{$t('adminDefenceAnBoss')}</span>{/if}
              {#if w.firePeak}<span class="chip">{fill('adminDefenceAnFireLevel', { n: w.firePeak })}</span>{/if}
              {#if w.event}<span class="chip">{nm('defenceEvent', w.event)}</span>{/if}
            </td>
          </tr>
        {/each}
      </tbody>
    </table>
  </div>

  <h4>{$t('adminDefenceAnCards')}</h4>
  <div class="scroll">
    <table class="dtable">
      <thead>
        <tr>
          <th>{$t('adminDefenceAnCard')}</th>
          <th>{$t('adminDefenceAnLevel')}</th>
          <th>{$t('adminDefenceAnBlows')}</th>
          <th>{$t('adminDefenceAnAbilities')}</th>
          <th>{$t('adminDefenceAnShots')}</th>
          <th>{$t('adminDefenceAnSpecial')}</th>
          <th>{$t('adminDefenceAnOther')}</th>
          <th>{$t('adminDefenceAnShare')}</th>
          <th>{$t('adminDefenceAnTaken')}</th>
          <th>{$t('adminDefenceAnHealed')}</th>
          <th>{$t('adminDefenceAnFell')}</th>
        </tr>
      </thead>
      <tbody>
        {#each a.cards as c (c.slot)}
          <tr>
            <td>{card(c.slot)}</td>
            <td>{c.level}</td>
            <td>{c.damageBlows}</td>
            <td>{c.damageAbilities}</td>
            <td>{c.damageShots}</td>
            <td>{c.damageSpecial}</td>
            <td>{c.damageOther}</td>
            <td><span class="bar"><i style="width:{c.share}%"></i></span> {c.share} %</td>
            <td>{c.damageTaken}</td>
            <td>{c.healed}</td>
            <td>{c.falls || '—'}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  </div>

  {#if a.pests.length}
    <h4>{$t('adminDefenceAnPestsTitle')}</h4>
    <div class="scroll">
      <table class="dtable">
        <thead>
          <tr>
            <th>{$t('adminDefenceAnKind')}</th>
            <th>{$t('adminDefenceAnCame')}</th>
            <th>{$t('adminDefenceAnKilled')}</th>
            <th>{$t('adminDefenceAnWorkDamage')}</th>
          </tr>
        </thead>
        <tbody>
          {#each a.pests as p (p.kind)}
            <tr>
              <td>{source(p.kind)}</td>
              <td>{p.spawned || '—'}</td>
              <td>{p.killed || '—'}</td>
              <td>{p.workDamage}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {/if}

  {#if stepsByWave.length}
    <h4>{$t('adminDefenceAnSteps')}</h4>
    <ul class="steps">
      {#each stepsByWave as [wave, list] (wave)}
        <li>
          <b>{$t('adminDefenceProtocolWave')} {wno(wave)}</b>
          <span>{list.map(stepText).join(' · ')}</span>
        </li>
      {/each}
    </ul>
  {/if}

  {#if a.page}
    <h4>{$t('adminDefenceAnPage')}</h4>
    <p class="text">
      {fill('adminDefenceAnPageLine', { frames: a.page.frames, avg: a.page.avgMs.toFixed(1), p95: a.page.p95Ms.toFixed(1), slow: a.page.slowFrames })}
      {a.page.mismatch ? '· ' + $t('adminDefenceAnPageDiffers') : '· ' + $t('adminDefenceAnPageSame')}
    </p>
  {/if}
</div>

<style>
  .an {
    display: grid;
    gap: 0.4rem;
  }
  .verdict {
    display: grid;
    gap: 0.15rem;
    padding: 0.7rem 0.9rem;
    border: 1px solid #d8c6b1;
    border-left-width: 5px;
    background: #fffaf2;
  }
  .verdict.ok {
    border-left-color: #2f6b3a;
  }
  .verdict.warn {
    border-left-color: #b9852b;
  }
  .verdict.bad {
    border-left-color: #a3361a;
  }
  .verdict strong {
    font-size: 1rem;
  }
  .verdict span {
    font-size: 0.8rem;
    color: #8a6a55;
  }
  .insights {
    margin: 0.2rem 0;
    padding-left: 1.1rem;
    font-size: 0.85rem;
    line-height: 1.5;
  }
  .insights li.bad {
    color: #a3361a;
  }
  .insights li.warn {
    color: #8a5a10;
  }
  h4 {
    margin: 0.9rem 0 0.3rem;
    font-size: 0.75rem;
    text-transform: uppercase;
    letter-spacing: 0.08em;
    color: #6f3b24;
  }
  .expl {
    display: grid;
    gap: 0.5rem;
  }
  .expl article {
    border: 1px solid #d8c6b1;
    border-left: 4px solid #b9852b;
    background: #fffaf2;
    padding: 0.5rem 0.7rem;
    font-size: 0.82rem;
  }
  .expl article.bad {
    border-left-color: #a3361a;
  }
  .expl header {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
    align-items: baseline;
  }
  .expl p {
    margin: 0.25rem 0;
  }
  .expl .where,
  .expl .count {
    color: #8a6a55;
    font-size: 0.74rem;
  }
  .expl .msg {
    font-size: 0.74rem;
    word-break: break-word;
    background: #f4e9d8;
    padding: 0.25rem 0.4rem;
  }
  .tag {
    font-size: 0.68rem;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: #8a5a10;
  }
  article.bad .tag {
    color: #a3361a;
  }
  .chart {
    width: 100%;
    height: auto;
    border: 1px solid #d8c6b1;
    background: #fffaf2;
  }
  .chart .sep {
    stroke: #d8c6b1;
    stroke-width: 1;
  }
  .chart .lbl {
    font-size: 10px;
    fill: #8a6a55;
  }
  .chart .work {
    fill: none;
    stroke: #34251c;
    stroke-width: 2.2;
  }
  .chart .card {
    fill: none;
    stroke-width: 1;
    opacity: 0.75;
  }
  .chart .c0 {
    stroke: #2f6b3a;
  }
  .chart .c1 {
    stroke: #3a6a9a;
  }
  .chart .c2 {
    stroke: #9a5a2a;
  }
  .chart .fire {
    fill: #c65f3c;
  }
  .legend {
    margin: 0.1rem 0;
    font-size: 0.74rem;
    color: #8a6a55;
  }
  .sw {
    display: inline-block;
    width: 1.2rem;
    height: 0.2rem;
    margin: 0 0.3rem 0.15rem 0.6rem;
    vertical-align: middle;
  }
  .sw.work {
    background: #34251c;
    height: 0.3rem;
  }
  .sw.c0 {
    background: #2f6b3a;
  }
  .sw.fire {
    background: #c65f3c;
  }
  .scroll {
    overflow-x: auto;
  }
  .dtable {
    width: 100%;
    border-collapse: collapse;
    font-size: 0.8rem;
  }
  .dtable th,
  .dtable td {
    padding: 0.3rem 0.5rem;
    border-bottom: 1px solid #ecdfce;
    text-align: left;
    vertical-align: top;
    white-space: nowrap;
  }
  .dtable th {
    color: #8a6a55;
    font-weight: normal;
    font-size: 0.72rem;
    text-transform: uppercase;
    letter-spacing: 0.06em;
  }
  .flags {
    white-space: normal;
  }
  .chip {
    padding: 0.05rem 0.4rem;
    border: 1px solid #d8c6b1;
    font-size: 0.7rem;
    margin-left: 0.2rem;
  }
  .bar {
    display: inline-block;
    width: 3.5rem;
    height: 0.5rem;
    background: #ecdfce;
    vertical-align: middle;
  }
  .bar i {
    display: block;
    height: 100%;
    background: #6f3b24;
  }
  .steps {
    list-style: none;
    margin: 0;
    padding: 0;
    font-size: 0.8rem;
  }
  .steps li {
    padding: 0.3rem 0;
    border-bottom: 1px solid #ecdfce;
    display: grid;
    gap: 0.1rem;
  }
  .bad {
    color: #a3361a;
  }
  .ok {
    color: #2f6b3a;
  }
  .text {
    font-size: 0.82rem;
    color: #6f3b24;
  }
  button {
    padding: 0.25rem 0.6rem;
    border: 1px solid #d8c6b1;
    background: #fffaf2;
    cursor: pointer;
    font: inherit;
    font-size: 0.74rem;
  }
</style>
