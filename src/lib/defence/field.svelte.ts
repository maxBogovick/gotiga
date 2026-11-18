// Поле «Обороны работы» на странице: цикл кадров, шаги движка, клавиши и мышь,
// рисование на холсте, картинки и движения карт. Состояние партии и команды
// серверу — в `DefenceSession`; поле только читает её и вызывает её методы.
// Сессия зовёт поле через `hooks`.

import { autoTarget } from './shotControl';
import { tick } from 'svelte';
import { get } from 'svelte/store';
import { t, type TranslationKey } from '$lib/i18n';
import { FLIES, TIER_COLOR, recoil, tierOf, weaponColor, weaponPreset } from './weaponfx';
import type { WeaponKind } from './types';
import { TIER_KEY } from './ui/view';
import { motionFor } from '$lib/battles';
import { sfx } from '$lib/sfx';
import { music } from '$lib/music';
import { loadTrackId, saveTrackId, type TrackId } from '$lib/music-tracks';
import { initMusicVolume } from '$lib/music-volume.svelte';
import type { Motion, MotionOccasion } from '$lib/types/api';
import {
  CELL,
  FIGHTER_RADIUS,
  COLS,
  ROWS,
  HELD_DOWN,
  HELD_LEFT,
  HELD_RIGHT,
  HELD_UP,
  PRESS_ACT,
  PRESS_SPECIAL,
  PRESS_BOOST,
  CHARGE_MAX,
  PRESS_SWITCH,
  ROOM_H,
  ROOM_W,
  WORK_X,
  WORK_Y,
  WORK_RADIUS,
  QUENCH_REACH,
  type Action,
  type DefenceEvent,
} from './engine';
import { draw, FLASH_SECONDS, WEAPON_COLOR, type Flash } from './draw';
import { landSeconds, poses, preload, spanSeconds, type Playing } from './motion';
import { PROJECTILE_KINDS, defaultFor, impactFor, ringOf, type Act } from './attackfx';
import { DYN_NOW, loadDyn, onHit, onShot, type Dyn } from './dynamics';
import type { FxPreset, FxProjectileKind, ShotBuildDef } from './types';
import { CAM_ZOOMS, loadCamMode, saveCamMode, type CamMode } from './camera';
import { Fx, loadFxLevel, saveFxLevel, WAVE_END_HOLD, WAVE_START_HOLD, type FxLevel } from './fx';
import type { DefenceHooks, DefenceSession } from './session.svelte';

export type FieldLabels = { land: Record<string, string>; sec: string; range: string; boss: string; quench: string; wave: string; pests: string; special: string; specialReady: string; boostBar: string; eventSwarm: string; eventDraft: string; eventRush: string; eventIn: string };

/** Какой звук у новых видов: вор — как мышь, вожак — как кот, матка — как моль. */
const SOUND_OF: Record<string, string> = { thief: 'mouse', alpha: 'cat', queen: 'moth' };

/** Радиус круга, который страница рисует на поле после способности. Те же
 *  числа, что в `act()` движка; не совпали — неверен только рисунок. */
const RING: Partial<Record<Action, number>> = { area: 1600, dash: 900, shield: 3000, heal: 3000, slow: 1800 };

// ── Клавиши ──────────────────────────────────────────────────────────
// По `code`, а не по `key`: WASD стоят на тех же местах и в русской
// раскладке.
const MOVE: Record<string, number> = {
  KeyW: HELD_UP,
  ArrowUp: HELD_UP,
  KeyS: HELD_DOWN,
  ArrowDown: HELD_DOWN,
  KeyA: HELD_LEFT,
  ArrowLeft: HELD_LEFT,
  KeyD: HELD_RIGHT,
  ArrowRight: HELD_RIGHT,
};
const ACT: Record<string, number> = { Digit1: PRESS_ACT[0], Digit2: PRESS_ACT[1], Digit3: PRESS_ACT[2], KeyQ: PRESS_SPECIAL };


function hash(s: string): number {
  let h = 2166136261;
  for (let i = 0; i < s.length; i++) h = Math.imul(h ^ s.charCodeAt(i), 16777619);
  return h >>> 0;
}

function image(src: string | null | undefined): HTMLImageElement | null {
  if (!src) return null;
  const img = new Image();
  img.decoding = 'async';
  img.src = src;
  return img;
}

export class DefenceField {
  canvas = $state<HTMLCanvasElement | null>(null);
  box = $state<HTMLDivElement | null>(null);

