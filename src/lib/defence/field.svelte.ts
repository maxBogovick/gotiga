// Поле «Обороны работы» на странице: цикл кадров, шаги движка, клавиши и мышь,
// рисование на холсте, картинки и движения карт. Состояние партии и команды
// серверу — в `DefenceSession`; поле только читает её и вызывает её методы.
// Сессия зовёт поле через `hooks`.

import { tick } from 'svelte';
import { motionFor } from '$lib/battles';
import { sfx } from '$lib/sfx';
import type { Motion, MotionOccasion } from '$lib/types/api';
import {
  CELL,
  COLS,
  ROWS,
  HELD_DOWN,
  HELD_LEFT,
  HELD_RIGHT,
  HELD_UP,
  PRESS_ACT,
  PRESS_SWITCH,
  ROOM_H,
  ROOM_W,
  type Action,
  type DefenceEvent,
} from './engine';
import { draw, FLASH_SECONDS, type Flash } from './draw';
import { landSeconds, poses, preload, spanSeconds, type Playing } from './motion';
import type { DefenceHooks, DefenceSession } from './session.svelte';

export type FieldLabels = { land: Record<string, string>; sec: string; range: string; boss: string; quench: string };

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
const ACT: Record<string, number> = { Digit1: PRESS_ACT[0], Digit2: PRESS_ACT[1], Digit3: PRESS_ACT[2] };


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
  private labels: () => FieldLabels = () => ({ land: {}, sec: '', range: '', boss: '', quench: '' });
  private playing: Playing[] = [];
  private workImage: HTMLImageElement | null = null;
  private cardImages: (HTMLImageElement | null)[] = [];
  private pictures = new Map<string, HTMLImageElement>();
  private flashes: Flash[] = [];
  private aim: { x: number; y: number } | null = null;
  private held = 0;
  private pressed = 0;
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
    },
    event: (e, now) => this.onEvent(e, now),
    focusField: () => {
      // Поле ещё закрыто для фокуса (`inert`) до обновления страницы.
      void tick().then(() => this.canvas?.focus());
    },
    left: () => {
      cancelAnimationFrame(this.raf);
    },
  };

  /** Связать с сессией; `labels` — подписи на поле на языке читателя. */
  attach(session: DefenceSession, labels: () => FieldLabels) {
    this.s = session;
    this.labels = labels;
  }

  mount() {
    this.still = matchMedia('(prefers-reduced-motion: reduce)').matches;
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
      const onWork = e.to.kind === 'work';
      const fx = onWork ? ROOM_W / 2 : e.x;
      const fy = onWork ? ROOM_H / 2 - 1700 : e.y;
      // Удары в одно место за треть секунды складываются в одно число, а не в кучу.
      const kind = onWork ? 'work' : 'damage';
      const same = born === now ? this.flashes.find((f) => f.kind === kind && f.born >= now - 0.3 && f.born <= now && Math.hypot(f.x - fx, f.y - fy) < 800) : undefined;
      if (same) same.text = String(Number(same.text) + e.amount);
      else this.flashes.push({ x: fx, y: fy, born, kind, text: String(e.amount) });
    } else if (e.type === 'reflected') {
      if (now - this.lastReflect > 0.25) {
        this.lastReflect = now;
        sfx.reflect();
      }
    } else if (e.type === 'workBurning') {
      sfx.ignite();
    } else if (e.type === 'fireLevel') {
      if (e.level < this.fireWas) sfx.quench();
      this.fireWas = e.level;
    } else if (e.type === 'pestDown') {
      this.s.waveKilled++;
      if (now - this.lastDown > 0.12) {
        this.lastDown = now;
        sfx.down();
      }
      if (e.dust > 0) this.flashes.push({ x: e.x, y: e.y + 300, born: now, kind: 'heal', text: `+${e.dust} ✦` });
    } else if (e.type === 'healed') {
      const f = this.s.game.squad[e.slot];
      if (f) this.flashes.push({ x: f.x, y: f.y, born: now, kind: 'heal', text: `+${e.amount}` });
    } else if (e.type === 'acted') {
      const r = RING[e.action];
      const f = this.s.game.squad[e.slot];
      if (f) {
        if (e.action === 'heal' || e.action === 'shield') this.play('mend', e.slot, `f${e.slot}`, { x: f.x, y: f.y }, now);
        else {
          const near = this.s.game.pests.find((p) => p.kind !== 'sunbeam' && p.kind !== 'fireBeam' && Math.hypot(p.x - e.x, p.y - e.y) < 1200);
          this.play('spell', e.slot, near ? `p${near.id}` : null, near ? { x: near.x, y: near.y } : { x: e.x, y: e.y }, now);
        }
      }
      if (r && f) {
        const atAim = e.action === 'slow';
        this.flashes.push({ x: atAim ? e.x : f.x, y: atAim ? e.y : f.y, born: now, kind: 'ring', radius: r });
      }
    }
  };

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

  frame = (ms: number) => {
    this.raf = requestAnimationFrame(this.frame);
    const now = ms / 1000;
    const dt = Math.min(0.25, this.last ? now - this.last : 0);
    this.last = now;
    if (!this.s.engine || !this.s.game) return;
    const stepDur = 1 / this.s.engine.stepsPerSecond;
    if (this.s.game.phase === 'fighting' && !this.s.paused) {
      this.acc += dt;
      let ticked = false;
      while (this.acc >= stepDur) {
        const a = this.aim ?? this.fallbackAim();
        // Способности срабатывают сами, когда у указателя мыши вредитель.
        const phase = this.s.engine.tick(this.held, this.pressed, a.x, a.y, this.aim !== null);
        this.pressed = 0;
        this.acc -= stepDur;
        ticked = true;
        // Конец волны посреди кадра: следующих шагов не делать.
        if (phase !== 1) break;
      }
      if (ticked) this.s.take(now);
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
    draw(ctx, this.cssW, this.cssH, {
      state: this.s.game,
      prev: this.s.prevGame,
      alpha,
      now,
      still: this.still,
      workImage: this.workImage,
      cardImages: this.cardImages,
      flashes: this.flashes,
      aim: this.aim,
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
    if (e.code === 'Space' || e.code === 'Escape') {
      if (this.s.game.phase !== 'fighting') return;
      e.preventDefault();
      this.setPaused(!this.s.paused);
      return;
    }
    // На паузе и между волнами Tab снова водит фокус по кнопкам.
    if (this.s.game.phase !== 'fighting' || this.s.paused) return;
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
    this.aim = null;
    this.s.hoverCell = null;
  };

  onKeyUp = (e: KeyboardEvent) => {
    if (MOVE[e.code]) this.held &= ~MOVE[e.code];
  };

  setPaused = (on: boolean) => {
    this.s.paused = on;
    this.held = 0;
    this.pressed = 0;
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
    return { x: ((e.clientX - r.left) / r.width) * ROOM_W, y: ((e.clientY - r.top) / r.height) * ROOM_H };
  };

  onPointerMove = (e: MouseEvent) => {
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
