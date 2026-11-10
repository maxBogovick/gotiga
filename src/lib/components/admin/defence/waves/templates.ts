// Готовые шаблоны редактора волн: целые волны, одиночные группы и преобразования
// открытой волны. Секунды здесь — для чтения; в группах они уже переведены в шаги.
import type { Group, PestKind, Side } from '$lib/defence/types';
import type { TranslationKey } from '$lib/i18n';
import { MAX_AT, MAX_COUNT, MAX_SPEED, MIN_SPEED, STEPS } from './model.svelte';

const g = (at: number, kind: PestKind, count: number, side: Side, speed = 100): Group => ({ at: Math.round(at * STEPS), kind, count, side, speed });

export type WaveTemplate = { id: string; name: TranslationKey; groups: Group[] };
export type GroupTemplate = { id: string; name?: TranslationKey; group: Group };
export type Transform = { id: string; name: TranslationKey; apply: (groups: Group[]) => Group[] };

export const WAVE_TEMPLATES: WaveTemplate[] = [
  { id: 'warmup', name: 'adminWaveTplWarmup', groups: [g(0, 'mouse', 3, 'left'), g(6, 'mouse', 3, 'right')] },
  { id: 'stream', name: 'adminWaveTplStream', groups: [g(0, 'mouse', 12, 'left'), g(8, 'mouse', 12, 'left'), g(16, 'mouse', 12, 'left')] },
  { id: 'pincers', name: 'adminWaveTplPincers', groups: [g(0, 'mouse', 6, 'left'), g(0, 'mouse', 6, 'right'), g(10, 'mouse', 6, 'left'), g(10, 'mouse', 6, 'right')] },
  { id: 'surround', name: 'adminWaveTplSurround', groups: [g(0, 'mouse', 4, 'top'), g(0, 'mouse', 4, 'right'), g(0, 'mouse', 4, 'bottom'), g(0, 'mouse', 4, 'left')] },
  {
    id: 'circle',
    name: 'adminWaveTplCircle',
    groups: (['top', 'right', 'bottom', 'left', 'top', 'right', 'bottom', 'left'] as Side[]).map((side, i) => g(i * 4, 'mouse', 4, side)),
  },
  { id: 'moths', name: 'adminWaveTplMoths', groups: [g(0, 'moth', 6, 'top'), g(5, 'moth', 6, 'right'), g(10, 'moth', 6, 'bottom'), g(15, 'moth', 6, 'left')] },
  { id: 'decoy', name: 'adminWaveTplDecoy', groups: [g(0, 'mouse', 8, 'left'), g(2, 'moth', 5, 'top'), g(8, 'mouse', 8, 'right'), g(10, 'moth', 5, 'bottom')] },
  { id: 'damp', name: 'adminWaveTplDamp', groups: [g(0, 'damp', 3, 'left'), g(4, 'mouse', 5, 'bottom'), g(8, 'damp', 3, 'right'), g(16, 'damp', 4, 'top')] },
  { id: 'beams', name: 'adminWaveTplBeams', groups: [g(0, 'sunbeam', 1, 'left'), g(3, 'mouse', 4, 'bottom'), g(6, 'sunbeam', 1, 'right'), g(12, 'sunbeam', 2, 'top'), g(18, 'sunbeam', 2, 'bottom')] },
  { id: 'fast', name: 'adminWaveTplFast', groups: [g(0, 'mouse', 5, 'left', 160), g(3, 'mouse', 5, 'right', 160), g(6, 'mouse', 5, 'top', 160), g(9, 'moth', 4, 'bottom', 150)] },
  { id: 'slow', name: 'adminWaveTplSlow', groups: [g(0, 'mouse', 10, 'left', 60), g(0, 'mouse', 10, 'right', 60), g(10, 'damp', 4, 'bottom', 70)] },
  { id: 'cat', name: 'adminWaveTplCat', groups: [g(0, 'mouse', 6, 'left'), g(0, 'mouse', 6, 'right'), g(8, 'cat', 1, 'top'), g(12, 'mouse', 6, 'bottom')] },
  {
    id: 'ramp',
    name: 'adminWaveTplRamp',
    groups: [2, 3, 4, 5, 6, 7].map((n, i) => g(i * 5, 'mouse', n, i % 2 ? 'right' : 'left')),
  },
  { id: 'surge', name: 'adminWaveTplSurge', groups: [g(0, 'mouse', 2, 'left'), g(15, 'mouse', 2, 'right'), g(30, 'mouse', 14, 'left'), g(30, 'mouse', 14, 'right', 120), g(36, 'moth', 6, 'top')] },
  { id: 'all', name: 'adminWaveTplAll', groups: [g(0, 'mouse', 5, 'left'), g(4, 'moth', 4, 'top'), g(8, 'damp', 3, 'right'), g(12, 'sunbeam', 2, 'bottom'), g(16, 'cat', 1, 'left')] },
];

