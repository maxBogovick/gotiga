<script lang="ts">
  // Стол «Обороны работы» (§ 32, TASKS-WORK-DEFENCE.md § 3.4):
  // рубильник и числа режима, отбор работ и их числа, деревья карт, картинки,
  // волны, баланс, проба ботом и журнал правок. Правила партии — в крейте
  // `defence-core`; здесь только то, что задаёт автор.
  //
  // У каждой вкладки свой черновик и своё сохранение: сохранение одной вкладки
  // не отправляет и не стирает правки другой. Вкладки не размонтируются при
  // переключении, поэтому несохранённое не пропадает; на ярлыке — точка.
  import { onMount } from 'svelte';
  import { t, type TranslationKey } from '$lib/i18n';
  import { api, ApiError } from '$lib/api';
  import type { DefenceChange, DefenceSettings, FxPreset, Group, ShotBuildDef } from '$lib/defence/types';
  import type { BattleCard } from '$lib/types/api';
  import BalanceForm from './defence/BalanceForm.svelte';
  import ChangeLog from './defence/ChangeLog.svelte';
  import EffectsForm from './defence/EffectsForm.svelte';
  import PicturesForm from './defence/PicturesForm.svelte';
  import ProbePanel from './defence/ProbePanel.svelte';
  import ProtocolPanel from './defence/ProtocolPanel.svelte';
  import SettingsForm, { type Basic } from './defence/SettingsForm.svelte';
  import UpgradesList from './defence/UpgradesList.svelte';
  import WaveEditor from './defence/WaveEditor.svelte';
  import DynamicsLab from './defence/DynamicsLab.svelte';
  import ShotCheck from './defence/ShotCheck.svelte';
  import WeaponsForm from './defence/WeaponsForm.svelte';
  import WorksTable from './defence/WorksTable.svelte';

  let { flash } = $props<{ flash: (message: string, ms?: number) => void }>();

  type Section = 'settings' | 'works' | 'pictures' | 'effects' | 'dynamics' | 'shotcheck' | 'weapons' | 'waves' | 'upgrades' | 'balance' | 'probe' | 'protocol' | 'log';
  const TABS: [Section, TranslationKey][] = [
    ['settings', 'adminDefenceSettings'],
    ['works', 'adminDefenceWorks'],
    ['pictures', 'adminDefencePictures'],
    ['effects', 'adminDefenceEffects'],
    ['dynamics', 'adminDefenceDynamics'],
    ['shotcheck', 'adminDefenceShotCheck'],
    ['weapons', 'adminDefenceWeapons'],
    ['waves', 'adminDefenceWaves'],
    ['upgrades', 'adminDefenceUpgrades'],
    ['balance', 'adminDefenceBalance'],
    ['probe', 'adminDefenceProbe'],
    ['protocol', 'adminDefenceProtocol'],
    ['log', 'adminDefenceLog'],
  ];

  /** Настройки, как они на сервере. Черновик «Рубильника и чисел» — `basic`. */
  let server = $state<DefenceSettings | null>(null);
  let basic = $state<Basic>({ enabled: false, dailyDustCap: 60, guestWaves: 3, cameraZoom: 100, shakePercent: 40, guestCards: [], protocol: false, hardOpen: false, coopEnabled: false });
  let cards = $state<BattleCard[]>([]);
  let builtInWaves = $state<Group[][]>([]);
  let section = $state<Section>('settings');
  let busy = $state(false);
  let dirty = $state({ works: 0, waves: false, balance: 0, effects: false });

  let worksRef = $state<WorksTable>();
  let wavesRef = $state<WaveEditor>();
  let logRef = $state<ChangeLog>();
  let effectsRef = $state<EffectsForm>();

  const pick = (s: DefenceSettings): Basic => ({ enabled: s.enabled, dailyDustCap: s.dailyDustCap, guestWaves: s.guestWaves, cameraZoom: s.cameraZoom ?? 100, shakePercent: s.shakePercent ?? 40, guestCards: [...s.guestCards], protocol: s.protocol ?? false, hardOpen: s.hardOpen ?? false, coopEnabled: s.coopEnabled ?? false });
  const savedBasic = $derived(server ? pick(server) : basic);
  const settingsDirty = $derived(!!server && JSON.stringify(basic) !== JSON.stringify(savedBasic));
  const marks = $derived<Record<Section, string>>({
    settings: settingsDirty ? '•' : '',
    works: dirty.works ? `• ${dirty.works}` : '',
    pictures: '',
    effects: dirty.effects ? '•' : '',
    dynamics: '',
    shotcheck: '',
    weapons: '',
    waves: dirty.waves ? '•' : '',
    upgrades: '',
    balance: dirty.balance ? `• ${dirty.balance}` : '',
    probe: '',
    protocol: '',
    log: '',
  });
  const anyDirty = $derived(settingsDirty || dirty.works > 0 || dirty.waves || dirty.balance > 0 || dirty.effects);
  const unitCards = $derived(cards.filter((c) => c.kind === 'unit' && c.status === 'published'));

  onMount(async () => {
    try {
      [server, cards, builtInWaves] = await Promise.all([api.adminGetDefenceSettings(), api.getBattleCards(), api.adminDefenceBuiltInWaves()]);
      basic = pick(server);
    } catch (err) {
      flash(err instanceof ApiError ? err.message : String(err));
    }
  });

  /** Сохранить настройки: сервер получает сохранённое состояние с одним изменённым разделом. */
  async function put(next: DefenceSettings): Promise<boolean> {
    busy = true;
    try {
      server = await api.adminSaveDefenceSettings(next);
      flash($t('adminDefenceSaved'));
      void logRef?.load();
      busy = false;
      return true;
    } catch (err) {
      flash(err instanceof ApiError ? err.message : String(err));
      busy = false;
      return false;
    }
  }

  async function saveBasic() {
    if (server && (await put({ ...server, ...basic, guestCards: [...basic.guestCards] }))) basic = pick(server!);
  }
  async function saveImages(images: Record<string, string>) {
    if (server) await put({ ...server, images });
  }
  async function saveEffects(fxPresets: FxPreset[], cardFx: Record<string, string>, raceFx: Record<string, string>) {
    if (server) await put({ ...server, fxPresets, cardFx, raceFx });
  }
  async function saveShots(shotBuilds: ShotBuildDef[], cardShot: Record<string, string>): Promise<boolean> {
    return server ? put({ ...server, shotBuilds, cardShot }) : false;
  }
  async function saveWeaponSlots(cardWeaponSlots: Record<string, number>): Promise<boolean> {
    return server ? put({ ...server, cardWeaponSlots }) : false;
  }
  function saveWaves(waves: Group[][]) {
    if (server) void put({ ...server, waves });
  }

  /** «В черновик» из журнала: прежнее значение ложится в форму своего раздела. */
  function restore(c: DefenceChange) {
    if (c.section === 'settings') {
      basic = { ...basic, ...(c.before as Partial<Basic>) };
    } else if (c.section === 'pictures') {
      void saveImages(c.before as Record<string, string>);
    } else if (c.section === 'effects') {
      const b = c.before as { presets?: FxPreset[]; cards?: Record<string, string>; races?: Record<string, string> };
      effectsRef?.setDraft(b.presets ?? [], b.cards ?? {}, b.races ?? {});
    } else if (c.section === 'waves') {
      wavesRef?.setDraft(c.before as Group[][]);
    } else if (c.section === 'work') {
      if (!worksRef?.restore(c.subject, c.before as never)) return flash($t('adminDefenceLogGone'));
    }
    if (c.section !== 'pictures') {
      section = (c.section === 'work' ? 'works' : c.section) as Section;
      flash($t('adminDefenceLogRestored'));
    }
  }

  function leaving(e: BeforeUnloadEvent) {
    if (anyDirty) e.preventDefault();
  }
