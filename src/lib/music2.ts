// Исполнитель мелодий второго поколения. В отличие от `music.ts` (осцилляторы),
// звуки здесь собираются как у настоящих инструментов:
//  - гитара и бас — модель щипковой струны (Karplus-Strong), для электрогитары
//    сверху перегруз и «колонка» (срез верхов и низов), готовые буферы считаются
//    один раз на ноту и хранятся;
//  - орган, струнные, соло-гитара — живые осцилляторы, но с ровной огибающей
//    (звук держится на уровне, а не нарастает и затухает);
//  - электропиано и колокол — FM; ударные — готовые буферы (бочка, малый, хэт, крэш, том);
//  - двойная гитара влево и вправо, общая реверберация, на выходе компрессор.
// Партии пишутся в `music-tracks-v2.ts` строками (`music-notation.ts`).

import { soundOn } from './sfx';
import { TRACKS_V2, type Layer, type TrackV2 } from './music-tracks-v2';
import { isDrum, parseDrumBar, parseNoteBar, type Ev, type Inst } from './music-notation';

const mtof = (m: number) => 440 * Math.pow(2, (m - 69) / 12);

interface Parsed {
  track: TrackV2;
  step: number;
  spb: number;
  layers: { layer: Layer; bars: (Ev[] | undefined)[][] }[];
  /** Уровни 3–6 (экраны игры), для которых у мелодии есть свои партии. */
  scenes: Set<number>;
}

function parse(track: TrackV2): Parsed {
  const spb = track.stepsPerBar ?? 16;
  return {
    track,
    step: 60 / track.bpm / 4,
    spb,
    scenes: new Set(track.layers.flatMap((l) => l.at ?? [])),
    layers: track.layers.map((layer) => ({
      layer,
      bars: layer.bars.map((s) => {
        const row: (Ev[] | undefined)[] = new Array(spb);
        const evs = (isDrum(layer.inst) ? parseDrumBar(s) : parseNoteBar(s)).evs;
        for (const e of evs) if (e.step < spb) (row[e.step] ??= []).push(e);
        return row;
      }),
    })),
  };
}

/** Громкость и доля реверберации по инструментам. */
const BASE: Record<Inst, { g: number; send: number }> = {
  dgtr: { g: 0.26, send: 0.1 },
  cgtr: { g: 0.22, send: 0.18 },
  bass: { g: 0.34, send: 0 },
  organ: { g: 1, send: 0.14 },
  strings: { g: 1, send: 0.35 },
  lead: { g: 0.1, send: 0.25 },
  epiano: { g: 0.2, send: 0.25 },
  bell: { g: 0.18, send: 0.45 },
  chip: { g: 0.06, send: 0.05 },
  tri: { g: 0.3, send: 0 },
  kick: { g: 0.55, send: 0 },
  snare: { g: 0.4, send: 0.16 },
  hat: { g: 0.13, send: 0.05 },
  crash: { g: 0.2, send: 0.2 },
  tom: { g: 0.4, send: 0.1 },
};

let cur: Parsed | null = null;
let trackId = TRACKS_V2[0].id;
let ctx: AudioContext | null = null;
let master: GainNode | null = null;
let mix: GainNode | null = null;
let vsend: GainNode | null = null;
let lfoGain: GainNode | null = null;
let lfo: OscillatorNode | null = null;
let timer = 0;
let nextAt = 0;
let step = 0;
let level = 0;
let paused = false;
let forced = false;
/** Громкость фона, 0–1. */
let volume = 1;
let warmToken = 0;
const cache = new Map<string, AudioBuffer>();

// ───────────────────────── Расчёт звуков ─────────────────────────

function rng(seed: number) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

/** Щипковая струна. `rho` — сохранение звука за круг (ближе к 1 — дольше), `bright` — яркость щипка. */
function ks(freq: number, secs: number, sr: number, rho: number, bright: number, seed: number): Float32Array {
  const N = Math.max(2, Math.round(sr / freq - 0.5));
  const r = rng(seed);
  const buf = new Float32Array(N);
  let lp = 0;
  let mx = 0;
  for (let i = 0; i < N; i++) {
    lp += bright * (r() * 2 - 1 - lp);
    buf[i] = lp;
    mx = Math.max(mx, Math.abs(lp));
  }
  for (let i = 0; i < N; i++) buf[i] /= mx || 1;
  const out = new Float32Array(Math.floor(secs * sr));
  let idx = 0;
  for (let i = 0; i < out.length; i++) {
    const nx = idx + 1 === N ? 0 : idx + 1;
    out[i] = buf[idx];
    buf[idx] = rho * 0.5 * (buf[idx] + buf[nx]);
    idx = nx;
  }
  return out;
}