  private s!: DefenceSession;
  private labels: () => FieldLabels = () => ({ land: {}, sec: '', range: '', boss: '', quench: '', wave: '', pests: '', special: '', specialReady: '', boostBar: '', eventSwarm: '', eventDraft: '', eventRush: '', eventIn: '' });
  private playing: Playing[] = [];
  private workImage: HTMLImageElement | null = null;
  private cardImages: (HTMLImageElement | null)[] = [];
  private pictures = new Map<string, HTMLImageElement>();
  private flashes: Flash[] = [];
  /** Вид удара каждой карты отряда: назначенный пресет или вид по расе. */
  private presetFor = (slot: number): FxPreset | undefined => {
    const card = this.s.squadCards[slot];
    if (!card) return undefined;
    const h = this.s.home;
    const id = h?.cardFx?.[card.slug] ?? (card.raceId ? h?.raceFx?.[card.raceId] : undefined);
    const base = (id ? h?.fxPresets?.find((p) => p.id === id) : undefined) ?? defaultFor(card);
    const b = this.buildFor(slot);
    const kind = PROJECTILE_KINDS.includes(b?.kind as FxProjectileKind) ? (b!.kind as FxProjectileKind) : undefined;
    if (!b || !base || (!kind && !b.color)) return base;
    // Сборка выстрела карты меняет вид и цвет снаряда, остальное — как у вида карты.
    const key = `${base.id}|${b.id}|${b.kind}|${b.color}|${b.color2}`;
    let p = this.buildLooks.get(key);
    if (!p) {
      p = { ...base, projectile: { ...base.projectile, kind: kind ?? base.projectile.kind, color: b.color || base.projectile.color, color2: b.color2 || b.color || base.projectile.color2 } };
      this.buildLooks.set(key, p);
    }
    return p;
  };
  private buildLooks = new Map<string, FxPreset>();
  private buildDyn = new Map<string, Dyn>();
  /** Сборка выстрела карты в этом слоте, если автор назначил. */
  private buildFor = (slot: number): ShotBuildDef | undefined => {
    const card = this.s.squadCards[slot];
    const h = this.s.home;
    const id = card ? h?.cardShot?.[card.slug] : undefined;
    return id ? h?.shotBuilds?.find((b) => b.id === id) : undefined;
  };
  /** Динамика выстрела карты: своя из сборки, иначе общая. На «Минимуме» не действует. */
  private dynFor = (slot: number): Dyn | null => {
    const b = this.fx.level === 'min' ? undefined : this.buildFor(slot);
    if (!b || !Object.keys(b.dynamics).length) return this.fx.dyn;
    const key = `${b.id}|${JSON.stringify(b.dynamics)}`;
    let d = this.buildDyn.get(key);
    if (!d) {
      d = { ...DYN_NOW, ...b.dynamics, id: 'build' } as Dyn;
      this.buildDyn.set(key, d);
    }
    return d;
  };
  /** Последняя способность каждой карты и когда: от неё зависит вид попадания. */
  private lastAct = new Map<number, { act: Act | undefined; at: number }>();
  /** Последнее оружие, что стреляло у карты, и когда: от него зависит вид попадания. */
  private lastWeapon = new Map<number, { kind: WeaponKind; level: number; at: number }>();
  private actOf = (slot: number, now: number): Act | undefined => {
    const a = this.lastAct.get(slot);
    return a && now - a.at < 3 ? a.act : undefined;
  };
  private aim: { x: number; y: number } | null = null;
  /** Где мышь на холсте, долями ширины и высоты: прицел в комнате пересчитывается, когда камера едет. */
  private pointer: { fx: number; fy: number } | null = null;
  private held = 0;
  private pressed = 0;
  /** `R` для оружия: код выброса на этот шаг (0 нет, 1 последнее, 2 и дальше — слот), зажата ли `R` и ушла ли в слот. */
  private dropCode = 0;
  private rHeld = false;
  private rUsed = false;
  private acc = 0;
  private last = 0;
  private raf = 0;
  private still = false;
  private cssW = 0;
  private cssH = 0;
  private lastHurt = 0;
  private lastDown = 0;
  private lastReflect = 0;
  private fireWas = 0;
  /** Время поля: идёт только пока игра не на паузе, поэтому отклик на паузе стоит. */
  private clock = 0;
  /** Реальное время (мс), до которого время замедлено, и когда пал босс. */
  private slowUntil = 0;
  private bossAt = -1e9;
  private bumpTimer = 0;
  /** Время поля, до которого шаги не идут: идёт баннер начала волны. */
  private holdUntil = 0;
  /** Отклик на удары; уровень выбирает игрок («Эффекты»). */
  readonly fx = new Fx();
  fxLevel = $state<FxLevel>('full');

  /** Камера: «Средне» и «Близко» следуют за управляемой картой, «Вся комната» показывает поле целиком. */
  camMode = $state<CamMode>(loadCamMode());
  /** Выбранная мелодия фона; хранится в браузере. */
  musicTrack = $state<TrackId>('electrorock');

  setMusicTrack = (id: TrackId) => {
    this.musicTrack = id;
    music.setTrack(id);
    saveTrackId(id);
  };
  /** Текущее положение камеры: сглаживается к цели каждый кадр. */
  cam = { x: ROOM_W / 2, y: ROOM_H / 2, z: 1 };
  private camAt = 0;

  setCamMode = (m: CamMode) => {
    this.camMode = m;
    saveCamMode(m);
  };

  /** Куда камера хочет: близко за картой в бою, иначе вся комната. */
  private camStep(now: number) {
    const g = this.s.game;
    const dt = this.camAt ? Math.min(0.1, Math.max(0, now - this.camAt)) : 0;
    this.camAt = now;
    if (!g) return;
    const near = this.camMode !== 'far' && g.phase === 'fighting' && !this.s.placing;
    // Ниже 100 % комната сама больше (см. `Room` в движке) и целиком в кадре; выше — крупнее.
    this.fx.shakeScale = Math.max(0, Math.min(100, this.s.home?.shakePercent ?? 40)) / 100;
    const base = Math.max(1, Math.min(2, (this.s.home?.cameraZoom ?? 100) / 100));
    const zt = near ? base * CAM_ZOOMS[this.camMode] : base;
    const hero = g.squad[g.control];
    const tx = near && hero ? hero.x : ROOM_W / 2;
    const ty = near && hero ? hero.y : ROOM_H / 2;
    // Первый кадр боя и возврат к полной комнате — без рывка: камера догоняет за доли секунды.
    const a = dt === 0 ? 1 : 1 - Math.exp(-dt * 9);
    const c = this.cam;
    c.z += (zt - c.z) * (dt === 0 ? 1 : 1 - Math.exp(-dt * 5));
    c.x += (tx - c.x) * a;
    c.y += (ty - c.y) * a;
    const hw = ROOM_W / (2 * c.z);
    const hh = ROOM_H / (2 * c.z);
    // Комната мельче сцены (масштаб ниже 100 %) стоит по центру, камера не ездит.
    c.x = hw >= ROOM_W / 2 ? ROOM_W / 2 : Math.max(hw, Math.min(ROOM_W - hw, c.x));
    c.y = hh >= ROOM_H / 2 ? ROOM_H / 2 : Math.max(hh, Math.min(ROOM_H - hh, c.y));
    if (this.pointer) this.aim = { x: c.x + (this.pointer.fx - 0.5) * ROOM_W / c.z, y: c.y + (this.pointer.fy - 0.5) * ROOM_H / c.z };
  }

  setFxLevel = (level: FxLevel) => {
    this.fxLevel = level;
    this.fx.set(level);
    saveFxLevel(level);
  };

  /** Зерно следов порчи: одна работа — одни и те же следы, на поле и на экранах. */
  get markSeed(): number {
    return hash(this.s?.run?.figurineId ?? '');
  }

  /** Картинка работы для итога волны. */
  get workImageSrc(): string | undefined {
    return this.workImage?.src;
  }

