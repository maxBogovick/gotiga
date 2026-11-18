// Поле «Обороны работы» вместе: рисует снимки сервера и шлёт ввод места. Движок в странице не шагает:
// шаги идут на сервере (`coop.rs`). Рисование то же, что у одиночной партии (`draw.ts`), без движений карт
// и вспышек-подсказок: первая версия показывает бой, а не весь отклик (`TASKS-DEFENCE-MULTIPLAYER.md`, этап E).

import { draw, FLASH_SECONDS, type Flash } from '../draw';
import { get } from 'svelte/store';
import { t } from '$lib/i18n';
import type { TranslationKey } from '$lib/i18n';
import { sfx } from '$lib/sfx';
import { TIER_COLOR, FLIES, recoil, tierOf, weaponColor, weaponPreset } from '../weaponfx';
import type { DefenceEvent, WeaponKind } from '../types';
import { TIER_KEY, weaponKey } from '../ui/view';
import { music } from '$lib/music';
import { loadTrackId, saveTrackId, type TrackId } from '$lib/music-tracks';
import { initMusicVolume } from '$lib/music-volume.svelte';
import { Fx } from '../fx';
import { autoTarget } from '../shotControl';
import { FIGHTER_RADIUS, PRESS_SPECIAL, QUENCH_REACH, ROOM_H, ROOM_W, WORK_RADIUS, WORK_X, WORK_Y } from '../engine';
import { defaultSources, isKeyboard, isPad, keyDrop, keyHeld, keyOwner, keyPress, mouseHeld, padIndex, padState, type Source } from './inputs';
import type { CoopSession } from './session.svelte';

export type CoopLabels = Parameters<typeof draw>[3]['labels'];

function picture(src: string | null | undefined): HTMLImageElement | null {
  if (!src) return null;
  const img = new Image();
  img.decoding = 'async';
  img.src = src;
  return img;
}

export class CoopField {
  canvas: HTMLCanvasElement | null = null;
  workImage: HTMLImageElement | null = null;
  cardImages: (HTMLImageElement | null)[] = [];
  pictures = new Map<string, HTMLImageElement>();
  readonly fx = new Fx();
  /** Источник ввода каждого места на этом экране; нет записи — по умолчанию в порядке мест. */
  assign: Record<number, Source> = {};
  private codes = new Set<string>();
  private pressedBy = new Map<Source, number>();
  /** Источники, нажавшие «выбросить оружие» с прошлого кадра. */
  private dropBy = new Set<Source>();
  private padMask = new Map<number, number>();
  private mouseDown = false;
  private aim: { x: number; y: number } | null = null;
  private raf = 0;
  private still = false;
  private w = 0;
  private h = 0;
  private ro: ResizeObserver | null = null;
  private flashes: Flash[] = [];
  private lastSound = new Map<string, number>();
  private lastTime = 0;

  constructor(
    private s: CoopSession,
    private labels: () => CoopLabels,
    private markSeed: () => number,
  ) {}

  setImages(work: string | undefined, cards: (string | undefined)[], extra: Partial<Record<string, string>>) {
    this.workImage = picture(work);
    this.cardImages = cards.map((c) => picture(c));
    this.pictures.clear();
    for (const [k, src] of Object.entries(extra)) {
      const img = picture(src);
      if (img) this.pictures.set(k, img);
    }
  }

  musicTrack = $state<TrackId>('electrorock');

  setMusicTrack = (id: TrackId) => {
    this.musicTrack = id;
    music.setTrack(id);
    saveTrackId(id);
  };

