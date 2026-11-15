// Громкость музыки «Обороны работы»: одно значение на все экраны, где она играет
// (бой, итог волны, подготовка, страница прослушивания). Хранится в браузере.

import { music } from './music';
import { loadMusicVolume, saveMusicVolume } from './music-tracks';

/** Громкость в процентах, 0 — музыка выключена. */
export const musicVolume = $state({ value: 100 });

let loaded = false;

/** Прочитать сохранённую громкость и применить её; вызывается при показе ползунка и при входе в игру. */
export function initMusicVolume() {
  if (loaded || typeof window === 'undefined') return;
  loaded = true;
  musicVolume.value = loadMusicVolume();
  music.setVolume(musicVolume.value / 100);
}

export function setMusicVolume(n: number) {
  loaded = true;
  musicVolume.value = n;
  music.setVolume(n / 100);
  saveMusicVolume(n);
}