  /** Что сессия делает со стороны поля. */
  readonly hooks: DefenceHooks = {
    images: (images) => {
      for (const [key, src] of Object.entries(images)) if (src) this.pictures.set(key, image(src)!);
    },
    entered: (r) => {
      this.flashes = [];
      this.playing = [];
      this.fx.reset();
      const w = this.s.figurines.find((f) => f.id === r.figurineId);
      this.workImage = image(w?.faceImageLargeUrl ?? w?.faceImageUrl);
      this.cardImages = this.s.squadCards.map((c) => image(c.artUrl));
      preload(this.s.squadCards.flatMap((c) => (['blow', 'spell', 'mend'] as const).map((o) => motionFor(o, c, this.s.motions))));
      cancelAnimationFrame(this.raf);
      this.raf = requestAnimationFrame(this.frame);
    },
    squadChanged: () => {
      this.cardImages = this.s.squadCards.map((c) => image(c.artUrl));
    },
    waveBegun: () => {
      this.fireWas = this.s.game?.work.fire ?? 0;
      this.held = 0;
      this.pressed = 0;
      this.acc = 0;
      const g = this.s.game;
      if (g) {
        const l = this.labels();
        this.fx.announce(l.wave.replace('{n}', String(g.wave + 1)).replace('{total}', String(g.waves)), l.pests.replace('{n}', String(this.s.waveTotal)), this.clock, false, WAVE_START_HOLD);
        // Пока баннер на экране, шаги не идут: вредители выходят после него.
        this.holdUntil = this.fx.flags.banner ? this.clock + WAVE_START_HOLD : 0;
      }
      if (this.fx.level !== 'min' && !music.isRunning()) music.start();
    },
    event: (e, now) => this.onEvent(e, now),
    // Итог волны ждёт, пока доиграет гибель последнего вредителя; у босса дольше.
    finale: () => new Promise<void>((r) => setTimeout(r, this.fx.flags.slow && performance.now() - this.bossAt < 3000 ? 900 : WAVE_END_HOLD * 1000)),
    focusField: () => {
      // Поле ещё закрыто для фокуса (`inert`) до обновления страницы.
      void tick().then(() => this.canvas?.focus());
    },
    left: () => {
      cancelAnimationFrame(this.raf);
      music.stop();
    },
  };

  /** Связать с сессией; `labels` — подписи на поле на языке читателя. */
  attach(session: DefenceSession, labels: () => FieldLabels) {
    this.s = session;
    this.labels = labels;
  }

  mount() {
    this.still = matchMedia('(prefers-reduced-motion: reduce)').matches;
    this.fxLevel = loadFxLevel();
    this.musicTrack = loadTrackId();
    music.setTrack(this.musicTrack);
    initMusicVolume();
    this.fx.set(this.fxLevel);
    this.fx.setDyn(loadDyn());
    document.addEventListener('visibilitychange', this.onVisibility);
  }

  destroy() {
    cancelAnimationFrame(this.raf);
    if (typeof document !== 'undefined') document.removeEventListener('visibilitychange', this.onVisibility);
  }

  /** Холст следует за размером рамки. Вызывается из `$effect` страницы. */
  watchSize() {
    const { box, canvas } = this;
    if (!box || !canvas) return;
    const observer = new ResizeObserver(() => {
      const r = canvas.getBoundingClientRect();
      this.cssW = r.width;
      this.cssH = r.height;
      const dpr = window.devicePixelRatio || 1;
      canvas.width = Math.round(r.width * dpr);
      canvas.height = Math.round(r.height * dpr);
    });
    observer.observe(box);
    return () => observer.disconnect();
  }