function lowpass(x: Float32Array, fc: number, sr: number, passes = 1) {
  const a = 1 - Math.exp((-2 * Math.PI * fc) / sr);
  for (let p = 0; p < passes; p++) {
    let y = 0;
    for (let i = 0; i < x.length; i++) {
      y += a * (x[i] - y);
      x[i] = y;
    }
  }
}

function highpass(x: Float32Array, fc: number, sr: number) {
  const a = Math.exp((-2 * Math.PI * fc) / sr);
  let py = 0;
  let px = 0;
  for (let i = 0; i < x.length; i++) {
    const cur = x[i];
    py = a * (py + cur - px);
    px = cur;
    x[i] = py;
  }
}

function drive(x: Float32Array, k: number) {
  const n = Math.tanh(k);
  for (let i = 0; i < x.length; i++) x[i] = Math.tanh(k * x[i]) / n;
}

function normalise(x: Float32Array, peak = 0.9) {
  let mx = 0;
  for (let i = 0; i < x.length; i++) mx = Math.max(mx, Math.abs(x[i]));
  if (!mx) return;
  const g = peak / mx;
  for (let i = 0; i < x.length; i++) x[i] *= g;
  // Короткое нарастание в начале против щелчка.
  const f = Math.min(x.length, 64);
  for (let i = 0; i < f; i++) x[i] *= i / f;
}

function toBuffer(x: Float32Array): AudioBuffer {
  const b = ctx!.createBuffer(1, x.length, ctx!.sampleRate);
  b.copyToChannel(x, 0);
  return b;
}

function cached(key: string, make: () => Float32Array): AudioBuffer {
  let b = cache.get(key);
  if (!b) {
    b = toBuffer(make());
    cache.set(key, b);
  }
  return b;
}

/** Электрогитара: ноты (или квинт-аккорд от первой), перегруз, колонка. */
function dgtrBuf(ev: Ev, k: number): AudioBuffer {
  const key = `dgtr|${ev.midis.join(',')}|${ev.power ? 1 : 0}${ev.mute ? 1 : 0}|${k}`;
  return cached(key, () => {
    const sr = ctx!.sampleRate;
    const midis = ev.power ? [ev.midis[0], ev.midis[0] + 7, ev.midis[0] + 12] : ev.midis;
    const secs = ev.mute ? 0.4 : 2.6;
    const out = new Float32Array(Math.floor(secs * sr));
    midis.forEach((m, i) => {
      const s = ks(mtof(m), secs, sr, ev.mute ? 0.955 : 0.9985, ev.mute ? 0.35 : 0.55, 11 + m * 3 + i);
      for (let j = 0; j < out.length; j++) out[j] += s[j];
    });
    normalise(out, 1);
    drive(out, k);
    lowpass(out, ev.mute ? 2600 : 3400, sr, 2);
    highpass(out, 110, sr);
    normalise(out);
    return out;
  });
}

/** Одна нота чистой гитары, баса, электропиано или колокола. */
function noteBuf(inst: Inst, midi: number): AudioBuffer {
  return cached(`${inst}|${midi}`, () => {
    const sr = ctx!.sampleRate;
    const f = mtof(midi);
    let out: Float32Array;
    if (inst === 'cgtr') {
      out = ks(f, 2.4, sr, 0.9972, 0.5, 5 + midi);
      lowpass(out, 5200, sr);
    } else if (inst === 'bass') {
      out = ks(f, 1.8, sr, 0.9965, 0.2, 3 + midi);
      for (let i = 0; i < out.length; i++) out[i] += 0.6 * Math.sin((2 * Math.PI * f * i) / sr) * Math.exp(-(i / sr) * 2.4);
      lowpass(out, 950, sr);
    } else if (inst === 'epiano') {
      out = new Float32Array(Math.floor(2.2 * sr));
      for (let i = 0; i < out.length; i++) {
        const t = i / sr;
        const idx = 2.2 * Math.exp(-t * 5) + 0.3;
        const ph = 2 * Math.PI * f * t;
        out[i] = Math.sin(ph + idx * Math.sin(ph)) * Math.exp(-t * 1.7) + 0.12 * Math.sin(ph * 14) * Math.exp(-t * 22);
      }
    } else {
      // Колокол.
      out = new Float32Array(Math.floor(2.6 * sr));
      for (let i = 0; i < out.length; i++) {
        const t = i / sr;
        const ph = 2 * Math.PI * f * t;
        out[i] = Math.sin(ph + 4 * Math.exp(-t * 3) * Math.sin(ph * 3.5)) * Math.exp(-t * 1.5);
      }
    }
    normalise(out);
    return out;
  });
}

