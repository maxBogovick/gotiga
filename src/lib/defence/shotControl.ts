// Управление выстрелом в «Обороне работы»: «Сам» — игрок целится мышью,
// «Автоматически» — страница сама ставит прицел на ближайшего к карте вредителя.
// Правил боя это не меняет: движок получает ту же точку прицела, что дала бы мышь,
// и переигровка волны на сервере идёт по записанному вводу.

export type ShotControl = 'self' | 'auto';

const KEY = 'gotiga_defence_shot';

/** Без сохранённого выбора: на сенсорном экране мыши нет, поэтому «Автоматически». */
function fallback(): ShotControl {
  try {
    return typeof matchMedia === 'function' && matchMedia('(pointer: coarse)').matches ? 'auto' : 'self';
  } catch {
    return 'self';
  }
}

export function loadShotControl(): ShotControl {
  try {
    const v = localStorage.getItem(KEY);
    return v === 'auto' || v === 'self' ? v : fallback();
  } catch {
    return 'self';
  }
}

export function saveShotControl(c: ShotControl) {
  try {
    localStorage.setItem(KEY, c);
  } catch {
    // Выбор живёт до перезагрузки.
  }
}

type Point = { x: number; y: number };
type PestLike = Point & { hp: number; kind: string };
type GameLike = { control: number; squad: (Point & { fallen?: boolean })[]; pests: PestLike[] };

/** Куда целиться при «Автоматически»: ближайший к управляемой карте живой вредитель.
 *  Лучи целью не бывают (как в движке); босс у окна — только когда других целей нет.
 *  `burning` — работа в огне и расстояние, с которого карта тушит: карта в этом круге
 *  целится в работу, потому что движок тушит только с прицелом на работе. */
export function autoTarget(g: GameLike | null | undefined, burning?: Point & { reach: number }): Point | null {
  const f = g?.squad[g.control];
  if (!g || !f || f.fallen) return null;
  if (burning && Math.hypot(f.x - burning.x, f.y - burning.y) <= burning.reach) return { x: burning.x, y: burning.y };
  let best: PestLike | null = null;
  let bestD = Infinity;
  let boss: PestLike | null = null;
  for (const p of g.pests) {
    if (p.hp <= 0 || p.kind === 'sunbeam' || p.kind === 'fireBeam') continue;
    if (p.kind === 'sunBoss') {
      boss = p;
      continue;
    }
    const d = (p.x - f.x) ** 2 + (p.y - f.y) ** 2;
    if (d < bestD) {
      bestD = d;
      best = p;
    }
  }
  const hit = best ?? boss;
  return hit ? { x: hit.x, y: hit.y } : null;
}