  onEvent = (e: DefenceEvent, now: number) => {
    if (!this.s.game) return;
    if (e.type === 'hit') {
      // Обычный удар карты играет её движение удара, и число урона
      // появляется, когда удар дошёл до цели.
      let born = now;
      if (e.by.kind === 'fighter' && e.to.kind === 'pest' && !e.ability) {
        const m = this.play('blow', e.by.id, `p${e.to.id}`, { x: e.x, y: e.y }, now);
        if (m) born = now + landSeconds(m);
      }
      if (e.to.kind === 'work' && now - this.lastHurt > 0.4) {
        this.lastHurt = now;
        sfx.hurt();
      }
      this.hitFeedback(e, now);
      const onWork = e.to.kind === 'work';
      const fx = onWork ? WORK_X : e.x;
      const fy = onWork ? WORK_Y - 1700 : e.y;
      // Удары в одно место за треть секунды складываются в одно число, а не в кучу.
      const kind = onWork ? 'work' : 'damage';
      const same = born === now ? this.flashes.find((f) => f.kind === kind && f.born >= now - 0.3 && f.born <= now && Math.hypot(f.x - fx, f.y - fy) < 800) : undefined;
      if (same) {
        same.text = String(Number(same.text) + e.amount);
        same.power = Number(same.text);
      }
      else this.flashes.push({ x: fx, y: fy, born, kind, text: String(e.amount), power: e.amount });
    } else if (e.type === 'reflected') {
      if (now - this.lastReflect > 0.25) {
        this.lastReflect = now;
        sfx.reflect();
      }
    } else if (e.type === 'waveEventWarned') {
      const l = this.labels();
      const name = e.kind === 'swarm' ? l.eventSwarm : e.kind === 'draft' ? l.eventDraft : l.eventRush;
      this.fx.announce(name, l.eventIn.replace('{n}', String(Math.round(e.steps / (this.s.engine?.stepsPerSecond ?? 30)))), now, false);
      sfx.warn();
    } else if (e.type === 'waveEventBegun') {
      if (e.kind === 'draft') {
        this.fx.blow(e.side, now);
        this.fx.shake(0.3);
        sfx.wind();
      } else {
        this.fx.shake(0.4);
      }
    } else if (e.type === 'boostOffered') {
      // Игра не останавливается: усиление ждёт, пока игрок сам откроет окно (E).
      sfx.offer();
    } else if (e.type === 'boostTaken') {
      sfx.take();
    } else if (e.type === 'special') {
      this.flashes.push({ x: e.x, y: e.y, born: now, kind: 'ring', radius: e.radius });
      const look = this.presetFor(e.slot);
      const ring = look ? ringOf(look, 'special') : undefined;
      this.lastAct.set(e.slot, { act: 'special', at: now });
      this.flashes[this.flashes.length - 1].color = ring?.color;
      this.fx.burst(e.x, e.y, 36, ring?.color ?? '#c65f3c', 7000, now);
      this.fx.shake(0.8);
      this.fx.freeze(now, 0.1);
      sfx.special();
    } else if (e.type === 'collected') {
      const to = this.fx.flags.coins ? this.dustTarget() : null;
      if (to) for (let i = 0; i < Math.min(4, e.amount); i++) this.fx.coin(e.x + (i - 1.5) * 120, e.y, to, now);
      else this.flashes.push({ x: e.x, y: e.y + 300, born: now, kind: 'heal', text: `+${e.amount} ✦` });
      sfx.collect(e.amount);
    } else if (e.type === 'bossAppears') {
      this.fx.announce(this.labels().boss, '', now, true);
      this.fx.shake(0.4);
      sfx.bossAppears();
    } else if (e.type === 'streak') {
      if (e.n >= 3) {
        const f = this.s.game.squad[this.s.game.control];
        this.flashes = this.flashes.filter((x) => x.kind !== 'combo');
        if (f) this.flashes.push({ x: f.x, y: f.y, born: now, kind: 'combo', text: `×${e.n}` });
        if (this.fx.level !== 'min') sfx.streak(e.n);
      }
    } else if (e.type === 'repaired') {
      this.fx.shine(now);
      sfx.repair();
    } else if (e.type === 'stolen') {
      this.flashes.push({ x: e.x, y: e.y + 300, born: now, kind: 'work', text: `−${e.amount} ✦` });
      sfx.steal();
    } else if (e.type === 'shotFx') {
      this.shotFx(e, now);
    } else if (e.type === 'weaponFired') {
      this.weaponFired(e, now);
    } else if (e.type === 'weaponTaken') {
      this.weaponTaken(e, now);
    } else if (e.type === 'weaponDropped') {
      this.weaponDropped(e, now);
    } else if (e.type === 'weaponSpent') {
      this.weaponSpent(e, now);
    } else if (e.type === 'weaponLost') {
      this.weaponLost(e, now);
    } else if (e.type === 'weaponStolen') {
      this.flashes.push({ x: e.x, y: e.y + 300, born: now, kind: 'work', text: `✦ ${this.weaponName(e.kind, 1)}` });
      sfx.steal();
    } else if (e.type === 'windup') {
      if (this.fx.flags.wind) sfx.windup();
    } else if (e.type === 'workBurning') {
      this.fx.shake(0.3);
      sfx.ignite();
    } else if (e.type === 'fireLevel') {
      if (e.level < this.fireWas) sfx.quench();
      this.fireWas = e.level;
    } else if (e.type === 'pestDown') {
      this.downFeedback(e, now);
      this.s.waveKilled++;
      if (now - this.lastDown > 0.12) {
        this.lastDown = now;
        if (this.fx.level === 'min') sfx.down();
        else if (e.pest === 'sunBoss') sfx.bossDown();
        else sfx.pestDown(SOUND_OF[e.pest] ?? e.pest);
      }
      // Пыль теперь падает на пол (`dropped`) и летит к счёту, когда её подберут (`collected`).
    } else if (e.type === 'healed') {
      const f = this.s.game.squad[e.slot];
      if (f) this.flashes.push({ x: f.x, y: f.y, born: now, kind: 'heal', text: `+${e.amount}` });
    } else if (e.type === 'acted') {
      const r = RING[e.action];
      const f = this.s.game.squad[e.slot];
      this.lastAct.set(e.slot, { act: e.action === 'shot' || e.action === 'throw' || e.action === 'area' ? e.action : undefined, at: now });
      if (f) {
        if (e.action === 'heal' || e.action === 'shield') this.play('mend', e.slot, `f${e.slot}`, { x: f.x, y: f.y }, now);
        else {
          const near = this.s.game.pests.find((p) => p.kind !== 'sunbeam' && p.kind !== 'fireBeam' && Math.hypot(p.x - e.x, p.y - e.y) < 1200);
          this.play('spell', e.slot, near ? `p${near.id}` : null, near ? { x: near.x, y: near.y } : { x: e.x, y: e.y }, now);
        }
      }
      if (f && (e.action === 'shot' || e.action === 'throw')) {
        // Вспышка у карты и отдача назад от цели.
        const angle = Math.atan2(e.y - f.y, e.x - f.x);
        const look = this.presetFor(e.slot);
        // Вспышка у края карты, со стороны прицела, а не в центре.
        const reach = FIGHTER_RADIUS * 0.9;
        this.fx.muzzle(f.x + Math.cos(angle) * reach, f.y + Math.sin(angle) * reach, angle, now, look);
        const dyn = this.dynFor(e.slot);
        if (dyn) onShot(this.fx, dyn, `f${e.slot}`, f.x, f.y, angle, look?.muzzle.color ?? '#f5d98a', now);
        else this.fx.kick(`f${e.slot}`, -Math.cos(angle) * 260, -Math.sin(angle) * 260, now, 0.12);
        if (this.fx.level !== 'min') sfx.fx(look?.sound.shot ?? '', () => sfx.shot(), 'shot', look?.sound.volume);
      } else if (f && e.action === 'area') {
        this.fx.shake(0.3);
      }
      if (r && f) {
        const atAim = e.action === 'slow';
        const look = e.action === 'area' ? this.presetFor(e.slot) : undefined;
        const ring = look ? ringOf(look, 'area') : undefined;
        this.flashes.push({ x: atAim ? e.x : f.x, y: atAim ? e.y : f.y, born: now, kind: 'ring', radius: ring ? r * ring.size : r, color: ring?.color });
      }
    }
  };

  private chainAt = -1;
  private chainN = 0;

  /** Название оружия и уровня словами: «Арбалет · уровень 2». */
  private weaponName(kind: WeaponKind, level: number): string {
    const tr = get(t);
    const key = `defenceWeapon${kind[0].toUpperCase()}${kind.slice(1)}` as TranslationKey;
    return level > 1 ? `${tr(key)} · ${tr('defenceArmsLevel').replace('{n}', String(level))}` : tr(key);
  }