function drumBuf(kind: string): AudioBuffer {
  return cached(`drum|${kind}`, () => {
    const sr = ctx!.sampleRate;
    const r = rng(kind.length * 977 + kind.charCodeAt(0));
    const mk = (secs: number) => new Float32Array(Math.floor(secs * sr));
    let x: Float32Array;
    if (kind === 'kick') {
      x = mk(0.5);
      let ph = 0;
      for (let i = 0; i < x.length; i++) {
        const t = i / sr;
        ph += (2 * Math.PI * (48 + 110 * Math.exp(-t * 30))) / sr;
        x[i] = Math.sin(ph) * Math.exp(-t * 8) + (r() * 2 - 1) * Math.exp(-t * 600) * 0.35;
      }
      drive(x, 1.6);
    } else if (kind === 'snare') {
      x = mk(0.38);
      const n = mk(0.38);
      for (let i = 0; i < n.length; i++) n[i] = (r() * 2 - 1) * Math.exp(-(i / sr) * 16);
      highpass(n, 1500, sr);
      for (let i = 0; i < x.length; i++) {
        const t = i / sr;
        x[i] = (Math.sin(2 * Math.PI * 180 * t) * 0.55 + Math.sin(2 * Math.PI * 330 * t) * 0.25) * Math.exp(-t * 26) + n[i] * 0.9;
      }
      drive(x, 1.4);
    } else if (kind === 'hat' || kind === 'hat-open') {
      const open = kind === 'hat-open';
      x = mk(open ? 0.6 : 0.12);
      const f = [205.3, 304.4, 369.6, 522.7, 540, 800];
      for (let i = 0; i < x.length; i++) {
        const t = i / sr;
        let sq = 0;
        for (const fr of f) sq += Math.sin(2 * Math.PI * fr * t) >= 0 ? 1 : -1;
        x[i] = ((r() * 2 - 1) * 0.6 + (sq / f.length) * 0.4) * Math.exp(-t * (open ? 8 : 65));
      }
      highpass(x, 7000, sr);
      highpass(x, 7000, sr);
    } else if (kind === 'crash') {
      x = mk(2.6);
      for (let i = 0; i < x.length; i++) {
        const t = i / sr;
        x[i] = (r() * 2 - 1) * (1 - Math.exp(-t * 80)) * Math.exp(-t * 2.1);
      }
      highpass(x, 3500, sr);
    } else {
      // Том: верхний или нижний.
      const lo = kind === 'tom-lo';
      x = mk(0.55);
      let ph = 0;
      const f0 = lo ? 130 : 190;
      const f1 = lo ? 80 : 120;
      for (let i = 0; i < x.length; i++) {
        const t = i / sr;
        ph += (2 * Math.PI * (f1 + (f0 - f1) * Math.exp(-t * 14))) / sr;
        x[i] = Math.sin(ph) * Math.exp(-t * 8) + (r() * 2 - 1) * Math.exp(-t * 90) * 0.2;
      }
      drive(x, 1.3);
    }
    normalise(x, 0.95);
    return x;
  });
}

function impulse(): AudioBuffer {
  const sr = ctx!.sampleRate;
  const len = Math.floor(sr * 1.7);
  const b = ctx!.createBuffer(2, len, sr);
  for (let c = 0; c < 2; c++) {
    const d = b.getChannelData(c);
    let lp = 0;
    for (let i = 0; i < len; i++) {
      lp += 0.55 * (Math.random() * 2 - 1 - lp);
      d[i] = lp * Math.pow(1 - i / len, 2.8);
    }
  }
  return b;
}

// ───────────────────────── Воспроизведение ─────────────────────────

function route(node: AudioNode, pan: number, send: number) {
  if (!ctx || !mix) return;
  let out: AudioNode = node;
  if (pan && ctx.createStereoPanner) {
    const p = ctx.createStereoPanner();
    p.pan.value = pan;
    out = out.connect(p);
  }
  out.connect(mix);
  if (send > 0 && vsend) {
    const s = ctx.createGain();
    s.gain.value = send;
    out.connect(s).connect(vsend);
  }
}