</script>

<svelte:window onbeforeunload={leaving} />

<div class="space-y-4 text-sm text-[#34251c]">
  <p class="text-[#6f3b24]">{$t('adminDefenceIntro')}</p>
  <div class="flex flex-wrap gap-1 text-[11px] uppercase tracking-widest" role="tablist">
    {#each TABS as [id, key] (id)}
      <button
        type="button"
        role="tab"
        aria-selected={section === id}
        class="px-3 py-1 border border-[#d8c6b1] {section === id ? 'bg-[#34251c] text-[#f8f1e7]' : ''}"
        onclick={() => (section = id)}
        >{$t(key)}{#if marks[id]} <span class="text-[#c65f3c]" title={$t('adminDefenceUnsaved')}>{marks[id]}</span>{/if}</button
      >
    {/each}
  </div>

  {#if !server}
    <p>…</p>
  {:else}
    <div hidden={section !== 'settings'}>
      <SettingsForm bind:draft={basic} saved={savedBasic} cards={unitCards} {busy} onsave={saveBasic} />
    </div>
    <div hidden={section !== 'works'}><WorksTable bind:this={worksRef} {flash} ondirty={(n) => (dirty.works = n)} /></div>
    <div hidden={section !== 'pictures'}><PicturesForm images={server.images} {busy} onchange={saveImages} {flash} /></div>
    <div hidden={section !== 'effects'}>
      <EffectsForm bind:this={effectsRef} presets={server.fxPresets ?? []} cardFx={server.cardFx ?? {}} raceFx={server.raceFx ?? {}} cards={unitCards} allSlugs={new Set(cards.map((c) => c.slug))} images={server.images} active={section === 'effects'} {busy} onsave={saveEffects} ondirty={(d) => (dirty.effects = d)} {flash} />
    </div>
    <div hidden={section !== 'dynamics'}>
      {#if section === 'dynamics'}<DynamicsLab images={server.images} {flash} builds={server.shotBuilds ?? []} cardShot={server.cardShot ?? {}} cards={unitCards} onsave={saveShots} />{/if}
    </div>
    <div hidden={section !== 'shotcheck'}>
      {#if section === 'shotcheck'}<ShotCheck {flash} builds={server.shotBuilds ?? []} cardShot={server.cardShot ?? {}} cards={unitCards} />{/if}
    </div>
    <div hidden={section !== 'weapons'}>
      {#if section === 'weapons'}<WeaponsForm cards={unitCards} cardWeaponSlots={server.cardWeaponSlots ?? {}} {busy} onsaveslots={saveWeaponSlots} {flash} />{/if}
    </div>
    <div hidden={section !== 'waves'}>
      <WaveEditor bind:this={wavesRef} saved={server.waves} builtIn={builtInWaves} {busy} onsave={saveWaves} {flash} ondirty={(d) => (dirty.waves = d)} />
    </div>
    <div hidden={section !== 'upgrades'}><UpgradesList /></div>
    <div hidden={section !== 'balance'}><BalanceForm {flash} ondirty={(n) => (dirty.balance = n)} /></div>
    <div hidden={section !== 'probe'}><ProbePanel {flash} /></div>
    <div hidden={section !== 'protocol'}>{#if section === 'protocol'}<ProtocolPanel {flash} />{/if}</div>
    <div hidden={section !== 'log'}><ChangeLog bind:this={logRef} {flash} onrestore={restore} /></div>
  {/if}
</div>