  /** Оружие выстрелило: вспышка у карты, отдача, тряска и звук; луч, огонь, рывок и притяжение рисуются отсюда, снаряды видны сами. */
  private weaponFired(e: Extract<DefenceEvent, { type: 'weaponFired' }>, now: number) {
    const look = weaponPreset(e.kind, e.level);
    const color = weaponColor(e.kind);
    this.lastWeapon.set(e.slot, { kind: e.kind, level: e.level, at: now });
    const angle = Math.atan2(e.ty - e.y, e.tx - e.x);
    const strength = recoil(e.kind, e.level);
    if (e.kind === 'laser' || e.kind === 'flamethrower' || e.kind === 'ram') {
      this.flashes.push({ x: e.x, y: e.y, born: now, kind: e.kind === 'flamethrower' ? 'flame' : 'arc', x2: e.tx, y2: e.ty, color });
      this.fx.pop(e.tx, e.ty, e.kind === 'laser' ? 4 : 7 + e.level * 2, color, 3500, now);
    } else if (e.kind === 'magnet') {
      this.flashes.push({ x: e.x, y: e.y, born: now, kind: 'ring', radius: 2200 + e.level * 400, color });
    } else if (e.kind === 'mines') {
      this.flashes.push({ x: e.x, y: e.y, born: now, kind: 'ring', radius: 500, color });
    }
    if (FLIES.has(e.kind) || e.kind === 'chainLightning') {
      // Вспышка у края карты со стороны цели.
      const reach = FIGHTER_RADIUS * 0.9;
      this.fx.muzzle(e.x + Math.cos(angle) * reach, e.y + Math.sin(angle) * reach, angle, now, look);
    }
    if (strength > 0) {
      this.fx.kick(`f${e.slot}`, -Math.cos(angle) * 520 * strength, -Math.sin(angle) * 520 * strength, now, 0.12);
      if (this.fx.flags.shake) this.fx.shake(0.1 * strength + (e.kind === 'ram' ? 0.15 : 0));
    }
    if (e.kind === 'ram') this.fx.pop(e.x, e.y, 10, color, 5000, now);
    if (this.fx.level !== 'min') sfx.weapon(e.kind, e.level);
  }

  /** Оружие подобрано, упало, кончилось или пропало: вспышка, подпись и звук. */
  private weaponTaken(e: Extract<DefenceEvent, { type: 'weaponTaken' }>, now: number) {
    const f = this.s.game?.squad[e.slot];
    if (!f) return;
    const color = weaponColor(e.kind);
    const tier = tierOf(e.kind);
    const tierWord = tier >= 1 ? ` · ${get(t)(TIER_KEY[tier])}` : '';
    this.flashes.push({ x: f.x, y: f.y, born: now, kind: 'combo', text: this.weaponName(e.kind, e.level) + tierWord });
    this.flashes.push({ x: f.x, y: f.y, born: now, kind: 'ring', radius: 1300 + e.level * 300 + tier * 500, color: TIER_COLOR[tier] });
    this.flashes.push({ x: f.x, y: f.y, born: now, kind: 'ring', radius: 900 + e.level * 200, color });
    this.fx.pop(f.x, f.y, 8 + e.level * 4 + tier * 6, color, 5000 + tier * 1200, now);
    if (tier === 2 && this.fx.flags.shake) this.fx.shake(0.15);
    sfx.armsTake(e.level, tier);
  }

  private weaponDropped(e: Extract<DefenceEvent, { type: 'weaponDropped' }>, now: number) {
    const tier = tierOf(e.kind);
    this.fx.pop(e.x, e.y, 6 + tier * 6, TIER_COLOR[tier], 3500 + tier * 1000, now);
    this.flashes.push({ x: e.x, y: e.y, born: now, kind: 'ring', radius: 900 + tier * 600, color: TIER_COLOR[tier] });
    // Сильное оружие выпало: поле коротко вздрагивает, чтобы его заметили.
    if (tier === 2 && this.fx.flags.shake) this.fx.shake(0.1);
    sfx.armsDrop(tier);
  }

  private weaponSpent(e: Extract<DefenceEvent, { type: 'weaponSpent' }>, now: number) {
    const f = this.s.game?.squad[e.slot];
    if (f) {
      this.flashes.push({ x: f.x, y: f.y - 200, born: now, kind: 'work', text: `${this.weaponName(e.kind, 1)} ✕` });
      this.fx.pop(f.x, f.y, 6, '#8a7a6a', 2500, now);
    }
    sfx.armsSpent();
  }

  private weaponLost(e: Extract<DefenceEvent, { type: 'weaponLost' }>, now: number) {
    const was = this.s.prevGame?.weaponDrops?.find((d) => d.id === e.id) ?? this.s.game?.weaponDrops?.find((d) => d.id === e.id);
    if (was) this.fx.pop(was.x, was.y, 5, '#8a7a6a', 2500, now);
    sfx.armsLost();
  }

  /** Новые свойства выстрела: цепь, рикошет, осколки, взрыв, возврат. Урон считает движок, здесь только показ. */
  private shotFx(e: Extract<DefenceEvent, { type: 'shotFx' }>, now: number) {
    const color = e.kind === 'chain' ? '#2f8cff' : e.kind === 'blast' ? '#ff9a3c' : e.kind === 'split' ? '#ffd86b' : '#cfa2ff';
    if (e.kind === 'chain') {
      // Прыжки идут по очереди, по 70 мс: цепь пробегает от вредителя к вредителю.
      if (now - this.chainAt > 0.05) this.chainN = 0;
      this.chainAt = now;
      const delay = this.chainN++ * 0.07;
      this.flashes.push({ x: e.x, y: e.y, born: now + delay, kind: 'arc', x2: e.x2, y2: e.y2, color });
      this.fx.pop(e.x2, e.y2, 5, color, 3500, now);
      if (this.fx.level !== 'min') sfx.shot();
    } else if (e.kind === 'blast') {
      this.flashes.push({ x: e.x, y: e.y, born: now, kind: 'ring', radius: e.x2, color });
      this.fx.pop(e.x, e.y, 14, color, 6000, now);
      this.fx.dynShake(0.15);
    } else if (e.kind === 'split') {
      this.flashes.push({ x: e.x, y: e.y, born: now, kind: 'ring', radius: 900, color });
      this.fx.pop(e.x, e.y, 8, color, 5000, now);
    } else if (e.kind === 'ricochet') {
      this.flashes.push({ x: e.x, y: e.y, born: now, kind: 'ring', radius: 700, color });
      this.fx.pop(e.x, e.y, 6, color, 4500, now);
    } else {
      this.flashes.push({ x: e.x, y: e.y, born: now, kind: 'ring', radius: 600, color });
    }
  }

  /** Запустить движение карты отряда. Новое движение той же карты сменяет
   *  прежнее: удары идут чаще, чем длится иное движение. */
  play = (occasion: MotionOccasion, slot: number, target: string | null, to: { x: number; y: number }, now: number): Motion | null => {
    if (this.still || !this.s.game) return null;
    const card = this.s.squadCards[slot];
    const f = this.s.game.squad[slot];
    if (!card || !f) return null;
    const far = Math.hypot(to.x - f.x, to.y - f.y) > 1500 ? { magic: card.attackChannel === 'magic' } : null;
    const motion = motionFor(occasion, card, this.s.motions, far);
    if (!motion) return null;
    this.playing = this.playing.filter((p) => p.striker !== `f${slot}`);
    this.playing.push({ motion, t0: now, striker: `f${slot}`, target, from: { x: f.x, y: f.y }, to });
    return motion;
  };

