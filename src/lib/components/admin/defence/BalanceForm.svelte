<script lang="ts">
  // Раздел «Баланс» (§ 32, TASKS-DEFENCE-BALANCE.md): все числа «Обороны
  // работы» формой. Черновик живёт в форме; сохранение показывает «Было → Станет»,
  // пишет запись в историю и действует на новые партии. Числа и их границы
  // приходят с сервера (`fields`), поэтому новое число в движке появляется здесь
  // само; подпись ему дают в `balanceLabels.ts`.
  import { onMount } from 'svelte';
  import { t, lang, type TranslationKey } from '$lib/i18n';
  import { api, ApiError } from '$lib/api';
  import type { BalanceField, BalanceNumbers, BalancePreset, BalanceView } from '$lib/defence/types';
  import BalanceFieldRow from './BalanceField.svelte';
  import CheckRows from './CheckRows.svelte';
  import PestMatrix from './PestMatrix.svelte';
  import { runChecks, type CheckRow } from './probeTools';
  import { BALANCE_GROUPS, BALANCE_LABELS, BALANCE_ORDER, BALANCE_SUB, BALANCE_SUB_NAMES } from './balanceLabels';
  import { MAIN_NUMBERS, MATRIX_PATHS, PEST_COLS, changedPaths, defaultsOf, flatten, nest, shownText, toShown, unitKey, withDefaults } from './balanceTools';

  let { flash, ondirty } = $props<{ flash: (message: string, ms?: number) => void; ondirty?: (n: number) => void }>();

  let view = $state<BalanceView | null>(null);
  let draft = $state<Record<string, number>>({});
  let saved = $state<Record<string, number>>({});
  let tab = $state<'common' | 'hard'>('common');
  let group = $state('main');
  let query = $state('');
  let panel = $state<null | 'presets' | 'history' | 'io' | 'check'>(null);
  let busy = $state(false);
  let confirming = $state(false);
  let note = $state('');
  let presetName = $state('');
  let ioText = $state('');
  let check = $state<CheckRow[] | null>(null);
  /** Прогон по сохранённым числам: с ним сравнивается прогон по черновику. */
  let checkBase = $state<CheckRow[] | null>(null);
  let checking = $state(false);
  let checkReq = $state({ level: 1, hard: false });
  let checkSeq = 0;
  let lastKey = '';

  const ru = $derived($lang === 'ru' || $lang === 'uk');
  const fields = $derived(view?.fields ?? []);
  const byPath = $derived(new Map(fields.map((f) => [f.path, f])));
  const defaults = $derived(defaultsOf(fields));
  const MAIN = { key: 'main', name: { en: 'Main numbers', ru: 'Главные числа' } };
  const groups = $derived([MAIN, ...BALANCE_GROUPS.filter((g) => g.key !== 'hard')]);
  const mainSet: ReadonlySet<string> = new Set(MAIN_NUMBERS);
  const colName = (c: string) => $t(`adminBalCol_${c}` as TranslationKey);
  const labelOf = (path: string) => {
    const l = BALANCE_LABELS[path];
    return l ? (ru ? l.ru : l.en) : path;
  };
  const nameOf = (n: { en: string; ru: string }) => (ru ? n.ru : n.en);
  const unitText = (f: BalanceField) => (f.unit === 'count' || f.unit === 'health' ? '' : $t(unitKey(f) as never));
  const groupOf = (path: string) => path.split('.')[0];

  const changed = $derived(view ? changedPaths(fields, draft, saved) : []);
  const changedByGroup = $derived.by(() => {
    const out: Record<string, number> = {};
    for (const p of changedPaths(fields, draft, defaults)) {
      out[groupOf(p)] = (out[groupOf(p)] ?? 0) + 1;
      if (mainSet.has(p)) out.main = (out.main ?? 0) + 1;
    }
    return out;
  });
  $effect(() => ondirty?.(changed.length));
  const activeGroup = $derived(tab === 'hard' ? 'hard' : group);
  const needle = $derived(query.trim().toLowerCase());

  /** Числа выбранной группы (или все, что нашёл поиск), по подгруппам. */
  const sections = $derived.by(() => {
    const paths = BALANCE_ORDER.filter((p) => byPath.has(p)).filter((p) => {
      if (needle) return labelOf(p).toLowerCase().includes(needle) || p.toLowerCase().includes(needle);
      if (activeGroup === 'main') return mainSet.has(p);
      // Вредители, что в таблице, в списке не повторяются.
      if (activeGroup === 'pests' && MATRIX_PATHS.has(p)) return false;
      return groupOf(p) === activeGroup;
    });
    const out: { key: string; title: string; paths: string[] }[] = [];
    for (const p of paths) {
      const sub = needle || activeGroup === 'main' ? `${groupOf(p)}/${BALANCE_SUB[p] ?? ''}` : (BALANCE_SUB[p] ?? '');
      let s = out.find((x) => x.key === sub);
      if (!s) {
        const g = groupOf(p);
        const own = BALANCE_SUB_NAMES[g]?.[BALANCE_SUB[p] ?? ''];
        const gname = BALANCE_GROUPS.find((x) => x.key === g)?.name;
        const title = needle || activeGroup === 'main' ? `${gname ? nameOf(gname) : g}${own ? ' · ' + nameOf(own) : ''}` : own ? nameOf(own) : '';
        s = { key: sub, title, paths: [] };
        out.push(s);
      }
      s.paths.push(p);
    }
    return out;
  });

  function take(v: BalanceView) {
    view = v;
    saved = withDefaults(v.fields, v.balance);
    draft = { ...saved };
  }

  async function load() {
    try {
      take(await api.adminGetDefenceBalance());
    } catch (err) {
      flash(err instanceof ApiError ? err.message : String(err));
    }
  }
  onMount(load);

  function setNumber(path: string, v: number) {
    draft[path] = v;
  }

  function resetGroup(key: string) {
    for (const f of fields) if (key === 'main' ? mainSet.has(f.path) : groupOf(f.path) === key) draft[f.path] = f.default;
  }

  function resetAll() {
    draft = { ...defaults };
  }

  function put(n: BalanceNumbers) {
    draft = withDefaults(fields, n);
  }

  function applyPreset(p: BalancePreset) {
    put(p.balance);
    panel = null;
  }

  const presetName_ = (p: BalancePreset) =>
    p.builtin ? $t(({ light: 'adminBalPresetLight', normal: 'adminBalPresetNormal', strict: 'adminBalPresetStrict' } as const)[p.id as 'light'] ?? ('adminBalPresetNormal' as never)) : p.name;

  async function savePreset() {
    if (!presetName.trim() || busy) return;
    busy = true;
    try {
      const presets = await api.adminSaveDefenceBalancePreset(presetName.trim(), nest(draft));
      if (view) view.presets = presets;
      presetName = '';
      flash($t('adminBalSaved'));
    } catch (err) {
      flash(err instanceof ApiError ? err.message : String(err));
    }
    busy = false;
  }

  async function removePreset(p: BalancePreset) {
    busy = true;
    try {
      const presets = await api.adminDeleteDefenceBalancePreset(p.id);
      if (view) view.presets = presets;
    } catch (err) {
      flash(err instanceof ApiError ? err.message : String(err));
    }
    busy = false;
  }

  async function loadRecord(id: number) {
    busy = true;
    try {
      put(await api.adminDefenceBalanceRecord(id));
      panel = null;
    } catch (err) {
      flash(err instanceof ApiError ? err.message : String(err));
    }
    busy = false;
  }

  async function rollback(id: number) {
    busy = true;
    try {
      await api.adminRollbackDefenceBalance(id);
      await load();
      flash($t('adminBalRolledBack'));
    } catch (err) {
      flash(err instanceof ApiError ? err.message : String(err));
    }
    busy = false;
  }

  async function save() {
    busy = true;
    try {
      const r = await api.adminSaveDefenceBalance(nest(draft), note);
      confirming = false;
      note = '';
      await load();
      const extra = [
        r.clamped.length ? $t('adminBalClamped').replace('{n}', String(r.clamped.length)) : '',
        r.warnings.length ? $t('adminBalWarned').replace('{n}', String(r.warnings.length)) : '',
      ].filter(Boolean);
      flash([$t('adminBalSaved'), ...extra].join(' · '), 4000);
    } catch (err) {
      flash(err instanceof ApiError ? err.message : String(err));
    }
    busy = false;
  }

  async function copyJson() {
    try {
      await navigator.clipboard.writeText(JSON.stringify(nest(draft), null, 1));
      flash($t('adminBalCopied'));
    } catch {
      ioText = JSON.stringify(nest(draft), null, 1);
    }
  }

  function importJson() {
    let parsed: unknown;
    try {
      parsed = JSON.parse(ioText);
    } catch {
      flash($t('adminBalImportBad'));
      return;
    }
    if (!parsed || typeof parsed !== 'object' || Array.isArray(parsed)) {
      flash($t('adminBalImportBad'));
      return;
    }
    const flat = flatten(parsed as BalanceNumbers);
    const unknown = Object.keys(flat).filter((p) => !byPath.has(p));
    for (const [p, v] of Object.entries(flat)) {
      const f = byPath.get(p);
      if (f) draft[p] = Math.min(f.hard[1], Math.max(f.hard[0], Math.round(v)));
    }
    flash(unknown.length ? $t('adminBalImportUnknown').replace('{list}', unknown.slice(0, 6).join(', ')) : $t('adminBalSaved'), 5000);
    panel = null;
  }

  /** Проверка идёт сама, пока открыта панель: бот играет три размера отряда за доли секунды. */
  async function runCheck(body: ReturnType<typeof nest>, level: number, hard: boolean, withBase: boolean) {
    const seq = ++checkSeq;
    checking = true;
    try {
      const [now, base] = await Promise.all([runChecks({ balance: body, level, hard }), withBase ? runChecks({ level, hard }) : Promise.resolve(null)]);
      if (seq !== checkSeq) return;
      check = now;
      if (base) checkBase = base;
    } catch (err) {
      if (seq === checkSeq) flash(err instanceof ApiError ? err.message : String(err));
    }
    if (seq === checkSeq) checking = false;
  }

  $effect(() => {
    if (panel !== 'check') return;
    const body = nest(draft);
    const { level, hard } = checkReq;
    const withBase = checkBase === null || lastKey !== `${level}/${hard}/${view?.currentId}`;
    const key = `${level}/${hard}/${view?.currentId}`;
    const timer = setTimeout(() => {
      lastKey = key;
      void runCheck(body, level, hard, withBase);
    }, 450);
    return () => clearTimeout(timer);
  });

  const when = (iso: string) => new Date(iso).toLocaleString($lang);
