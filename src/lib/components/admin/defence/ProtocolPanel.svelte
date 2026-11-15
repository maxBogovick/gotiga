<script lang="ts">
  // Вкладка «Протокол боя» (§ 32, TASKS-DEFENCE-PROTOCOL.md): партии с записанными
  // расчётами и их проверка, пакетный прогон бота, проверка улучшений и остального по одному.
  // Всё считает сервер (`defence_core::audit`, `batch`, `one_by_one`); здесь только показ.
  import { onMount } from 'svelte';
  import { t, lang, type TranslationKey } from '$lib/i18n';
  import { api, ApiError } from '$lib/api';
  import ProtocolAnalysis from './ProtocolAnalysis.svelte';
  import ProtocolRecords from './ProtocolRecords.svelte';
  import type { BatchSummary, OneByOneCheck, ProtocolFinding, ProtocolOneByOne, ProtocolReport, ProtocolRun } from '$lib/defence/types';

  let { flash }: { flash: (m: string, ms?: number) => void } = $props();

  type Part = 'runs' | 'batch' | 'oneByOne';
  let part = $state<Part>('runs');
  const PARTS: [Part, TranslationKey][] = [
    ['runs', 'adminDefenceProtocolRuns'],
    ['batch', 'adminDefenceProtocolBatch'],
    ['oneByOne', 'adminDefenceProtocolOneByOne'],
  ];

  // ── Партии ──
  let runs = $state<ProtocolRun[]>([]);
  let runsLoaded = $state(false);
  let openId = $state<string | null>(null);
  let report = $state<ProtocolReport | null>(null);
  let busy = $state(false);

  // Куда перейти в таблицах записей: `n` растёт при каждом нажатии «Показать этот шаг».
  let focus = $state<{ wave: number; tick: number; code: string; n: number } | null>(null);
  function showStep(w: number, tk: number, code: string) {
    focus = { wave: w, tick: tk, code, n: (focus?.n ?? 0) + 1 };
    document.getElementById('protocol-records')?.scrollIntoView({ behavior: 'smooth', block: 'start' });
  }

  const when = (iso: string) => new Date(iso).toLocaleString($lang);
  const fail = (err: unknown) => flash(err instanceof ApiError ? err.message : String(err));

  async function loadRuns() {
    try {
      runs = await api.adminDefenceProtocolRuns();
    } catch (err) {
      fail(err);
    }
    runsLoaded = true;
  }
  // Первым открывается разбор самой свежей сыгранной партии: список сам ничего не объясняет.
  onMount(async () => {
    await loadRuns();
    const newest = runs.find((r) => !unplayed(r));
    if (newest && !openId) void open(newest.runId);
  });

  async function open(id: string, fresh = false) {
    openId = id;
    report = null;
    focus = null;
    busy = true;
    try {
      const got = await api.adminDefenceProtocolReport(id);
      // Пока шёл запрос, открыли другую партию: этот ответ уже не нужен.
      if (openId !== id) return;
      report = got;
      if (fresh) void loadRuns();
      else {
        const r = runs.find((x) => x.runId === id);
        if (r) {
          r.errors = report.report.errorCount;
          r.warns = report.report.warnCount;
        }
      }
    } catch (err) {
      fail(err);
    }
    if (openId === id) busy = false;
  }

  const num = (v: string) => (v.trim() === '' || Number.isNaN(Number(v)) ? undefined : Number(v));

  async function download() {
    if (!openId) return;
    try {
      const blob = await api.adminDefenceProtocolExport(openId);
      const url = URL.createObjectURL(blob);
      const a = document.createElement('a');
      a.href = url;
      a.download = `defence-${openId}.ndjson`;
      a.click();
      URL.revokeObjectURL(url);
    } catch (err) {
      fail(err);
    }
  }

  const errorsOf = (r: ProtocolRun) => (r.errors === null ? null : r.errors);
  /** Партия, в которой записан только старт: ни одной волны не сыграно. */
  const unplayed = (r: ProtocolRun) => r.records <= 2;
  function outcomeOf(r: ProtocolRun): string {
    if (unplayed(r)) return $t('adminDefenceProtocolUnplayed');
    if (r.status === 'won') return $t('adminDefenceProtocolOutcomeWon');
    if (r.status === 'lost') return $t('adminDefenceProtocolOutcomeLost').replace('{n}', String(r.waveNo + 1));
    return $t('adminDefenceProtocolOutcomeActive').replace('{n}', String(r.waveNo + 1));
  }
  function defectsOf(r: ProtocolRun): string {
    if (unplayed(r)) return '—';
    if (r.errors === null) return $t('adminDefenceProtocolNotChecked');
    if (r.errors > 0) return $t('adminDefenceProtocolDefectsErrors').replace('{e}', String(r.errors));
    if ((r.warns ?? 0) > 0) return $t('adminDefenceProtocolDefectsWarns').replace('{w}', String(r.warns));
    return $t('adminDefenceProtocolDefectsNone');
  }
  const defectsClass = (r: ProtocolRun) => ((r.errors ?? 0) > 0 ? 'bad' : (r.warns ?? 0) > 0 ? 'warnc' : r.errors === null ? '' : 'ok');
  const sevText = (f: ProtocolFinding) => $t(f.sev === 'error' ? 'adminDefenceProtocolError' : 'adminDefenceProtocolWarn');

  // ── Пакетный прогон ──
  let games = $state(30);
  let from = $state(0);
  let batch = $state<BatchSummary | null>(null);
  let batchBusy = $state(false);

  // Разбор одной партии бота: тот же отчёт, что у записанной партии.
  let botGame = $state(0);
  let botReport = $state<ProtocolReport | null>(null);
  let botBusy = $state(false);
  async function runBot() {
    botBusy = true;
    try {
      botReport = await api.adminDefenceProtocolBotRun(Math.max(0, Math.floor(botGame) || 0));
    } catch (err) {
      fail(err);
    }
    botBusy = false;
  }

  async function runBatch() {
    batchBusy = true;
    try {
      batch = await api.adminDefenceProtocolBatch({ games: Math.max(1, Math.min(60, Math.floor(games) || 1)), from: Math.max(0, Math.floor(from) || 0) });
    } catch (err) {
      fail(err);
    }
    batchBusy = false;
  }

  /** Название улучшения для игрока (`defenceUp3<Имя>`); нет перевода — сам идентификатор. */
  function upName(id: string): string {
    const key = `defenceUp3${id.charAt(0).toUpperCase()}${id.slice(1)}` as TranslationKey;
    const text = $t(key);
    return text && text !== key ? text : id;
  }
  const batchErrors = $derived(batch ? batch.results.reduce((s, r) => s + r.errors, 0) : 0);
  const sortedUps = $derived(batch ? [...batch.upgrades].sort((a, b) => b.games - a.games) : []);

  // ── Проверка по одному ──
  let each = $state<ProtocolOneByOne | null>(null);
  let eachBusy = $state(false);

  async function runEach() {
    eachBusy = true;
    try {
      each = await api.adminDefenceProtocolOneByOne();
    } catch (err) {
      fail(err);
    }
    eachBusy = false;
  }
  const eachTotal = $derived(each ? each.upgrades.length + each.items.length + each.rewards.length + each.boosts.length + each.weapons.length : 0);
  const groups = $derived<[TranslationKey, OneByOneCheck[]][]>(
    each
      ? [
          ['adminDefenceUpgrades', each.upgrades.map((p) => ({ name: `${upName(p.up)} · ${$t('adminDefenceProtocolRank')} ${p.rank}`, ok: p.ok, note: p.note }))],
          ['adminDefenceProtocolItems', each.items],
          ['adminDefenceProtocolRewards', each.rewards],
          ['adminDefenceProtocolBoosts', each.boosts],
          ['adminDefenceWeapons', each.weapons],
        ]
      : [],
  );