function playBuf(buf: AudioBuffer, at: number, gain: number, off: number | null, pan: number, send: number, rate = 1) {
  if (!ctx) return;
  const src = ctx.createBufferSource();
  src.buffer = buf;
  src.playbackRate.value = rate;
  const g = ctx.createGain();
  g.gain.setValueAtTime(gain, at);
  let end = at + buf.duration / rate;
  if (off !== null && off < end) {
    g.gain.setValueAtTime(gain, off);
    g.gain.linearRampToValueAtTime(0.0001, off + 0.03);
    end = off + 0.05;
  }
  src.connect(g);
  route(g, pan, send);
  src.start(at);
  src.stop(end);
}

/** Ровная огибающая: нарастание, держится на уровне, спад после отпускания. */
function sustain(g: AudioParam, at: number, off: number, peak: number, attack: number, release: number): number {
  const hold = Math.max(off, at + attack);
  g.setValueAtTime(0.0001, at);
  g.linearRampToValueAtTime(peak, at + attack);
  g.setValueAtTime(peak, hold);
  g.setTargetAtTime(0.0001, hold, release / 3);
  return hold + release + 0.1;
}

const curves = new Map<number, Float32Array>();
function curve(k: number): Float32Array {
  let c = curves.get(k);
  if (!c) {
    c = new Float32Array(1024);
    for (let i = 0; i < 1024; i++) c[i] = Math.tanh(k * ((i / 1023) * 2 - 1)) / Math.tanh(k);
    curves.set(k, c);
  }
  return c;
}

function playOrgan(ev: Ev, at: number, off: number, gain: number, pan: number) {
  if (!ctx || !mix || !lfoGain) return;
  const amp = ctx.createGain();
  const stop = sustain(amp.gain, at, off, gain * 0.03, 0.012, 0.07);
  const PART = [
    [0.5, 0.8],
    [1, 1],
    [1.5, 0.5],
    [2, 0.7],
    [3, 0.35],
    [4, 0.25],
  ];
  for (const m of ev.midis) {
    for (const [r, g] of PART) {
      const o = ctx.createOscillator();
      o.type = 'sine';
      o.frequency.value = mtof(m) * r;
      lfoGain.connect(o.detune);
      const pg = ctx.createGain();
      pg.gain.value = g;
      o.connect(pg).connect(amp);
      o.start(at);
      o.stop(stop);
    }
  }
  route(amp, pan, BASE.organ.send);
}

function playStrings(ev: Ev, at: number, off: number, gain: number, pan: number) {
  if (!ctx || !mix) return;
  const amp = ctx.createGain();
  const lp = ctx.createBiquadFilter();
  lp.type = 'lowpass';
  lp.frequency.value = 2200;
  const stop = sustain(amp.gain, at, off, gain * 0.025, 0.22, 0.5);
  for (const m of ev.midis) {
    for (const c of [-8, 0, 8]) {
      const o = ctx.createOscillator();
      o.type = 'sawtooth';
      o.frequency.value = mtof(m);
      o.detune.value = c;
      o.connect(lp);
      o.start(at);
      o.stop(stop);
    }
  }
  lp.connect(amp);
  route(amp, pan, BASE.strings.send);
}

function playLead(ev: Ev, at: number, off: number, gain: number, pan: number, k: number) {
  if (!ctx || !mix) return;
  const amp = ctx.createGain();
  const stop = sustain(amp.gain, at, off, gain, 0.014, 0.07);
  const sh = ctx.createWaveShaper();
  sh.curve = curve(k || 6);
  const lp = ctx.createBiquadFilter();
  lp.type = 'lowpass';
  lp.frequency.value = 3800;
  sh.connect(lp).connect(amp);
  // Вибрато включается не сразу, как у живого исполнителя.
  const vib = ctx.createOscillator();
  vib.frequency.value = 5.6;
  const vg = ctx.createGain();
  vg.gain.setValueAtTime(0, at);
  vg.gain.setValueAtTime(0, at + 0.14);
  vg.gain.linearRampToValueAtTime(14, at + 0.4);
  vib.connect(vg);
  vib.start(at);
  vib.stop(stop);
  for (const m of ev.midis) {
    for (const c of [-6, 6]) {
      const o = ctx.createOscillator();
      o.type = 'sawtooth';
      o.frequency.value = mtof(m);
      o.detune.value = c;
      vg.connect(o.detune);
      o.connect(sh);
      o.start(at);
      o.stop(stop);
    }
  }
  route(amp, pan, BASE.lead.send);
}

