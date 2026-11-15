// Отклик на удары в «Обороне работы»: вспышка, сжатие, отдача, частицы, тряска
// поля, остановка кадра, след снаряда. Только картинка и время страницы:
// состояние партии и переигровка на сервере этого не видят. Настройка
// «Эффекты» (`gotiga_defence_fx`) выбирает, что из этого включено.

import type { FxPreset, Pest } from './types';
import { IMPACT_SECONDS, MUZZLE_SECONDS } from './attackfx';
import { trailMax, type Dyn } from './dynamics';

export type FxLevel = 'min' | 'norm' | 'full';
export const FX_LEVELS: FxLevel[] = ['min', 'norm', 'full'];

const KEY = 'gotiga_defence_fx';

/** Что включено на каждом уровне. Числа в движке (замах, отбрасывание, разгон)
 *  от уровня не зависят: от них зависит переигровка. */
export interface FxFlags {
  /** Белая вспышка попавшего. */
  flash: boolean;
  /** Число урона с рывком и размером от урона. */
  num: boolean;
  /** Сжатие и растяжение на попадании. */
  squash: boolean;
  /** Вспышка выстрела, след и отдача. */
  shot: boolean;
  /** Показать замах вредителя и бросок на удар. */
  wind: boolean;
  /** Анимация гибели. */
  die: boolean;
  /** Частицы. */
  parts: boolean;
  /** Остановка кадра на сильном ударе. */
  stop: boolean;
  /** Тряска поля и красный край при малом здоровье. */
  shake: boolean;
  /** Тени, порядок рисования по вертикали, подпрыгивание и пыль под ногами. */
  depth: boolean;
  /** Пыль-награда летит к счёту. */
  coins: boolean;
  /** Замедление времени на гибели босса. */
  slow: boolean;
  /** Движение в комнате: пылинки в луче окна. */
  ambient: boolean;
  /** Баннер волны и выход босса. */
  banner: boolean;
}

export function flagsOf(level: FxLevel): FxFlags {
  const norm = level !== 'min';
  const full = level === 'full';
  return { flash: true, num: true, squash: norm, shot: norm, wind: norm, die: norm, depth: norm, coins: norm, slow: norm, ambient: norm, banner: norm, parts: full, stop: full, shake: full };
}

export function loadFxLevel(): FxLevel {
  try {
    const v = localStorage.getItem(KEY);
    if (v === 'min' || v === 'norm' || v === 'full') return v;
  } catch {
    // Хранилище закрыто — уровень по умолчанию.
  }
  // Без выбора игрока — «Полные»: отклик на удары и есть половина ощущения боя.
  return typeof matchMedia !== 'undefined' && matchMedia('(prefers-reduced-motion: reduce)').matches ? 'min' : 'full';
}

export function saveFxLevel(level: FxLevel) {
  try {
    localStorage.setItem(KEY, level);
  } catch {
    // Выбор живёт до перезагрузки.
  }
}

export interface Particle {
  x: number;
  y: number;
  vx: number;
  vy: number;
  born: number;
  life: number;
  r: number;
  color: string;
}

interface Kick {
  dx: number;
  dy: number;
  t0: number;
  dur: number;
}

/** Пылинка-награда, летит от места гибели к счёту. */
export interface Coin {
  x: number;
  y: number;
  tx: number;
  ty: number;
  born: number;
  dur: number;
}

export interface Muzzle {
  x: number;
  y: number;
  angle: number;
  born: number;
  /** Вид вспышки; нет — прежняя жёлтая. */
  preset?: FxPreset;
}

/** Круг, крест или брызги на месте попадания, по пресету карты. */
export interface Impact {
  x: number;
  y: number;
  born: number;
  seed: number;
  preset: FxPreset;
}

export interface Ghost {
  pest: Pest;
  x: number;
  y: number;
  born: number;
}

/** Крупная надпись на поле: номер волны или имя босса. */
export interface Banner {
  title: string;
  sub: string;
  born: number;
  boss: boolean;
  /** Сколько секунд держится. */
  dur: number;
}

