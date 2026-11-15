// Список мелодий «Обороны работы» для выбора и память выбора. Сами мелодии — партии
// строками в `music-tracks-v2.ts`, исполнитель — `music2.ts`. Все мелодии оригинальные:
// от жанров взяты только настроение, темп и устройство.

import { TRACKS_V2, type TrackId2 } from './music-tracks-v2';

export type TrackId = TrackId2;

export const DEFAULT_TRACK: TrackId = 'electrorock';

/** Все мелодии для выбора. */
export const ALL_TRACKS: { id: TrackId; nameKey: string; bpm: number }[] = TRACKS_V2;

/** Есть ли у мелодии свои партии для экранов игры (итог волны, подготовка, победа, поражение). */
export const hasScenes = (id: string) => !!TRACKS_V2.find((t) => t.id === id)?.layers.some((l) => l.at);

const KEY = 'gotiga_defence_music';

export function loadTrackId(): TrackId {
  try {
    const v = localStorage.getItem(KEY);
    return ALL_TRACKS.find((t) => t.id === v)?.id ?? DEFAULT_TRACK;
  } catch {
    return DEFAULT_TRACK;
  }
}

export function saveTrackId(id: TrackId) {
  try {
    localStorage.setItem(KEY, id);
  } catch {
    // Выбор живёт до перезагрузки.
  }
}

const VOL_KEY = 'gotiga_defence_music_vol';

/** Громкость музыки в процентах, 0 — выключена. */
export function loadMusicVolume(): number {
  try {
    const v = localStorage.getItem(VOL_KEY);
    const n = v === null ? 100 : Number(v);
    return Number.isFinite(n) ? Math.min(100, Math.max(0, Math.round(n))) : 100;
  } catch {
    return 100;
  }
}

export function saveMusicVolume(n: number) {
  try {
    localStorage.setItem(VOL_KEY, String(n));
  } catch {
    // Выбор живёт до перезагрузки.
  }
}