  /** Отклик на попадание: вспышка, частицы, тряска, остановка кадра, звук. */
  private hitFeedback(e: Extract<DefenceEvent, { type: 'hit' }>, now: number) {
    const game = this.s.game;
    if (!game) return;
    const quiet = this.fx.level === 'min';
    if (e.to.kind === 'pest') {
      this.fx.hit(`p${e.to.id}`, now);
      // Урон оружием: попадание такого вида, каким оно только что стреляло; иначе вид карты.
      const lw = e.ability && e.by.kind === 'fighter' ? this.lastWeapon.get(e.by.id) : undefined;
      const wlook = lw && now - lw.at < 0.6 ? weaponPreset(lw.kind, lw.level) : undefined;
      const look = wlook ?? (e.ability && e.by.kind === 'fighter' ? this.presetFor(e.by.id) : undefined);
      if (look) {
        this.fx.impact(wlook ? look : impactFor(look, this.actOf((e.by as { id: number }).id, now)), e.x, e.y, now);
      } else {
        this.fx.burst(e.x, e.y, e.ability ? 12 : 8, '#6f3b24', 4500, now);
        if (e.ability) {
          this.fx.shake(0.2);
          this.fx.freeze(now, 0.06);
        } else if (e.by.kind === 'fighter') {
          // Обычный удар тоже отдаётся: вредитель отлетает от карты, поле чуть вздрагивает.
          const striker = game.squad[e.by.id];
          if (striker) {
            const dir = Math.atan2(e.y - striker.y, e.x - striker.x);
            this.fx.kick(`p${e.to.id}`, Math.cos(dir) * 520, Math.sin(dir) * 520, now, 0.12);
            this.fx.shake(0.04);
          }
        }
      }
      // Динамика выстрела: откидывание вдоль выстрела, частицы, тряска, остановка кадра.
      const hitDyn = e.by.kind === 'fighter' ? this.dynFor(e.by.id) : null;
      if (hitDyn && e.ability && e.by.kind === 'fighter') {
        const shooter = game.squad[e.by.id];
        if (shooter && (this.actOf(e.by.id, now) === 'shot' || this.actOf(e.by.id, now) === 'throw')) {
          const dir = Math.atan2(e.y - shooter.y, e.x - shooter.x);
          onHit(this.fx, hitDyn, `p${e.to.id}`, e.x, e.y, dir, look?.impact.color ?? '#f5d98a', now);
        }
      }
      const kindOf = game.pests.find((p) => p.id === (e.to as { id: number }).id)?.kind ?? '';
      // Чем дальше попадание от управляемой карты, тем тише (до половины громкости).
      const me = game.squad[game.control];
      const far = me ? Math.min(1, Math.hypot(e.x - me.x, e.y - me.y) / ROOM_W) : 0;
      const volume = (look?.sound.volume ?? 60) * (1 - 0.5 * far);
      if (!quiet) sfx.fx(look?.sound.hit ?? '', () => sfx.hit(e.ability, SOUND_OF[kindOf] ?? kindOf), 'hit', volume);
    } else if (e.to.kind === 'fighter') {
      this.fx.hit(`f${e.to.id}`, now);
      this.fx.burst(e.x, e.y, 8, '#b0392b', 4000, now);
      this.fx.shake(0.45);
      this.fx.freeze(now, 0.07);
      if (e.by.kind === 'pest') {
        // Бросок вредителя в сторону цели и назад.
        const id = e.by.id;
        const p = game.pests.find((x) => x.id === id);
        if (p && this.fx.flags.wind) {
          const d = Math.hypot(e.x - p.x, e.y - p.y) || 1;
          this.fx.kick(`p${id}`, ((e.x - p.x) / d) * 450, ((e.y - p.y) / d) * 450, now, 0.16);
        }
      }
      if (!quiet) sfx.cardHurt();
    } else if (e.to.kind === 'work') {
      this.fx.shake(0.35);
    }
  }

  /** Гибель вредителя: падающая тень, частицы. Босс — сильнее. */
  private downFeedback(e: Extract<DefenceEvent, { type: 'pestDown' }>, now: number) {
    const boss = e.pest === 'sunBoss';
    const pest = this.s.prevGame?.pests.find((p) => p.id === e.id);
    if (pest && e.pest !== 'sunbeam' && e.pest !== 'fireBeam') this.fx.ghost(pest, now);
    if (boss && this.fx.flags.slow) {
      // Замедление: следующие 0,9 с время поля идёт втрое медленнее.
      this.slowUntil = performance.now() + 900;
      this.bossAt = performance.now();
    }
    this.fx.burst(e.x, e.y, boss ? 40 : 22, '#6f3b24', boss ? 6000 : 4500, now);
    this.fx.shake(boss ? 0.8 : 0.15);
    if (boss) this.fx.freeze(now, 0.12);
  }

  /** Выбрать усиление `i` (0–2): один шаг движка с нажатием, и игра идёт дальше. */
  pickBoost = (i: number) => {
    if (!this.s.engine || !this.s.game?.boostOffer?.length) return;
    const { a, auto } = this.aimNow();
    this.s.engine.tick(this.held, PRESS_BOOST[i], a.x, a.y, auto);
    this.pressed = 0;
    this.s.take(this.clock);
    if (!this.s.game?.boostOffer?.length) this.s.boostOpen = false;
    this.canvas?.focus();
  };

  /**
   * Слой фона по экрану игры: 0 — между волнами, 1 — бой, 2 — босс или работа в беде,
   * 3 — итог волны, 4 — подготовка и выбор работы, 5 — победа, 6 — поражение.
   */
  private musicTick() {
    const g = this.s.game;
    if (!g) return;
    const run = this.s.run;
    const won = g.phase === 'won' || run?.status === 'won';
    const lost = g.phase === 'lost' || run?.status === 'lost';
    let lvl: number;
    if (won || lost) lvl = won ? 5 : 6;
    else if (g.phase === 'fighting') lvl = g.pests.some((p) => p.kind === 'sunBoss') || g.work.hp / g.work.maxHp < 0.4 ? 2 : 1;
    else if (this.s.between && run?.status === 'active') lvl = this.s.placing || g.wave === 0 || this.s.prep ? 4 : 3;
    else lvl = 0;
    this.playScene(lvl);
    music.pause(this.s.paused);
  }

