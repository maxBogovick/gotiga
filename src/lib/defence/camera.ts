// Камера «Обороны работы»: приближение к управляемой карте. Только картинка:
// правила боя и переигровка не знают, где стоит камера.

export type CamMode = 'far' | 'mid' | 'near';

/** Во сколько раз приближено поле в бою: «Вся комната» 1, «Средне» 1,15, «Близко» 1,4. */
export const CAM_ZOOMS: Record<CamMode, number> = { far: 1, mid: 1.15, near: 1.4 };

/** Порядок переключения кнопкой. */
export const CAM_ORDER: CamMode[] = ['far', 'mid', 'near'];

// Новый ключ: прежний мог хранить «Близко», выбранное по умолчанию, а не игроком.
const KEY = 'gotiga_defence_cam2';

export function loadCamMode(): CamMode {
  try {
    const v = localStorage.getItem(KEY);
    return v === 'near' || v === 'mid' ? v : 'far';
  } catch {
    return 'far';
  }
}

export function saveCamMode(m: CamMode) {
  try {
    localStorage.setItem(KEY, m);
  } catch {
    // Выбор живёт до перезагрузки.
  }
}