function playChip(inst: Inst, ev: Ev, at: number, off: number, gain: number, pan: number) {
  if (!ctx || !mix) return;
  const amp = ctx.createGain();
  const stop = sustain(amp.gain, at, off, gain, 0.004, 0.03);
  for (const m of ev.midis) {
    const o = ctx.createOscillator();
    o.type = inst === 'chip' ? 'square' : 'triangle';
    o.frequency.value = mtof(m);
    o.connect(amp);
    o.start(at);
    o.stop(stop);
  }
  route(amp, pan, BASE[inst].send);
}

function playEv(L: Layer, ev: Ev, at: number, stepSec: number) {
  if (!ctx) return;
  const base = BASE[L.inst];
  const gain = base.g * (L.gain ?? 1) * ev.vel;
  const pan = L.pan ?? 0;
  const dur = ev.len * stepSec * 0.96;
  const off = at + dur;
  switch (L.inst) {
    case 'kick':
    case 'snare':
    case 'crash': {
      const v = gain * (0.93 + Math.random() * 0.14);
      playBuf(drumBuf(L.inst), at, v, null, pan, base.send);
      break;
    }
    case 'hat':
      playBuf(drumBuf(ev.ch === 'o' ? 'hat-open' : 'hat'), at, gain * (0.88 + Math.random() * 0.24), null, pan, base.send);
      break;
    case 'tom':
      playBuf(drumBuf(ev.ch === 'o' ? 'tom-lo' : 'tom-hi'), at, gain, null, pan, base.send);
      break;
    case 'dgtr': {
      const buf = dgtrBuf(ev, L.drive ?? 9);
      const cut = ev.mute ? Math.min(off, at + buf.duration) : off;
      if (L.double) {
        playBuf(buf, at, gain * 0.7, cut, -0.6, base.send, 1);
        playBuf(buf, at + 0.007, gain * 0.7, cut + 0.007, 0.6, base.send, 1.0016);
      } else {
        playBuf(buf, at, gain, cut, pan, base.send);
      }
      break;
    }
    case 'cgtr':
    case 'bass':
    case 'epiano':
    case 'bell': {
      // Аккорд разбирается «переборами»: ноты чуть сдвинуты, как струны под пальцем.
      ev.midis.forEach((m, i) => {
        const t = at + (L.inst === 'cgtr' || L.inst === 'epiano' ? i * 0.008 : 0);
        playBuf(noteBuf(L.inst, m), t, gain, off, pan, base.send);
      });
      break;
    }
    case 'organ':
      playOrgan(ev, at, off, L.gain ?? 1, pan);
      break;
    case 'strings':
      playStrings(ev, at, off, L.gain ?? 1, pan);
      break;
    case 'lead':
      playLead(ev, at, off, gain, pan, L.drive ?? 6);
      break;
    case 'chip':
    case 'tri':
      playChip(L.inst, ev, at, off, gain, pan);
      break;
  }
}

function schedule() {
  if (!ctx || !master || !cur) return;
  const on = (forced || soundOn()) && !paused;
  master.gain.setTargetAtTime(on ? cur.track.vol * volume : 0, ctx.currentTime, 0.2);
  const { step: STEP, spb, track } = cur;
  // Экран без своих партий играет как «между волнами».
  const lv = level >= 3 && !cur.scenes.has(level) ? 0 : level;
  while (nextAt < ctx.currentTime + 0.4) {
    const s = step % (spb * 8);
    const bar = Math.floor(s / spb);
    const p = s % spb;
    const at = nextAt + (p % 4 >= 2 ? STEP * track.swing : 0);
    // Победа и поражение: мотив из четырёх тактов один раз, дальше тишина.
    const done = lv >= 5 && step >= spb * 4;
    // При нулевой громкости ноты не строятся вовсе: звука нет, работы тоже.
    for (const pl of done || volume === 0 ? [] : cur.layers) {
      const L = pl.layer;
      if (L.at ? !L.at.includes(lv) : lv > 2 || lv < (L.from ?? 0) || lv > (L.to ?? 2)) continue;
      const evs = pl.bars[bar % pl.bars.length][p];
      if (evs) for (const ev of evs) playEv(L, ev, at, STEP);
    }
    nextAt += STEP;
    step++;
  }
}