export const BANNER_FOR = 2.2;
/** Баннер начала волны: игра стоит, пока он на экране. */
export const WAVE_START_HOLD = 1.5;
/** После гибели последнего вредителя итог волны ждёт столько секунд (у босса — дольше). */
export const WAVE_END_HOLD = 0.6;
export const FLASH_FOR = 0.09;
export const MUZZLE_FOR = 0.07;
export const GHOST_FOR = 0.4;

/** Как тело стоит из-за эффектов в это мгновение. */
export interface FxPose {
  dx: number;
  dy: number;
  sx: number;
  sy: number;
  /** 0..1, доля белой вспышки. */
  flash: number;
}

export class Fx {
  level: FxLevel = 'norm';
  flags: FxFlags = flagsOf('norm');
  particles: Particle[] = [];
  muzzles: Muzzle[] = [];
  impacts: Impact[] = [];
  ghosts: Ghost[] = [];
  coins: Coin[] = [];
  banner: Banner | null = null;
  /** Идущий сквозняк: с какой стороны дует и когда начался. */
  windSide: 'top' | 'right' | 'bottom' | 'left' | null = null;
  private windAt = -1;
  /** Следы порчи на работе: сколько ступеней показано сейчас, плавно к нужному. */
  private mShown = 0;
  private mTarget = 0;
  private mFrom = 0;
  private mAt = 0;
  private shineAt = -1;
  private punchAt = -1;
  /** Сколько пылинок долетело с прошлого вопроса: счёт подпрыгивает. */
  private arrived = 0;
  private puffAt = new Map<string, number>();
  /** Последние точки каждого снаряда: след. */
  trails = new Map<number, { x: number; y: number }[]>();
  private hits = new Map<string, number>();
  private kicks = new Map<string, Kick>();
  private trauma = 0;
  /** Сила тряски поля, 0–1: настройка из админки. */
  shakeScale = 0.4;
  private frozenUntil = 0;
  private lastFreeze = 0;
  /** Выбранная динамика выстрела (`dynamics.ts`); нет — как сейчас. На «Минимум» не действует. */
  dyn: Dyn | null = null;
  private slowUntilMs = 0;
  private slowScale = 1;

  setDyn(d: Dyn | null) {
    this.dyn = d;
  }

  private dynOn(): boolean {
    return !!this.dyn && this.level !== 'min';
  }

  /** Тряска от динамики: не зависит от флага «shake», но не на «Минимум». */
  dynShake(by: number) {
    if (this.dynOn()) this.trauma = Math.min(1, this.trauma + by);
  }

  /** Остановка кадра от динамики; не чаще раза в 0,15 с. */
  dynFreeze(now: number, sec: number) {
    if (!this.dynOn() || now - this.lastFreeze < 0.15) return;
    this.lastFreeze = now;
    this.frozenUntil = Math.max(this.frozenUntil, now + sec);
  }

  /** Частицы от динамики: без флага «parts», но не на «Минимум». */
  dynBurst(x: number, y: number, n: number, color: string, speed: number, now: number) {
    if (!this.dynOn() || n <= 0) return;
    for (let i = 0; i < n; i++) {
      const a = Math.random() * Math.PI * 2;
      const v = speed * (0.4 + Math.random() * 0.6);
      this.particles.push({ x, y, vx: Math.cos(a) * v, vy: Math.sin(a) * v, born: now, life: 0.25 + Math.random() * 0.3, r: 40 + Math.random() * 50, color });
    }
    if (this.particles.length > 260) this.particles.splice(0, this.particles.length - 260);
  }