</script>

<p class="text">{$t('adminDefenceProtocolIntro')}</p>

<div class="tabs" role="tablist">
  {#each PARTS as [id, key] (id)}
    <button type="button" role="tab" aria-selected={part === id} class:on={part === id} onclick={() => (part = id)}>{$t(key)}</button>
  {/each}
</div>

{#if part === 'runs'}
  <div class="bar">
    <button type="button" onclick={loadRuns}>{$t('adminDefenceProtocolRefresh')}</button>
  </div>
  {#if !runsLoaded}
    <p>…</p>
  {:else if runs.length === 0}
    <p class="none">{$t('adminDefenceProtocolNoRuns')}</p>
  {:else}
    <p class="text">{$t('adminDefenceProtocolListHint')}</p>
    <table class="dtable">
      <thead>
        <tr>
          <th>{$t('adminDefenceProtocolColStarted')}</th>
          <th>{$t('adminDefenceProtocolColOutcome')}</th>
          <th>{$t('adminDefenceProtocolColDefects')}</th>
          <th></th>
        </tr>
      </thead>
      <tbody>
        {#each runs as r (r.runId)}
          <tr class:sel={openId === r.runId} class="clickable" onclick={() => open(r.runId)}>
            <td>{when(r.startedAt)}{r.guest ? ' · ' + $t('adminDefenceProtocolGuest') : ''}{r.hard ? ' ★' : ''}</td>
            <td>{outcomeOf(r)}</td>
            <td class={defectsClass(r)}>{defectsOf(r)}</td>
            <td><button type="button" class="primary" onclick={(e) => { e.stopPropagation(); void open(r.runId); }}>{$t('adminDefenceProtocolOpen')}</button></td>
          </tr>
        {/each}
      </tbody>
    </table>
  {/if}

  {#if openId}
    <section class="card">
      {#if busy || !report}
        <p>{$t('adminDefenceProtocolBusy')}</p>
      {:else}
        <div class="bar">
          <strong>{report.records} {$t('adminDefenceProtocolColRecords').toLowerCase()}</strong>
          <button type="button" onclick={() => open(openId!, true)}>{$t('adminDefenceProtocolCheck')}</button>
          <button type="button" onclick={download}>{$t('adminDefenceProtocolDownload')}</button>
        </div>
        <ProtocolAnalysis analysis={report.analysis} onShow={(w, tk, code) => showStep(w, tk, code)} />
        <h4>{$t('adminDefenceProtocolFindings')}</h4>
        {#if report.report.findings.length === 0}
          <p class="ok">{$t('adminDefenceProtocolClean')}</p>
        {:else}
          <div class="chips">
            {#each report.report.totals as [code, n] (code)}<span class="chip">{code} · {n}</span>{/each}
          </div>
          <table class="dtable">
            <thead>
              <tr>
                <th></th>
                <th>{$t('adminDefenceProtocolCode')}</th>
                <th>{$t('adminDefenceProtocolWave')}</th>
                <th>{$t('adminDefenceProtocolStep')}</th>
                <th>{$t('adminDefenceProtocolMessage')}</th>
                <th></th>
              </tr>
            </thead>
            <tbody>
              {#each report.report.findings as f, i (i)}
                <tr class:bad={f.sev === 'error'}>
                  <td>{sevText(f)}</td>
                  <td><code>{f.code}</code></td>
                  <td>{f.wave}</td>
                  <td>{f.tick}</td>
                  <td class="msg">{f.msg}</td>
                  <td><button type="button" onclick={() => showStep(f.wave, f.tick, f.code)}>{$t('adminDefenceProtocolShowStep')}</button></td>
                </tr>
              {/each}
            </tbody>
          </table>
        {/if}
        <h4>{$t('adminDefenceProtocolChecked')}</h4>
        <div class="chips">
          {#each report.report.checked as [what, n] (what)}<span class="chip dim">{what} · {n}</span>{/each}
        </div>

        <h4 id="protocol-records">{$t('adminDefenceProtocolRecords')}</h4>
        <ProtocolRecords runId={openId!} findings={report.report.findings} explained={report.analysis.explained} {focus} {flash} />
      {/if}
    </section>
  {/if}
{:else if part === 'batch'}
  <h4>{$t('adminDefenceAnBotTitle')}</h4>
  <p class="text">{$t('adminDefenceAnBotText')}</p>
  <div class="filters">
    <label>{$t('adminDefenceAnBotNumber')} <input type="number" min="0" bind:value={botGame} /></label>
    <button type="button" class="primary" disabled={botBusy} onclick={runBot}>{botBusy ? $t('adminDefenceProtocolBusy') : $t('adminDefenceAnBotShow')}</button>
  </div>
  {#if botReport}
    <section class="card"><ProtocolAnalysis analysis={botReport.analysis} /></section>
  {/if}
  <h4>{$t('adminDefenceProtocolBatch')}</h4>
  <p class="text">{$t('adminDefenceProtocolBatchText')}</p>
  <div class="filters">
    <label>{$t('adminDefenceProtocolGames')} <input type="number" min="1" max="60" bind:value={games} /></label>
    <label>{$t('adminDefenceProtocolStartFrom')} <input type="number" min="0" bind:value={from} /></label>
    <button type="button" class="primary" disabled={batchBusy} onclick={runBatch}>{batchBusy ? $t('adminDefenceProtocolBusy') : $t('adminDefenceProtocolRun')}</button>
  </div>
  {#if batch}
    <p class={batchErrors ? 'bad' : 'ok'}>
      {$t('adminDefenceProtocolBatchResult').replace('{n}', String(batch.games)).replace('{w}', String(batch.wins)).replace('{r}', String(batch.records)).replace('{e}', String(batchErrors))}
    </p>
    {#if batch.findings.length === 0}
      <p class="ok">{$t('adminDefenceProtocolClean')}</p>
    {:else}
      <table class="dtable">
        <tbody>
          {#each batch.findings as [name, f], i (i)}
            <tr class:bad={f.sev === 'error'}>
              <td>{sevText(f)}</td>
              <td><code>{f.code}</code></td>
              <td>{name} · {$t('adminDefenceProtocolWave')} {f.wave} · {$t('adminDefenceProtocolStep')} {f.tick}</td>
              <td class="msg">{f.msg}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    {/if}
    <h4>{$t('adminDefenceProtocolChecked')}</h4>
    <div class="chips">
      {#each batch.checked as [what, n] (what)}<span class="chip dim">{what} · {n}</span>{/each}
    </div>
    {#if batch.neverTaken.length}
      <h4>{$t('adminDefenceProtocolNeverTaken')}</h4>
      <div class="chips">{#each batch.neverTaken as u (u)}<span class="chip">{upName(u)}</span>{/each}</div>
    {/if}
    {#if batch.neverBought.length}
      <h4>{$t('adminDefenceProtocolNeverBought')}</h4>
      <div class="chips">{#each batch.neverBought as u (u)}<span class="chip">{u}</span>{/each}</div>
    {/if}
    <h4>{$t('adminDefenceProtocolUpgrade')}</h4>
    <table class="dtable">
      <thead>
        <tr><th>{$t('adminDefenceProtocolUpgrade')}</th><th>{$t('adminDefenceProtocolTaken')}</th><th>{$t('adminDefenceProtocolWon')}</th><th>{$t('adminDefenceProtocolWinShare')}</th></tr>
      </thead>
      <tbody>
        {#each sortedUps as u (u.up)}
          <tr><td>{upName(u.up)}</td><td>{u.games}</td><td>{u.wins}</td><td>{Math.round((u.wins / u.games) * 100)}</td></tr>
        {/each}
      </tbody>
    </table>
  {/if}
{:else}
  <p class="text">{$t('adminDefenceProtocolOneByOneText')}</p>
  <div class="bar">
    <button type="button" class="primary" disabled={eachBusy} onclick={runEach}>{eachBusy ? $t('adminDefenceProtocolBusy') : $t('adminDefenceProtocolOneByOneRun')}</button>
  </div>
  {#if each}
    <p class={each.failed ? 'bad' : 'ok'}>
      {each.failed ? $t('adminDefenceProtocolOneByOneFailed').replace('{n}', String(each.failed)) : $t('adminDefenceProtocolOneByOneOk').replace('{n}', String(eachTotal))}
    </p>
    {#each groups as [title, checks] (title)}
      <h4>{$t(title)}</h4>
      <ul class="checks">
        {#each checks as c, i (i)}
          <li class:bad={!c.ok}>
            <span class="mark">{c.ok ? '✓' : '✗'}</span>
            <span class="name">{c.name}</span>
            <span class="note">{c.note}</span>
          </li>
        {/each}
      </ul>
    {/each}
  {/if}
{/if}

<style>
  .text {
    margin-bottom: 0.7rem;
    color: #6f3b24;
  }
  .tabs,
  .bar,
  .filters,
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 0.4rem;
    align-items: center;
    margin-bottom: 0.7rem;
  }
  button {
    padding: 0.3rem 0.7rem;
    border: 1px solid #d8c6b1;
    background: #fffaf2;
    font-size: 0.78rem;
    cursor: pointer;
  }
  button.on,
  button.primary {
    background: #34251c;
    color: #f8f1e7;
    border-color: #34251c;
  }
  button:disabled {
    opacity: 0.5;
    cursor: default;
  }
  .dtable {
    width: 100%;
    border-collapse: collapse;
    font-size: 0.8rem;
    margin-bottom: 0.8rem;
  }
  .dtable th,
  .dtable td {
    padding: 0.3rem 0.5rem;
    border-bottom: 1px solid #ecdfce;
    text-align: left;
    vertical-align: top;
  }
  .dtable th {
    color: #8a6a55;
    font-weight: normal;
    font-size: 0.72rem;
    text-transform: uppercase;
    letter-spacing: 0.06em;
  }
  tr.clickable {
    cursor: pointer;
  }
  .warnc {
    color: #8a5a10;
  }
  tr.sel {
    background: #f4e9d8;
  }
  .bad {
    color: #a3361a;
  }
  .ok {
    color: #2f6b3a;
  }
  .none {
    color: #8a6a55;
  }
  .msg {
    word-break: break-word;
  }
  .card {
    border: 1px solid #d8c6b1;
    background: #fffaf2;
    padding: 0.8rem;
    margin-top: 0.8rem;
  }
  h4 {
    margin: 0.9rem 0 0.4rem;
    font-size: 0.75rem;
    text-transform: uppercase;
    letter-spacing: 0.08em;
    color: #6f3b24;
  }
  .chip {
    padding: 0.15rem 0.5rem;
    border: 1px solid #d8c6b1;
    font-size: 0.74rem;
    background: #fffaf2;
  }
  .chip.dim {
    color: #8a6a55;
  }
  .filters label {
    display: grid;
    gap: 0.15rem;
    font-size: 0.72rem;
    color: #8a6a55;
  }
  .filters input {
    padding: 0.25rem 0.4rem;
    border: 1px solid #d8c6b1;
    background: #fff;
    width: 7rem;
    font-size: 0.8rem;
  }
  .checks {
    list-style: none;
    margin: 0 0 0.6rem;
    padding: 0;
    font-size: 0.78rem;
  }
  .checks li {
    padding: 0.25rem 0.2rem;
    border-bottom: 1px solid #ecdfce;
  }
  .checks li {
    display: grid;
    grid-template-columns: 1.2rem 14rem minmax(0, 1fr);
    gap: 0.5rem;
  }
  .checks .note {
    color: #8a6a55;
    word-break: break-word;
  }
  .checks li.bad .note {
    color: #a3361a;
  }
</style>