/** Заранее посчитать звуки мелодии по кусочкам, чтобы первая нота не задерживала игру. */
function prewarm() {
  if (!ctx || !cur) return;
  const token = ++warmToken;
  const jobs: (() => void)[] = [];
  for (const pl of cur.layers) {
    const inst = pl.layer.inst;
    for (const row of pl.bars)
      for (const evs of row)
        for (const ev of evs ?? []) {
          if (inst === 'dgtr') jobs.push(() => dgtrBuf(ev, pl.layer.drive ?? 9));
          else if (inst === 'cgtr' || inst === 'bass' || inst === 'epiano' || inst === 'bell') for (const m of ev.midis) jobs.push(() => noteBuf(inst, m));
          else if (isDrum(inst)) jobs.push(() => drumBuf(inst === 'hat' ? 'hat' : inst === 'tom' ? 'tom-hi' : inst));
        }
  }
  const run = () => {
    if (token !== warmToken) return;
    for (let i = 0; i < 2 && jobs.length; i++) jobs.shift()!();
    if (jobs.length) setTimeout(run, 0);
  };
  setTimeout(run, 0);
}

function resetClock() {
  if (!ctx) return;
  nextAt = ctx.currentTime + 0.1;
  step = 0;
}

export const music2 = {
  start(opts: { force?: boolean } = {}) {
    if (typeof window === 'undefined') return;
    if (timer) {
      forced = !!opts.force;
      return;
    }
    try {
      ctx ??= new AudioContext();
      if (ctx.state === 'suspended') {
        void ctx.resume();
        // Страница открыта без нажатия: звук включится при первом нажатии.
        const c = ctx;
        window.addEventListener('pointerdown', () => void c.resume(), { once: true });
      }
      master = ctx.createGain();
      master.gain.value = 0;
      const comp = ctx.createDynamicsCompressor();
      comp.threshold.value = -16;
      comp.knee.value = 12;
      comp.ratio.value = 3.5;
      comp.attack.value = 0.005;
      comp.release.value = 0.2;
      mix = ctx.createGain();
      mix.connect(comp).connect(master).connect(ctx.destination);

      const verb = ctx.createConvolver();
      verb.buffer = impulse();
      vsend = ctx.createGain();
      const vout = ctx.createGain();
      vout.gain.value = 0.6;
      vsend.connect(verb).connect(vout).connect(mix);

      lfo = ctx.createOscillator();
      lfo.frequency.value = 5.8;
      lfoGain = ctx.createGain();
      lfoGain.gain.value = 7;
      lfo.connect(lfoGain);
      lfo.start();

      cur ??= parse(TRACKS_V2.find((t) => t.id === trackId) ?? TRACKS_V2[0]);
      resetClock();
      level = 0;
      paused = false;
      forced = !!opts.force;
      timer = window.setInterval(schedule, 200);
      prewarm();
    } catch {
      // Звука нет (устройство или запрет браузера): игра идёт без фона.
    }
  },
  setTrack(id: string) {
    const t = TRACKS_V2.find((x) => x.id === id);
    if (!t || (cur && cur.track === t)) return;
    trackId = t.id;
    cur = parse(t);
    if (timer) {
      resetClock();
      prewarm();
    }
  },
  setLevel(n: number) {
    // Победа и поражение начинаются с первого такта.
    if (n >= 5 && n !== level) resetClock();
    level = n;
  },
  /** Есть ли у выбранной мелодии своя партия для экрана `n` (3–6). */
  supports(n: number) {
    return !!cur?.scenes.has(n);
  },
  isRunning() {
    return !!timer;
  },
  pause(on: boolean) {
    paused = on;
  },
  /** Громкость фона от 0 (выключен) до 1. */
  setVolume(v: number) {
    volume = Math.min(1, Math.max(0, v));
    if (ctx && master && cur && (forced || soundOn()) && !paused) master.gain.setTargetAtTime(cur.track.vol * volume, ctx.currentTime, 0.05);
  },
  stop() {
    if (!timer) return;
    clearInterval(timer);
    timer = 0;
    warmToken++;
    const m = master;
    const l = lfo;
    master = null;
    mix = null;
    vsend = null;
    lfoGain = null;
    lfo = null;
    if (ctx && m) {
      m.gain.setTargetAtTime(0, ctx.currentTime, 0.4);
      setTimeout(() => {
        m.disconnect();
        try {
          l?.stop();
        } catch {
          // уже остановлен
        }
      }, 2000);
    }
  },
};