export const GROUP_TEMPLATES: GroupTemplate[] = [
  { id: 'pair', name: 'adminWaveTplPair', group: g(0, 'mouse', 2, 'left') },
  { id: 'pack', name: 'adminWaveTplPack', group: g(0, 'mouse', 8, 'left') },
  { id: 'fastMice', name: 'adminWaveTplFastMice', group: g(0, 'mouse', 5, 'left', 160) },
  { id: 'slowMice', name: 'adminWaveTplSlowMice', group: g(0, 'mouse', 6, 'left', 60) },
  { id: 'flock', name: 'adminWaveTplFlock', group: g(0, 'moth', 5, 'top') },
  { id: 'fastMoths', name: 'adminWaveTplFastMoths', group: g(0, 'moth', 4, 'top', 160) },
  { id: 'damp', group: g(0, 'damp', 3, 'right') },
  { id: 'beam', group: g(0, 'sunbeam', 2, 'bottom') },
  { id: 'cat', group: g(0, 'cat', 1, 'top') },
];

const SWAP_H: Record<Side, Side> = { left: 'right', right: 'left', top: 'top', bottom: 'bottom' };
const SWAP_V: Record<Side, Side> = { top: 'bottom', bottom: 'top', left: 'left', right: 'right' };
const TURN: Record<Side, Side> = { top: 'right', right: 'bottom', bottom: 'left', left: 'top' };
const fit = (n: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, Math.round(n)));
const map = (f: (x: Group) => Partial<Group>) => (groups: Group[]) => groups.map((x) => ({ ...x, ...f(x) }));

export const TRANSFORMS: Transform[] = [
  { id: 'mirrorH', name: 'adminWaveTrMirrorH', apply: map((x) => ({ side: SWAP_H[x.side] })) },
  { id: 'mirrorV', name: 'adminWaveTrMirrorV', apply: map((x) => ({ side: SWAP_V[x.side] })) },
  { id: 'rotate', name: 'adminWaveTrRotate', apply: map((x) => ({ side: TURN[x.side] })) },
  { id: 'faster', name: 'adminWaveTrFaster', apply: map((x) => ({ speed: fit(x.speed * 1.2, MIN_SPEED, MAX_SPEED) })) },
  { id: 'slower', name: 'adminWaveTrSlower', apply: map((x) => ({ speed: fit(x.speed / 1.2, MIN_SPEED, MAX_SPEED) })) },
  { id: 'stretch', name: 'adminWaveTrStretch', apply: map((x) => ({ at: fit(x.at * 1.5, 0, MAX_AT) })) },
  { id: 'compress', name: 'adminWaveTrCompress', apply: map((x) => ({ at: fit(x.at / 1.5, 0, MAX_AT) })) },
  { id: 'more', name: 'adminWaveTrMore', apply: map((x) => ({ count: fit(Math.max(x.count + 1, x.count * 1.25), 1, MAX_COUNT) })) },
  { id: 'fewer', name: 'adminWaveTrFewer', apply: map((x) => ({ count: fit(Math.min(x.count - 1, x.count * 0.75), 1, MAX_COUNT) })) },
  {
    id: 'toStart',
    name: 'adminWaveTrToStart',
    apply: (groups) => {
      const first = Math.min(...groups.map((x) => x.at));
      return groups.map((x) => ({ ...x, at: x.at - first }));
    },
  },
];