  /** Включить фон для слоя `lvl`. */
  private playScene(lvl: number) {
    if (!music.isRunning() && this.fx.level !== 'min') music.start();
    music.setLevel(lvl);
  }

  /** Экран выбора работы и отряда: музыки нет. Вызывается из `$effect` страницы. */
  musicOff() {
    music.stop();
  }

  /** Куда лететь пыли: над счётом «Пыль» в шапке, у верхнего края поля. */
  private dustTarget(): { x: number; y: number } | null {
    const el = document.querySelector('[data-dust]');
    if (!this.canvas || !el) return null;
    const c = this.canvas.getBoundingClientRect();
    const r = el.getBoundingClientRect();
    // Счёт лежит над полем на экране; в комнате это точка над верхним краем кадра камеры.
    const z = this.cam.z;
    const sx = ((r.left + r.width / 2 - c.left) / c.width - 0.5) * ROOM_W;
    const x = this.cam.x + sx / z;
    return { x: Math.max(0, Math.min(ROOM_W, x)), y: this.cam.y - ROOM_H / (2 * z) - 600 };
  }

  /** Счёт пыли подпрыгивает, когда долетела пылинка. */
  private bumpDust() {
    const el = document.querySelector('[data-dust]');
    if (!el) return;
    el.classList.add('bump');
    clearTimeout(this.bumpTimer);
    this.bumpTimer = window.setTimeout(() => el.classList.remove('bump'), 160);
  }

  frame = (ms: number) => {
    this.raf = requestAnimationFrame(this.frame);
    const real = ms / 1000;
    let dt = Math.min(0.25, this.last ? real - this.last : 0);
    // Протокол боя: настоящая длительность кадра, пока волна идёт и не стоит на паузе.
    if (this.s.game?.trace && this.s.game.phase === 'fighting' && !this.s.paused && this.last) this.s.meter.push((real - this.last) * 1000);
    this.last = real;
    if (performance.now() < this.slowUntil) dt *= 0.3;
    dt *= this.fx.timeScale();
    // Окно выбора усиления открыто: время стоит, как на паузе (шаги движка по номеру, запись не страдает).
    if (this.s.boostOpen && this.s.game?.boostOffer?.length) dt = 0;
    else if (this.s.boostOpen) this.s.boostOpen = false;
    if (!this.s.paused) this.clock += dt;
    const now = this.clock;
    if (!this.s.engine || !this.s.game) return;
    const stepDur = 1 / this.s.engine.stepsPerSecond;
    this.fx.update(this.s.paused ? 0 : dt, now);
    this.musicTick();
    if (this.fx.takeArrived()) this.bumpDust();
    // Остановка кадра: шаги не копятся, запись переигровки идёт по номеру шага.
    const frozen = this.fx.frozen(now) || now < this.holdUntil;
    if (this.s.game.phase === 'fighting' && !this.s.paused && !frozen) {
      this.acc += dt;
      let ticked = false;
      while (this.acc >= stepDur) {
        // Способности срабатывают сами, когда у прицела вредитель.
        const { a, auto } = this.aimNow();
        const phase = this.s.engine.tick(this.held, this.pressed, a.x, a.y, auto, this.dropCode);
        this.pressed = 0;
        this.dropCode = 0;
        this.acc -= stepDur;
        ticked = true;
        // Конец волны посреди кадра: следующих шагов не делать.
        if (phase !== 1) break;
      }
      if (ticked) {
        this.s.take(now);
        this.fx.follow(this.s.game.shots);
        const charge = this.s.game.charge ?? 0;
        if (charge >= CHARGE_MAX && (this.s.prevGame?.charge ?? 0) < CHARGE_MAX) {
          // Шкала заполнилась: звук и подсказка у героя.
          const hero = this.s.game.squad[this.s.game.control];
          if (hero) this.flashes.push({ x: hero.x, y: hero.y, born: now, kind: 'combo', text: 'Q' });
          sfx.charged();
        }
        // Пыль из-под ног идущих карт.
        const { game, prevGame } = this.s;
        game?.squad.forEach((f, i) => {
          const o = prevGame?.squad[i];
          if (o && !f.fallen && (o.x !== f.x || o.y !== f.y)) this.fx.puff(f.x, f.y + 450, now, `f${i}`);
        });
      }
    }
    this.flashes = this.flashes.filter((f) => now - f.born < FLASH_SECONDS);
    this.playing = this.playing.filter((p) => now - p.t0 < spanSeconds(p.motion));
    // Бьющий идёт за картой, цель — за вредителем, пока он жив.
    for (const p of this.playing) {
      const f = this.s.game.squad[Number(p.striker.slice(1))];
      if (f) p.from = { x: f.x, y: f.y };
      const pest = p.target?.startsWith('p') ? this.s.game.pests.find((x) => `p${x.id}` === p.target) : null;
      if (pest) p.to = { x: pest.x, y: pest.y };
    }
    this.render(now, this.s.paused || this.s.game.phase !== 'fighting' ? 1 : this.acc / stepDur);
  };

  /** Прицел этого шага. «Сам» — точка мыши; «Автоматически» — ближайший к карте вредитель. */
  private aimNow = (): { a: { x: number; y: number }; auto: boolean } => {
    if (this.s.shotControl === 'auto') {
      const target = this.autoAim();
      return { a: target ?? this.fallbackAim(), auto: target !== null };
    }
    return { a: this.aim ?? this.fallbackAim(), auto: this.aim !== null };
  };

  /** Прицел без мыши: ближайший вредитель, а у горящей работы — сама работа (так карта её тушит). */
  private autoAim = () => {
    const g = this.s.game;
    const burning = g && g.work.fire > 0 ? { x: WORK_X, y: WORK_Y, reach: WORK_RADIUS + FIGHTER_RADIUS + QUENCH_REACH } : undefined;
    return autoTarget(g, burning);
  };

  /** Мышь ещё не была на поле: способность смотрит вверх от карты. */
  fallbackAim = () => {
    const f = this.s.game?.squad[this.s.game.control];
    return f ? { x: f.x, y: f.y - 3000 } : { x: ROOM_W / 2, y: 0 };
  };