  mount(canvas: HTMLCanvasElement) {
    this.canvas = canvas;
    this.musicTrack = loadTrackId();
    music.setTrack(this.musicTrack);
    initMusicVolume();
    this.still = matchMedia('(prefers-reduced-motion: reduce)').matches;
    this.ro = new ResizeObserver(() => this.resize());
    this.ro.observe(canvas);
    this.resize();
    window.addEventListener('keydown', this.onKeyDown);
    window.addEventListener('keyup', this.onKeyUp);
    window.addEventListener('blur', this.onBlur);
    window.addEventListener('pointerup', this.onPointerUp);
    window.addEventListener('pointercancel', this.onPointerUp);
    document.addEventListener('visibilitychange', this.onVisibility);
    this.raf = requestAnimationFrame(this.frame);
  }

  destroy() {
    cancelAnimationFrame(this.raf);
    music.stop();
    this.ro?.disconnect();
    window.removeEventListener('keydown', this.onKeyDown);
    window.removeEventListener('keyup', this.onKeyUp);
    window.removeEventListener('blur', this.onBlur);
    window.removeEventListener('pointerup', this.onPointerUp);
    window.removeEventListener('pointercancel', this.onPointerUp);
    document.removeEventListener('visibilitychange', this.onVisibility);
  }

  private resize() {
    const c = this.canvas;
    if (!c) return;
    const dpr = window.devicePixelRatio || 1;
    const r = c.getBoundingClientRect();
    this.w = r.width;
    this.h = r.height;
    c.width = Math.round(r.width * dpr);
    c.height = Math.round(r.height * dpr);
  }

  private typing(e: KeyboardEvent): boolean {
    const el = e.target as HTMLElement | null;
    return !!el && (el.tagName === 'INPUT' || el.tagName === 'TEXTAREA' || el.isContentEditable);
  }

  onKeyDown = (e: KeyboardEvent) => {
    // Сочетания с Ctrl, Cmd, Alt — не игра: закладки, сохранение, переключение вкладок остаются браузеру.
    if (e.ctrlKey || e.metaKey || e.altKey) return;
    if (this.typing(e) || !this.s.playing || this.s.game?.phase !== 'fighting') return;
    const owner = keyOwner(e.code);
    if (!owner) return;
    // Клавиши, отданные местам, не прокручивают страницу и не жмут кнопки.
    if (!Object.values(this.sourcesInUse()).includes(owner)) return;
    e.preventDefault();
    this.codes.add(e.code);
    const bit = keyPress(owner, e.code);
    if (bit && !e.repeat) this.pressedBy.set(owner, (this.pressedBy.get(owner) ?? 0) | bit);
    if (isKeyboard(owner) && keyDrop(owner, e.code) && !e.repeat) this.dropBy.add(owner);
  };

  onKeyUp = (e: KeyboardEvent) => {
    this.codes.delete(e.code);
  };

  /** Окно потеряло фокус или вкладка ушла в фон: всё отпущено, и сервер узнаёт об этом сразу, а не после возврата. */
  onBlur = () => {
    this.codes.clear();
    this.mouseDown = false;
    this.pressedBy.clear();
    this.dropBy.clear();
    this.s.stopAll(this.aim ?? { x: ROOM_W / 2, y: ROOM_H / 2 });
  };

  onVisibility = () => {
    if (document.hidden) this.onBlur();
  };

  onPointerDown = (e: PointerEvent) => {
    if (e.button === 0) this.mouseDown = true;
    // Правая кнопка мыши — особая способность места на мыши.
    if (e.button === 2) this.pressedBy.set('mouse', (this.pressedBy.get('mouse') ?? 0) | PRESS_SPECIAL);
    // Средняя кнопка мыши — выбросить оружие места на мыши.
    if (e.button === 1) {
      e.preventDefault();
      this.dropBy.add('mouse');
    }
  };

  /** Средняя кнопка без этого запускает прокрутку страницы. */
  onMouseDown = (e: MouseEvent) => {
    if (e.button === 1) e.preventDefault();
  };

  /** Выбросить оружие из слота `index` места `seat` (щелчок по названию в полосе оружия). */
  dropWeapon(seat: number, index: number) {
    this.s.input(0, 0, ROOM_W / 2, ROOM_H / 2, true, seat, true, index + 2);
  }