  /** Всплеск частиц для новых свойств выстрела (рикошет, осколки, взрыв): на «Обычные» и «Полные». */
  pop(x: number, y: number, n: number, color: string, speed: number, now: number) {
    if (this.level === 'min') return;
    for (let i = 0; i < n; i++) {
      const a = Math.random() * Math.PI * 2;
      const v = speed * (0.4 + Math.random() * 0.6);
      this.particles.push({ x, y, vx: Math.cos(a) * v, vy: Math.sin(a) * v, born: now, life: 0.25 + Math.random() * 0.3, r: 40 + Math.random() * 50, color });
    }
    if (this.particles.length > 260) this.particles.splice(0, this.particles.length - 260);
  }

  /** Замедлить время страницы на `sec` секунд (по часам браузера) до доли `scale`. */
  dynSlow(sec: number, scale: number) {
    if (!this.dynOn()) return;
    this.slowUntilMs = performance.now() + sec * 1000;
    this.slowScale = scale;
  }

  /** Во сколько раз идёт время страницы сейчас: 1 или доля замедления. */
  timeScale(): number {
    return performance.now() < this.slowUntilMs ? this.slowScale : 1;
  }

  set(level: FxLevel) {
    this.level = level;
    this.flags = flagsOf(level);
    if (!this.flags.parts) this.particles = [];
  }

  reset() {
    this.particles = [];
    this.muzzles = [];
    this.impacts = [];
    this.ghosts = [];
    this.coins = [];
    this.banner = null;
    this.windSide = null;
    this.windAt = -1;
    this.mShown = this.mTarget = this.mFrom = 0;
    this.shineAt = this.punchAt = -1;
    this.arrived = 0;
    this.puffAt.clear();
    this.trails.clear();
    this.hits.clear();
    this.kicks.clear();
    this.trauma = 0;
    this.frozenUntil = 0;
    this.slowUntilMs = 0;
  }

  /** Попали в тело `key` (`f0`…`f2` — карты, `p<id>` — вредители). */
  hit(key: string, now: number) {
    this.hits.set(key, now);
  }

  /** Короткий рывок тела: сдвиг и возврат за `dur` секунд. */
  kick(key: string, dx: number, dy: number, now: number, dur: number) {
    this.kicks.set(key, { dx, dy, t0: now, dur });
  }

  /** Запас тряски 0..1: растёт на сильных событиях, гаснет сам. */
  shake(by: number) {
    if (this.flags.shake) this.trauma = Math.min(1, this.trauma + by);
  }

  /** Остановить ход шагов на `sec` секунд; не чаще раза в 0,25 с. */
  freeze(now: number, sec: number) {
    if (!this.flags.stop || now - this.lastFreeze < 0.25) return;
    this.lastFreeze = now;
    this.frozenUntil = now + sec;
  }

  frozen(now: number): boolean {
    return now < this.frozenUntil;
  }

  burst(x: number, y: number, n: number, color: string, speed: number, now: number) {
    if (!this.flags.parts) return;
    for (let i = 0; i < n; i++) {
      const a = Math.random() * Math.PI * 2;
      const v = speed * (0.5 + Math.random() * 0.5);
      this.particles.push({ x, y, vx: Math.cos(a) * v, vy: Math.sin(a) * v, born: now, life: 0.35 + Math.random() * 0.25, r: 55 + Math.random() * 60, color });
    }
    if (this.particles.length > 260) this.particles.splice(0, this.particles.length - 260);
  }

  announce(title: string, sub: string, now: number, boss: boolean, dur = BANNER_FOR) {
    if (this.flags.banner) this.banner = { title, sub, born: now, boss, dur };
    if (boss) this.punchAt = now;
  }

  /** Сквозняк со стороны `side`: по полю идут полосы ветра. */
  blow(side: 'top' | 'right' | 'bottom' | 'left', now: number) {
    this.windSide = side;
    this.windAt = now;
  }

  /** Доля сквозняка 0..1 или null, если он не идёт. */
  windAge(now: number): number | null {
    const a = (now - this.windAt) / 2.4;
    return this.windSide && a >= 0 && a <= 1 ? a : null;
  }

  /** Починили работу: по ней проходит блик. */
  shine(now: number) {
    this.shineAt = now;
  }