</script>

{#snippet rows(paths: string[])}
  {#each paths as p (p)}
    {@const f = byPath.get(p)!}
    <BalanceFieldRow field={f} label={labelOf(p)} value={draft[p] ?? f.default} saved={saved[p] ?? f.default} onchange={(v) => setNumber(p, v)} />
  {/each}
{/snippet}

{#if !view}
  <p class="text-[#6f3b24]">{$t('adminBalLoading')}</p>
{:else}
  <div class="bal">
    <p class="intro">{$t('adminBalIntro')}</p>

    <div class="bar">
      <div class="tabs" role="tablist">
        <button type="button" role="tab" aria-selected={tab === 'common'} class:on={tab === 'common'} onclick={() => (tab = 'common')}>{$t('adminBalCommon')}</button>
        <button type="button" role="tab" aria-selected={tab === 'hard'} class:on={tab === 'hard'} onclick={() => (tab = 'hard')}>{$t('adminBalHardTab')}</button>
      </div>
      <input class="search" type="search" placeholder={$t('adminBalSearch')} bind:value={query} aria-label={$t('adminBalSearch')} />
      <span class="count" class:some={changed.length > 0}>{changed.length ? $t('adminBalChanged').replace('{n}', String(changed.length)) : $t('adminBalNoChanges')}</span>
      <div class="tools">
        <button type="button" class:on={panel === 'presets'} onclick={() => (panel = panel === 'presets' ? null : 'presets')}>{$t('adminBalPresets')}</button>
        <button type="button" class:on={panel === 'history'} onclick={() => (panel = panel === 'history' ? null : 'history')}>{$t('adminBalHistory')}</button>
        <button type="button" class:on={panel === 'io'} onclick={() => (panel = panel === 'io' ? null : 'io')}>JSON</button>
        <button type="button" class:on={panel === 'check'} onclick={() => (panel = panel === 'check' ? null : 'check')}>{$t('adminBalCheck')}</button>
        <button type="button" onclick={resetAll}>{$t('adminBalResetAll')}</button>
        <button type="button" class="primary" disabled={!changed.length || busy} onclick={() => (confirming = true)}>{$t('adminBalSave')}</button>
      </div>
    </div>

    {#if panel === 'presets'}
      <section class="panel">
        <ul class="plain">
          {#each view.presets as p (p.id)}
            <li>
              <b>{presetName_(p)}</b>
              <button type="button" onclick={() => applyPreset(p)}>{$t('adminBalPresetApply')}</button>
              {#if !p.builtin}<button type="button" class="danger" disabled={busy} onclick={() => removePreset(p)}>{$t('adminBalPresetDelete')}</button>{/if}
            </li>
          {/each}
        </ul>
        <form class="inline" onsubmit={(e) => { e.preventDefault(); void savePreset(); }}>
          <input type="text" maxlength="60" placeholder={$t('adminBalPresetName')} bind:value={presetName} />
          <button type="submit" disabled={busy || !presetName.trim()}>{$t('adminBalPresetSave')}</button>
        </form>
      </section>
    {:else if panel === 'history'}
      <section class="panel">
        <ul class="plain">
          {#each view.history as h (h.id)}
            <li>
              <span class="mono">#{h.id}</span>
              <span>{when(h.createdAt)}</span>
              <span class="dim">{h.author}</span>
              <span class="grow">{h.note || '—'} <span class="dim">· {$t('adminBalHistoryChanged').replace('{n}', String(h.changed))}</span></span>
              {#if h.id === view.currentId}<em>{$t('adminBalHistoryNow')}</em>{:else}
                <button type="button" disabled={busy} onclick={() => loadRecord(h.id)}>{$t('adminBalHistoryLoad')}</button>
                <button type="button" class="danger" disabled={busy} onclick={() => rollback(h.id)}>{$t('adminBalHistoryRollback')}</button>
              {/if}
            </li>
          {/each}
        </ul>
      </section>
    {:else if panel === 'io'}
      <section class="panel">
        <div class="inline">
          <button type="button" onclick={copyJson}>{$t('adminBalExport')}</button>
        </div>
        <textarea rows="6" placeholder={$t('adminBalImportHint')} bind:value={ioText}></textarea>
        <div class="inline"><button type="button" disabled={!ioText.trim()} onclick={importJson}>{$t('adminBalImportApply')}</button></div>
      </section>
    {:else if panel === 'check'}
      <section class="panel">
        <p class="dim">{$t('adminBalCheckText')}</p>
        <div class="inline">
          <label>{$t('adminDefenceProbeLevel')} <input type="number" min="1" max="10" class="w14" bind:value={checkReq.level} /></label>
          <label class="inline"><input type="checkbox" bind:checked={checkReq.hard} /> {$t('defenceHard')}</label>
          <span class="dim">{checking ? $t('adminBalChecking') : $t('adminBalCheckLive')}</span>
        </div>
        {#if check}
          <CheckRows rows={check} base={checkBase} pending={checking} />
        {/if}
      </section>
    {/if}

    <div class="body">
      {#if tab === 'common' && !needle}
        <nav class="side" aria-label={$t('adminDefenceBalance')}>
          {#each groups as g (g.key)}
            <button type="button" class:on={group === g.key} onclick={() => (group = g.key)}>
              <span>{nameOf(g.name)}</span>
              {#if changedByGroup[g.key]}<i>{changedByGroup[g.key]}</i>{/if}
            </button>
          {/each}
        </nav>
      {/if}
      <div class="fields">
        {#if tab === 'hard' && !needle}<p class="dim">{$t('adminBalHardText')}</p>{/if}
        {#if !needle && activeGroup !== 'hard'}
          <div class="groupbar">
            <h3>{nameOf(groups.find((g) => g.key === activeGroup)?.name ?? { en: activeGroup, ru: activeGroup })}</h3>
            <button type="button" onclick={() => resetGroup(activeGroup)}>{$t('adminBalResetGroup')}</button>
          </div>
        {/if}
        {#if activeGroup === 'main' && !needle}<p class="dim">{$t('adminBalMainText')}</p>{/if}
        {#if activeGroup === 'pests' && !needle}
          <PestMatrix {byPath} {draft} {saved} {colName} onchange={setNumber} />
        {/if}
        {#each sections as s (s.key)}
          {#if s.title}
            <details open class="sub">
              <summary>{s.title}</summary>
              {@render rows(s.paths)}
            </details>
          {:else}
            <div class="sub">{@render rows(s.paths)}</div>
          {/if}
        {:else}
          <p class="dim">{$t('adminBalNoMatch')}</p>
        {/each}
      </div>
    </div>
  </div>

  {#if confirming}
    <div class="shade" role="presentation" onclick={() => (confirming = false)}></div>
    <div class="dialog" role="dialog" aria-modal="true" aria-label={$t('adminBalDiffTitle')}>
      <h3>{$t('adminBalDiffTitle')}</h3>
      <table>
        <tbody>
          {#each changed as p (p)}
            {@const f = byPath.get(p)!}
            {@const v = draft[p]}
            <tr class:odd={v < f.soft[0] || v > f.soft[1]}>
              <td>{labelOf(p)}</td>
              <td class="r">{shownText(f, saved[p] ?? f.default, unitText(f))}</td>
              <td>→</td>
              <td class="r"><b>{shownText(f, v, unitText(f))}</b></td>
              <td class="w">{#if v < f.soft[0] || v > f.soft[1]}⚠{/if}</td>
            </tr>
          {/each}
        </tbody>
      </table>
      <textarea rows="2" maxlength="300" placeholder={$t('adminBalNote')} bind:value={note}></textarea>
      <div class="inline end">
        <button type="button" onclick={() => (confirming = false)}>{$t('adminBalCancel')}</button>
        <button type="button" class="primary" disabled={busy} onclick={save}>{$t('adminBalConfirm')}</button>
      </div>
    </div>
  {/if}
{/if}

<style>
  .bal {
    display: grid;
    gap: 0.8rem;
  }
  .intro {
    color: #6f3b24;
    max-width: 60rem;
  }
  .bar {
    position: sticky;
    top: 0;
    z-index: 5;
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem 0.9rem;
    align-items: center;
    padding: 0.55rem 0.7rem;
    background: #fffaf2;
    border: 1px solid #d8c6b1;
  }
  .tabs {
    display: flex;
  }
  button {
    padding: 0.3rem 0.7rem;
    border: 1px solid #d8c6b1;
    background: #fffaf2;
    font-size: 0.78rem;
    cursor: pointer;
  }
  button.on,
  .tabs button.on {
    background: #34251c;
    color: #f8f1e7;
    border-color: #34251c;
  }
  button.primary {
    background: #6f3b24;
    color: #f8f1e7;
    border-color: #6f3b24;
  }
  button.danger {
    color: #b3361c;
  }
  button:disabled {
    opacity: 0.4;
    cursor: default;
  }
  .search {
    min-width: 10rem;
    padding: 0.3rem 0.5rem;
    border: 1px solid #d8c6b1;
    background: #fff;
  }
  .count {
    font-size: 0.78rem;
    color: #8a6a55;
  }
  .count.some {
    color: #c65f3c;
    font-weight: 600;
  }
  .tools {
    display: flex;
    flex-wrap: wrap;
    gap: 0.35rem;
    margin-left: auto;
  }
  .panel {
    padding: 0.7rem;
    border: 1px solid #d8c6b1;
    background: #fffaf2;
    display: grid;
    gap: 0.6rem;
  }
  .plain {
    list-style: none;
    padding: 0;
    margin: 0;
    display: grid;
    gap: 0.35rem;
  }
  .plain li {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
    align-items: center;
    font-size: 0.82rem;
  }
  .grow {
    flex: 1 1 12rem;
  }
  .dim {
    color: #8a6a55;
    font-size: 0.78rem;
  }
  .mono {
    font-variant-numeric: tabular-nums;
    color: #8a6a55;
  }
  .inline {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
    align-items: center;
  }
  .end {
    justify-content: flex-end;
  }
  .w14 {
    width: 3.5rem;
    border: 1px solid #d8c6b1;
    padding: 0.15rem 0.3rem;
  }
  textarea,
  .inline input[type='text'] {
    border: 1px solid #d8c6b1;
    background: #fff;
    padding: 0.35rem 0.5rem;
    width: 100%;
    font: inherit;
  }
  .inline input[type='text'] {
    width: 14rem;
  }
  .body {
    display: grid;
    grid-template-columns: 13rem minmax(0, 1fr);
    gap: 1rem;
    align-items: start;
  }
  .body:not(:has(.side)) {
    grid-template-columns: minmax(0, 1fr);
  }
  .side {
    position: sticky;
    top: 4.4rem;
    display: grid;
    gap: 0.2rem;
  }
  .side button {
    display: flex;
    justify-content: space-between;
    align-items: center;
    text-align: left;
    padding: 0.5rem 0.7rem;
  }
  .side i {
    min-width: 1.3rem;
    padding: 0 0.3rem;
    border-radius: 999px;
    background: #c65f3c;
    color: #fff;
    font-style: normal;
    font-size: 0.68rem;
    text-align: center;
  }
  .side button.on i {
    background: #f8f1e7;
    color: #34251c;
  }
  .fields {
    background: #fffdf8;
    border: 1px solid #d8c6b1;
    min-width: 0;
  }
  .groupbar {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 0.6rem 0.7rem;
    border-bottom: 1px solid #d8c6b1;
  }
  .groupbar h3 {
    font-size: 1rem;
    font-weight: 600;
  }
  .sub summary {
    cursor: pointer;
    padding: 0.45rem 0.7rem;
    background: #f1e6d6;
    font-size: 0.72rem;
    text-transform: uppercase;
    letter-spacing: 0.08em;
    color: #6f3b24;
  }
  .fields > p {
    padding: 0.8rem;
  }
  .shade {
    position: fixed;
    inset: 0;
    background: rgba(52, 37, 28, 0.45);
    z-index: 40;
  }
  .dialog {
    position: fixed;
    z-index: 41;
    top: 6vh;
    left: 50%;
    transform: translateX(-50%);
    width: min(44rem, calc(100vw - 2rem));
    max-height: 86vh;
    overflow: auto;
    padding: 1rem;
    background: #fffaf2;
    border: 2px solid #34251c;
    display: grid;
    gap: 0.7rem;
  }
  .dialog h3 {
    font-size: 1.05rem;
    font-weight: 600;
  }
  .dialog table {
    width: 100%;
    font-size: 0.82rem;
    border-collapse: collapse;
  }
  .dialog td {
    padding: 0.25rem 0.4rem;
    border-bottom: 1px solid #ecdfce;
  }
  .dialog tr.odd {
    background: #fbeae4;
  }
  .r {
    text-align: right;
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }
  .w {
    width: 1.2rem;
    color: #b3361c;
  }
  @media (max-width: 860px) {
    .body {
      grid-template-columns: 1fr;
    }
    .side {
      position: static;
      grid-auto-flow: column;
      overflow-x: auto;
    }
    .side button {
      white-space: nowrap;
      gap: 0.4rem;
    }
    .tools {
      margin-left: 0;
    }
  }
</style>