  onPointerUp = () => {
    this.mouseDown = false;
  };

  onPointerMove = (e: PointerEvent) => {
    const r = this.canvas?.getBoundingClientRect();
    if (!r) return;
    this.aim = { x: ((e.clientX - r.left) / r.width) * ROOM_W, y: ((e.clientY - r.top) / r.height) * ROOM_H };
  };

  onPointerLeave = () => {
    this.aim = null;
  };

  /** Источники мест этого экрана: место → источник (назначенный или по порядку). */
  sourcesInUse(): Record<number, Source> {
    const seats = this.s.you;
    const def = defaultSources(seats.length);
    return Object.fromEntries(seats.map((seat, i) => [seat, this.assign[seat] ?? def[i] ?? 'kbA'])) as Record<number, Source>;
  }

  /** Прицел места: мышь у места на мыши; у остальных — ближайший вредитель (у горящей работы — сама работа,
   *  так карта её тушит). Если мыши ни у кого нет, место на клавиатуре A целится мышью, как в одиночной игре. */
  private aimFor(seat: number, source: Source, anyMouse: boolean): { x: number; y: number } {
    const g = this.s.game;
    if (source === 'mouse' && this.aim) return this.aim;
    if (!anyMouse && source === 'kbA' && this.aim) return this.aim;
    if (g) {
      const burning = g.work.fire > 0 ? { x: WORK_X, y: WORK_Y, reach: WORK_RADIUS + FIGHTER_RADIUS + QUENCH_REACH } : undefined;
      const hit = autoTarget({ ...g, control: seat } as typeof g, burning);
      if (hit) return hit;
      const f = g.squad[seat];
      if (f) return { x: f.x, y: f.y - 3000 };
    }
    return { x: ROOM_W / 2, y: 0 };
  }

  /** Ввод всех мест этого экрана за кадр: у каждого свой источник. */
  private sendInputs(g: NonNullable<CoopSession['game']>) {
    const used = this.sourcesInUse();
    const anyMouse = Object.values(used).includes('mouse');
    const pads = typeof navigator !== 'undefined' && navigator.getGamepads ? navigator.getGamepads() : [];
    for (const [key, source] of Object.entries(used)) {
      const seat = Number(key);
      let held = 0;
      let pressed = this.pressedBy.get(source) ?? 0;
      let drop = this.dropBy.has(source) ? 1 : 0;
      if (isKeyboard(source)) held = keyHeld(source, this.codes);
      else if (source === 'mouse') held = mouseHeld(g.squad[seat] ?? { x: 0, y: 0 }, this.aim, this.mouseDown);
      else if (isPad(source)) {
        const pad = pads[padIndex(source)];
        if (pad) {
          const st = padState(pad, this.padMask.get(seat) ?? 0);
          this.padMask.set(seat, st.mask);
          held = st.held;
          pressed |= st.pressed;
          if (st.drop) drop = 1;
        }
      }
      const a = this.aimFor(seat, source, anyMouse);
      this.s.input(held, pressed, a.x, a.y, true, seat, false, drop);
    }
    this.pressedBy.clear();
    this.dropBy.clear();
  }

  /** Звук не чаще раза в `gap` секунд на вид: град ударов не превращается в треск. */
  private sound(kind: string, now: number, gap: number, play: () => void) {
    if (now - (this.lastSound.get(kind) ?? -1) < gap) return;
    this.lastSound.set(kind, now);
    play();
  }