  /** Доля блика 0..1 или null, если он не идёт. */
  shineAge(now: number): number | null {
    const a = (now - this.shineAt) / 0.9;
    return this.shineAt >= 0 && a >= 0 && a <= 1 ? a : null;
  }

  /** Сколько ступеней порчи рисовать: от прежнего числа к новому за 0,7 с. */
  workMarks(now: number, target: number): number {
    if (target !== this.mTarget) {
      this.mFrom = this.mShown;
      this.mTarget = target;
      this.mAt = now;
    }
    const p = Math.min(1, (now - this.mAt) / 0.7);
    this.mShown = this.mFrom + (this.mTarget - this.mFrom) * p;
    return this.mShown;
  }

  /** Поле на миг приближается при выходе босса. */
  zoom(now: number): number {
    const a = (now - this.punchAt) / 0.9;
    return this.punchAt >= 0 && a >= 0 && a < 1 ? 1 + 0.06 * (1 - a) * (1 - a) : 1;
  }

  /** Пыль за вредителя: от точки гибели к точке `to` на краю поля. */
  coin(x: number, y: number, to: { x: number; y: number }, now: number) {
    if (!this.flags.coins) return;
    this.coins.push({ x, y, tx: to.x, ty: to.y, born: now, dur: 0.5 + Math.random() * 0.25 });
    if (this.coins.length > 60) this.coins.shift();
  }

  /** Сколько пылинок долетело; обнуляет счётчик. */
  takeArrived(): number {
    const n = this.arrived;
    this.arrived = 0;
    return n;
  }

  /** Облачко пыли из-под ног карты: не чаще раза в 0,09 с на тело. */
  puff(x: number, y: number, now: number, key: string) {
    if (!this.flags.depth || now - (this.puffAt.get(key) ?? -1) < 0.09) return;
    this.puffAt.set(key, now);
    for (let i = 0; i < 2; i++) {
      const a = Math.random() * Math.PI * 2;
      this.particles.push({ x, y, vx: Math.cos(a) * 900, vy: Math.sin(a) * 500 - 300, born: now, life: 0.4, r: 70 + Math.random() * 50, color: 'rgba(120,98,76,0.55)' });
    }
  }

  muzzle(x: number, y: number, angle: number, now: number, preset?: FxPreset) {
    if (!this.flags.shot) return;
    this.muzzles.push({ x, y, angle, born: now, preset });
    if (preset) this.burstAt(x + Math.cos(angle) * 500, y + Math.sin(angle) * 500, preset.muzzle.particles, preset.muzzle.color, 5200 * (preset.muzzle.size / 100), now);
  }

  /** Попадание по пресету: круг или крест, частицы цвета пресета, тряска и остановка кадра по его числам. */
  impact(preset: FxPreset, x: number, y: number, now: number) {
    const m = preset.impact;
    // Удар по площади бьёт многих разом: больше четырёх попаданий за мгновение сливаются в первые.
    let recent = 0;
    for (const i of this.impacts) if (now - i.born < 0.06) recent++;
    if (recent >= 4) return;
    if (this.flags.shot) this.impacts.push({ x, y, born: now, seed: Math.floor(now * 1000) % 997, preset });
    this.burstAt(x, y, m.particles, m.color, 5000 * (m.size / 100), now);
    if (m.shake) this.shake((m.shake / 100) * 0.6);
    if (m.freeze) this.freeze(now, (m.freeze / 100) * 0.1);
    if (this.impacts.length > 40) this.impacts.splice(0, this.impacts.length - 40);
  }

  /** Частицы по пресету: с уровня «Обычные» (в игре и в предпросмотре админки). */
  private burstAt(x: number, y: number, n: number, color: string, speed: number, now: number) {
    if (!this.flags.shot || n <= 0) return;
    for (let i = 0; i < n; i++) {
      const a = Math.random() * Math.PI * 2;
      const v = speed * (0.4 + Math.random() * 0.6);
      this.particles.push({ x, y, vx: Math.cos(a) * v, vy: Math.sin(a) * v, born: now, life: 0.3 + Math.random() * 0.3, r: 40 + Math.random() * 50, color });
    }
    if (this.particles.length > 260) this.particles.splice(0, this.particles.length - 260);
  }