  render = (now: number, alpha: number) => {
    if (!this.canvas || !this.s.game) return;
    const ctx = this.canvas.getContext('2d');
    if (!ctx) return;
    const dpr = window.devicePixelRatio || 1;
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    this.camStep(now);
    draw(ctx, this.cssW, this.cssH, {
      state: this.s.game,
      prev: this.s.prevGame,
      alpha,
      now,
      still: this.still,
      paused: this.s.paused,
      cam: this.cam,
      workImage: this.workImage,
      cardImages: this.cardImages,
      flashes: this.flashes,
      fx: this.fx,
      squadFx: this.s.squadCards.map((_, i) => this.presetFor(i)),
      squadDyn: this.s.squadCards.map((_, i) => this.dynFor(i)),
      aim: this.s.shotControl === 'auto' && !this.s.placing ? this.autoAim() : this.aim,
      markSeed: hash(this.s.run?.figurineId ?? ''),
      playing: this.playing,
      poses: poses(this.playing, now),
      pictures: this.pictures,
      sps: this.s.engine?.stepsPerSecond ?? 30,
      labels: this.labels(),
      placing: this.s.placing && this.s.hoverCell ? { kind: this.s.placing, ...this.s.hoverCell, ok: this.s.canPlace(this.s.hoverCell.cx, this.s.hoverCell.cy) } : null,
    });
  };

  onKeyDown = (e: KeyboardEvent) => {
    if (this.s.screen !== 'play' || !this.s.game) return;
    if (this.s.placing && e.code === 'Escape') {
      e.preventDefault();
      this.s.placing = null;
      return;
    }
    if (e.code === 'KeyE' && this.s.game.phase === 'fighting' && !this.s.paused && this.s.game.boostOffer?.length) {
      e.preventDefault();
      if (this.s.boostOpen) this.s.boostOpen = false;
      else this.s.openBoost();
      return;
    }
    if (this.s.boostOpen && this.s.game.boostOffer?.length) {
      if (/^Digit[1-3]$/.test(e.code)) {
        e.preventDefault();
        this.pickBoost(Number(e.code.slice(5)) - 1);
        return;
      }
      if (e.code === 'Escape') {
        e.preventDefault();
        this.s.boostOpen = false;
        return;
      }
    }
    if (e.code === 'Space' || e.code === 'Escape') {
      if (this.s.game.phase !== 'fighting') return;
      e.preventDefault();
      this.setPaused(!this.s.paused);
      return;
    }
    // На паузе и между волнами Tab снова водит фокус по кнопкам.
    if (this.s.game.phase !== 'fighting' || this.s.paused) return;
    // Оружие: `R` — выбросить последнее, `R` и цифра — выбросить слот. Решается, когда `R` отпущена. `E` остаётся за выбором усиления.
    if (e.code === 'KeyR') {
      e.preventDefault();
      if (!e.repeat) {
        this.rHeld = true;
        this.rUsed = false;
      }
      return;
    }
    if (this.rHeld && /^Digit[1-4]$/.test(e.code)) {
      e.preventDefault();
      if (!e.repeat) {
        this.dropCode = Number(e.code.slice(5)) + 1;
        this.rUsed = true;
      }
      return;
    }
    if (e.code === 'Tab') {
      e.preventDefault();
      if (!e.repeat) this.pressed |= PRESS_SWITCH;
    } else if (MOVE[e.code]) {
      e.preventDefault();
      this.held |= MOVE[e.code];
    } else if (ACT[e.code]) {
      e.preventDefault();
      if (!e.repeat) this.pressed |= ACT[e.code];
    }
  };

  onPointerLeave = () => {
    this.pointer = null;
    this.aim = null;
    this.s.hoverCell = null;
  };

  /** Выбросить оружие из слота `index` (кнопка на экране; то же, что `R` и цифра). */
  dropWeapon = (index: number) => {
    if (this.s.game?.phase !== 'fighting' || this.s.paused) return;
    this.dropCode = index + 2;
    this.canvas?.focus();
  };

  onKeyUp = (e: KeyboardEvent) => {
    if (e.code === 'KeyR' && this.rHeld) {
      if (!this.rUsed) this.dropCode = 1;
      this.rHeld = false;
    }
    if (MOVE[e.code]) this.held &= ~MOVE[e.code];
  };

  setPaused = (on: boolean) => {
    this.s.paused = on;
    this.held = 0;
    this.pressed = 0;
    this.dropCode = 0;
    this.rHeld = false;
    if (!on) this.canvas?.focus();
  };

  onVisibility = () => {
    if (document.hidden && this.s.game?.phase === 'fighting') this.setPaused(true);
  };

  onBlur = () => {
    // Отпущенная за пределами окна клавиша не приходит: карта шла бы сама.
    if (this.s.game?.phase === 'fighting') this.setPaused(true);
  };

  roomPoint = (e: MouseEvent) => {
    if (!this.canvas) return null;
    const r = this.canvas.getBoundingClientRect();
    // Экран → комната через камеру.
    const c = this.cam;
    const sx = ((e.clientX - r.left) / r.width - 0.5) * ROOM_W;
    const sy = ((e.clientY - r.top) / r.height - 0.5) * ROOM_H;
    return { x: c.x + sx / c.z, y: c.y + sy / c.z };
  };

  onPointerMove = (e: MouseEvent) => {
    if (this.canvas) {
      const r = this.canvas.getBoundingClientRect();
      this.pointer = { fx: (e.clientX - r.left) / r.width, fy: (e.clientY - r.top) / r.height };
    }
    this.aim = this.roomPoint(e);
    if (this.s.placing && this.aim) this.s.hoverCell = { cx: Math.floor(this.aim.x / CELL), cy: Math.floor(this.aim.y / CELL) };
  };

  onCanvasClick = (e: MouseEvent) => {
    // Щелчок по полю ставит только землю: удары и способности — без щелчка.
    if (!this.s.placing) return;
    const p = this.roomPoint(e);
    if (p) void this.s.place(Math.floor(p.x / CELL), Math.floor(p.y / CELL));
  };

  /** Клавиатура для расстановки: стрелки водят клетку, Enter ставит. */
  onCanvasKey = (e: KeyboardEvent) => {
    if (!this.s.placing) return;
    const c = this.s.hoverCell ?? { cx: 6, cy: 4 };
    const moves: Record<string, [number, number]> = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] };
    if (moves[e.code]) {
      e.preventDefault();
      const [dx, dy] = moves[e.code];
      this.s.hoverCell = { cx: Math.max(0, Math.min(COLS - 1, c.cx + dx)), cy: Math.max(0, Math.min(ROWS - 1, c.cy + dy)) };
    } else if (e.code === 'Enter' || e.code === 'Space') {
      e.preventDefault();
      void this.s.place(c.cx, c.cy);
    }
  };
}