  /** Отклик на события боя: вспышки, числа урона, тряска и звук. Правил не меняет — только картинка и звук. */
  private onEvents(now: number) {
    const events = this.s.events.splice(0);
    if (this.still) return;
    const quiet = this.fx.level === 'min';
    for (const e of events) {
      if (e.type === 'hit') {
        if (e.to.kind === 'pest') {
          this.fx.hit(`p${e.to.id}`, now);
          this.fx.burst(e.x, e.y, e.ability ? 12 : 6, '#6f3b24', 4200, now);
          this.flashes.push({ x: e.x, y: e.y - 300, born: now, kind: 'damage', text: String(e.amount) });
          if (!quiet) this.sound('hit', now, 0.06, () => sfx.hit(!!e.ability));
        } else if (e.to.kind === 'fighter') {
          this.fx.hit(`f${e.to.id}`, now);
          this.fx.burst(e.x, e.y, 8, '#b0392b', 4000, now);
          this.fx.shake(0.3);
          if (!quiet) this.sound('cardHurt', now, 0.25, () => sfx.cardHurt());
        } else if (e.to.kind === 'work') {
          this.fx.shake(0.35);
          if (!quiet) this.sound('hurt', now, 0.4, () => sfx.hurt());
        }
      } else if (e.type === 'pestDown') {
        this.fx.burst(e.x, e.y, 18, '#6f3b24', 4500, now);
        this.fx.shake(0.12);
        if (!quiet) this.sound('down', now, 0.08, () => sfx.pestDown(e.pest));
      } else if (e.type === 'collected') {
        if (!quiet) this.sound('collect', now, 0.1, () => sfx.collect(e.amount));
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
        if (!quiet) sfx.steal();
      }
    }
    this.flashes = this.flashes.filter((f) => now - f.born < FLASH_SECONDS);
  }

  /** Название оружия и уровня словами: «Арбалет · уровень 2». */
  private weaponName(kind: WeaponKind, level: number): string {
    const tr = get(t);
    return level > 1 ? `${tr(weaponKey(kind))} · ${tr('defenceArmsLevel' as TranslationKey).replace('{n}', String(level))}` : tr(weaponKey(kind));
  }

  /** Оружие места выстрелило: вспышка у карты, отдача и звук. Урон считает сервер, здесь только показ. */
  private weaponFired(e: Extract<DefenceEvent, { type: 'weaponFired' }>, now: number) {
    const look = weaponPreset(e.kind, e.level);
    const color = weaponColor(e.kind);
    const angle = Math.atan2(e.ty - e.y, e.tx - e.x);
    if (e.kind === 'laser' || e.kind === 'flamethrower' || e.kind === 'ram') {
      this.flashes.push({ x: e.x, y: e.y, born: now, kind: e.kind === 'flamethrower' ? 'flame' : 'arc', x2: e.tx, y2: e.ty, color });
      this.fx.pop(e.tx, e.ty, e.kind === 'laser' ? 4 : 7 + e.level * 2, color, 3500, now);
    } else if (e.kind === 'magnet') {
      this.flashes.push({ x: e.x, y: e.y, born: now, kind: 'ring', radius: 2200 + e.level * 400, color });
    } else if (e.kind === 'mines') {
      this.flashes.push({ x: e.x, y: e.y, born: now, kind: 'ring', radius: 500, color });
    }
    if (FLIES.has(e.kind) || e.kind === 'chainLightning') {
      const reach = FIGHTER_RADIUS * 0.9;
      this.fx.muzzle(e.x + Math.cos(angle) * reach, e.y + Math.sin(angle) * reach, angle, now, look);
    }
    const strength = recoil(e.kind, e.level);
    if (strength > 0) this.fx.kick(`f${e.slot}`, -Math.cos(angle) * 520 * strength, -Math.sin(angle) * 520 * strength, now, 0.12);
    if (this.fx.level !== 'min') this.sound(`w${e.kind}`, now, 0.08, () => sfx.weapon(e.kind, e.level));
  }