  ghost(pest: Pest, now: number) {
    if (this.flags.die) this.ghosts.push({ pest: { ...pest }, x: pest.x, y: pest.y, born: now });
  }

  /** Следы снарядов: запомнить, где каждый был, забыть улетевшие. */
  follow(shots: { id: number; x: number; y: number }[]) {
    if (!this.flags.shot) {
      this.trails.clear();
      return;
    }
    const live = new Set<number>();
    for (const s of shots) {
      live.add(s.id);
      const t = this.trails.get(s.id) ?? [];
      t.push({ x: s.x, y: s.y });
      while (t.length > trailMax(this.dyn)) t.shift();
      this.trails.set(s.id, t);
    }
    for (const id of [...this.trails.keys()]) if (!live.has(id)) this.trails.delete(id);
  }

  update(dt: number, now: number) {
    this.trauma = Math.max(0, this.trauma - 1.8 * dt);
    const drag = Math.min(1, 4 * dt);
    for (const p of this.particles) {
      p.x += p.vx * dt;
      p.y += p.vy * dt;
      p.vx -= p.vx * drag;
      p.vy -= p.vy * drag;
    }
    this.particles = this.particles.filter((p) => now - p.born < p.life);
    this.muzzles = this.muzzles.filter((m) => now - m.born < (m.preset ? MUZZLE_SECONDS : MUZZLE_FOR));
    this.impacts = this.impacts.filter((i) => now - i.born < IMPACT_SECONDS);
    this.ghosts = this.ghosts.filter((g) => now - g.born < GHOST_FOR);
    this.coins = this.coins.filter((c) => {
      const live = now - c.born < c.dur;
      if (!live) this.arrived++;
      return live;
    });
    for (const [k, v] of this.hits) if (now - v > 1) this.hits.delete(k);
    for (const [k, v] of this.kicks) if (now - v.t0 > v.dur) this.kicks.delete(k);
  }

  /** Смещение и поворот всего поля от тряски; для вида сверху — больше поворот. */
  shakeOffset(): { x: number; y: number; rot: number; scale: number } {
    const t = this.trauma * this.trauma;
    if (t <= 0 || !(this.flags.shake || this.dynOn())) return { x: 0, y: 0, rot: 0, scale: 1 };
    // Поле чуть увеличивается, чтобы за краем не показывался фон страницы.
    const k = this.shakeScale;
    return { x: (Math.random() * 2 - 1) * 140 * t * k, y: (Math.random() * 2 - 1) * 140 * t * k, rot: (Math.random() * 2 - 1) * 0.018 * t * k, scale: 1 + 0.03 * this.trauma * k };
  }

  /** Эффекты тела `key` в момент `now`. */
  pose(key: string, now: number): FxPose {
    const out: FxPose = { dx: 0, dy: 0, sx: 1, sy: 1, flash: 0 };
    const at = this.hits.get(key);
    if (at !== undefined) {
      const age = now - at;
      if (this.flags.flash && age >= 0 && age < FLASH_FOR) out.flash = 1 - age / FLASH_FOR;
      if (this.flags.squash && age >= 0 && age < 0.6) {
        // Пружина: сжатие 0,3 с затуханием и звоном.
        const s = 0.3 * Math.exp(-9 * age) * Math.cos(18 * age);
        out.sx = 1 + s;
        out.sy = 1 - s;
      }
    }
    const k = this.kicks.get(key);
    if (k) {
      const q = (now - k.t0) / k.dur;
      if (q >= 0 && q < 1) {
        // Туда быстро, обратно плавно.
        const f = q < 0.3 ? q / 0.3 : 1 - (q - 0.3) / 0.7;
        out.dx = k.dx * f;
        out.dy = k.dy * f;
      }
    }
    return out;
  }
}