  private weaponTaken(e: Extract<DefenceEvent, { type: 'weaponTaken' }>, now: number) {
    const f = this.s.game?.squad[e.slot];
    if (!f) return;
    const tier = tierOf(e.kind);
    const tierWord = tier >= 1 ? ` · ${get(t)(TIER_KEY[tier])}` : '';
    this.flashes.push({ x: f.x, y: f.y, born: now, kind: 'combo', text: this.weaponName(e.kind, e.level) + tierWord });
    this.flashes.push({ x: f.x, y: f.y, born: now, kind: 'ring', radius: 1300 + e.level * 300 + tier * 500, color: TIER_COLOR[tier] });
    this.fx.pop(f.x, f.y, 8 + e.level * 4 + tier * 6, weaponColor(e.kind), 5000 + tier * 1200, now);
    sfx.armsTake(e.level, tier);
  }

  private weaponDropped(e: Extract<DefenceEvent, { type: 'weaponDropped' }>, now: number) {
    const tier = tierOf(e.kind);
    this.fx.pop(e.x, e.y, 6 + tier * 6, TIER_COLOR[tier], 3500 + tier * 1000, now);
    this.flashes.push({ x: e.x, y: e.y, born: now, kind: 'ring', radius: 900 + tier * 600, color: TIER_COLOR[tier] });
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
    const was = this.s.prev?.weaponDrops?.find((d) => d.id === e.id) ?? this.s.game?.weaponDrops?.find((d) => d.id === e.id);
    if (was) this.fx.pop(was.x, was.y, 5, '#8a7a6a', 2500, now);
    sfx.armsLost();
  }

  /** Слой фона, как в одиночной игре: 0 — между волнами, 1 — бой, 2 — босс или работа в беде, 3 — итог волны,
   *  4 — подготовка перед первой волной, 5 — победа, 6 — поражение. */
  private musicTick() {
    const g = this.s.game;
    if (!g) return;
    const end = this.s.lobby?.phase;
    let lvl: number;
    if (end === 'won' || g.phase === 'won') lvl = 5;
    else if (end === 'lost' || g.phase === 'lost') lvl = 6;
    else if (g.phase === 'fighting') lvl = g.pests.some((p) => p.kind === 'sunBoss') || g.work.hp / g.work.maxHp < 0.4 ? 2 : 1;
    else lvl = g.wave === 0 ? 4 : 3;
    if (!music.isRunning() && this.fx.level !== 'min') music.start();
    music.setLevel(lvl);
    music.pause(!!this.s.lobby?.paused);
  }

  private frame = (ms: number) => {
    this.raf = requestAnimationFrame(this.frame);
    const g = this.s.game;
    const c = this.canvas;
    if (!g || !c) return;
    this.musicTick();
    const now = ms / 1000;
    const dt = this.lastTime ? Math.min(0.1, now - this.lastTime) : 0.016;
    this.lastTime = now;
    this.fx.update(dt, now);
    this.onEvents(now);
    // Ввод мест этого экрана: движение и способности; нажатия уходят сразу, прицел — по кадру.
    if (this.s.playing && g.phase === 'fighting') this.sendInputs(g);
    else {
      this.pressedBy.clear();
      this.dropBy.clear();
    }
    const ctx = c.getContext('2d');
    if (!ctx || !this.w) return;
    const dpr = window.devicePixelRatio || 1;
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    const alpha = this.s.frameAt ? Math.max(0, Math.min(1, (performance.now() - this.s.frameAt) / this.s.frameGap)) : 1;
    // Пока на сцене не бой, предыдущий кадр не нужен: стоящие карты и так на месте.
    draw(ctx, this.w, this.h, {
      state: g,
      prev: g.phase === 'fighting' ? this.s.prev : null,
      alpha,
      now,
      still: this.still,
      paused: !!this.s.lobby?.paused,
      workImage: this.workImage,
      cardImages: this.cardImages,
      flashes: this.flashes,
      aim: this.aim,
      markSeed: this.markSeed(),
      fx: this.fx,
      playing: [],
      poses: new Map(),
      pictures: this.pictures,
      placing: null,
      sps: 30,
      labels: this.labels(),
    });
  };
}
