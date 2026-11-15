//! Земли на полу комнаты и путь вредителей по клеткам (TASKS-WORK-DEFENCE.md
//! § 2, § 3.1).
//!
//! Пол — 16 × 10 клеток по 1000. Земли ставятся между волнами на клетку и
//! стоят до конца партии. Ширма не пропускает бегущих вредителей, поэтому путь
//! ищется по клеткам: вредитель идёт прямо, пока на прямой нет ширмы, иначе — в
//! соседнюю клетку, ближайшую к цели в обход. Обход считается раз в
//! `THINK_EVERY` шагов, а не каждый шаг.

use serde::{Deserialize, Serialize};

pub const CELL: i32 = 1000;
/// Размер обычной комнаты в клетках.
pub const BASE_COLS: u8 = 16;
pub const BASE_ROWS: u8 = 10;
/// Самая большая комната: от неё зависит и длина пути вредителей.
pub const ROOM_COLS_MAX: u8 = 40;
pub const ROOM_ROWS_MAX: u8 = 24;

/// Размер комнаты в клетках. Работа всегда в центре, поэтому оба числа чётные.
/// Обычная комната 16 × 10; настройка «Масштаб комнаты» ниже 100 % делает её больше.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Room {
    pub cols: u8,
    pub rows: u8,
    /// Хард: работа стоит внизу по центру, а не в центре комнаты.
    #[serde(default, skip_serializing_if = "is_false")]
    pub low: bool,
}

fn is_false(v: &bool) -> bool {
    !*v
}

/// Сколько тысячных клетки от нижней стены до середины работы в харде. Кратно клетке,
/// чтобы клетки под работой (`under_work`) считались так же, как в центре.
pub const LOW_MARGIN: i32 = 2000;

impl Default for Room {
    fn default() -> Self {
        Room { cols: BASE_COLS, rows: BASE_ROWS, low: false }
    }
}

impl Room {
    /// Комната для масштаба в процентах: 100 и больше, а также 0 — обычная;
    /// меньше 100 — во столько раз больше по каждой стороне.
    pub fn for_percent(percent: u16) -> Room {
        if percent == 0 || percent >= 100 {
            return Room::default();
        }
        let even = |base: u8, max: u8| -> u8 {
            let raw = i32::from(base) * 100 * 2 / i32::from(percent); // удвоено, чтобы округлять до чётного
            let v = ((raw + 2) / 4) * 2;
            v.clamp(i32::from(base), i32::from(max)) as u8
        };
        let cols = even(BASE_COLS, ROOM_COLS_MAX);
        Room { cols, rows: even(BASE_ROWS, ROOM_ROWS_MAX), low: false }
    }

    pub fn is_base(&self) -> bool {
        *self == Room::default()
    }

    /// Та же комната, но с работой внизу (хард).
    pub fn lowered(self) -> Room {
        Room { low: true, ..self }
    }

    pub fn w(&self) -> i32 {
        i32::from(self.cols) * CELL
    }

    pub fn h(&self) -> i32 {
        i32::from(self.rows) * CELL
    }

    /// Где стоит работа.
    pub fn cx(&self) -> i32 {
        self.w() / 2
    }

    pub fn cy(&self) -> i32 {
        if self.low { self.h() - LOW_MARGIN } else { self.h() / 2 }
    }

    pub fn contains_cell(&self, cx: i32, cy: i32) -> bool {
        (0..i32::from(self.cols)).contains(&cx) && (0..i32::from(self.rows)).contains(&cy)
    }
}
/// Сколько земель может стоять в комнате сразу.
pub const LANDS_MAX: usize = 12;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LandKind {
    /// Липкая лента: бегущие вредители на ней вдвое медленнее; моль летит над ней.
    Tape,
    /// Лампа: моль поблизости летит к ней, а не к работе, и бьёт её.
    Lamp,
    /// Сухая соль: сырость на ней теряет здоровье и не оставляет пятен рядом.
    Salt,
    /// Ширма: бегущие обходят её клетку; луч солнца через неё не проходит.
    Screen,
    // Открываются печатью за пройденные 10 волн (`locked`).
    /// Мышеловка: бьёт мышь, вставшую на клетку; три раза за партию.
    Mousetrap,
    /// Коврик: стоящая на нём карта получает +2 к броне и понемногу лечится.
    Rug,
}

pub const ALL: [LandKind; 6] =
    [LandKind::Tape, LandKind::Lamp, LandKind::Salt, LandKind::Screen, LandKind::Mousetrap, LandKind::Rug];

impl LandKind {
    pub fn locked(self) -> bool {
        matches!(self, LandKind::Mousetrap | LandKind::Rug)
    }
}

pub const LAMP_HP: i32 = 60;
/// Моль ближе этого к лампе летит к ней.
pub const LAMP_PULL: i32 = 2500;
pub const TRAP_USES: u8 = 3;
pub const TRAP_HIT: i32 = 60;
/// Шагов, пока сработавшая мышеловка снова готова.
pub const TRAP_RESET: u16 = 150;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Land {
    pub id: u32,
    pub kind: LandKind,
    pub cx: u8,
    pub cy: u8,
    /// Здоровье лампы; у остальных не считается.
    #[serde(default)]
    pub hp: i32,
    /// Сколько раз ещё сработает мышеловка.
    #[serde(default)]
    pub uses: u8,
    /// Шагов до готовности мышеловки.
    #[serde(default)]
    pub ready: u16,
}

impl Land {
    pub fn center(&self) -> (i32, i32) {
        center(i32::from(self.cx), i32::from(self.cy))
    }
}

pub fn center(cx: i32, cy: i32) -> (i32, i32) {
    (cx * CELL + CELL / 2, cy * CELL + CELL / 2)
}

pub fn cell_of(room: Room, x: i32, y: i32) -> (i32, i32) {
    ((x / CELL).clamp(0, i32::from(room.cols) - 1), (y / CELL).clamp(0, i32::from(room.rows) - 1))
}

/// Клетки под работой: туда земли не ставятся.
pub fn under_work(room: Room, cx: i32, cy: i32) -> bool {
    let (wx, wy) = (room.cx() / CELL, room.cy() / CELL);
    (wx - 1..=wx).contains(&cx) && (wy - 1..=wy).contains(&cy)
}

pub fn land_at(lands: &[Land], cx: i32, cy: i32) -> Option<&Land> {
    lands.iter().find(|l| i32::from(l.cx) == cx && i32::from(l.cy) == cy)
}

/// Можно ли поставить землю на клетку.
pub fn can_place(room: Room, lands: &[Land], cx: i32, cy: i32, lands_max: i32) -> bool {
    room.contains_cell(cx, cy)
        && !under_work(room, cx, cy)
        && land_at(lands, cx, cy).is_none()
        && (lands.len() as i32) < lands_max
}

fn screen(lands: &[Land], cx: i32, cy: i32) -> bool {
    land_at(lands, cx, cy).is_some_and(|l| l.kind == LandKind::Screen)
}

/// Есть ли ширма на прямой между точками. Проверка по точкам через 250:
/// клетка в 1000 не проскочит.
pub fn screen_between(room: Room, lands: &[Land], ax: i32, ay: i32, bx: i32, by: i32) -> bool {
    if !lands.iter().any(|l| l.kind == LandKind::Screen) {
        return false;
    }
    let d = crate::dist(ax, ay, bx, by);
    let n = (d / 250).max(1);
    (0..=n).any(|i| {
        let x = ax + (bx - ax) * i / n;
        let y = ay + (by - ay) * i / n;
        let (cx, cy) = cell_of(room, x, y);
        screen(lands, cx, cy)
    })
}

/// Куда идти бегущему вредителю к точке (tx, ty): прямо, если ширм на пути
/// нет; иначе в центр соседней клетки, с которой путь в обход короче. Если
/// обхода нет — прямо: вредитель не встаёт насовсем.
pub fn waypoint(room: Room, lands: &[Land], x: i32, y: i32, tx: i32, ty: i32) -> (i32, i32) {
    if !screen_between(room, lands, x, y, tx, ty) {
        return (tx, ty);
    }
    let cols = usize::from(room.cols);
    let rows = usize::from(room.rows);
    let mut far = vec![u16::MAX; cols * rows];
    let (gx, gy) = cell_of(room, tx, ty);
    let mut queue = std::collections::VecDeque::new();
    let at = |cx: i32, cy: i32| cy as usize * cols + cx as usize;
    far[at(gx, gy)] = 0;
    queue.push_back((gx, gy));
    while let Some((cx, cy)) = queue.pop_front() {
        let here = far[at(cx, cy)];
        for (nx, ny) in [(cx + 1, cy), (cx - 1, cy), (cx, cy + 1), (cx, cy - 1)] {
            if !room.contains_cell(nx, ny) || screen(lands, nx, ny) {
                continue;
            }
            if far[at(nx, ny)] == u16::MAX {
                far[at(nx, ny)] = here + 1;
                queue.push_back((nx, ny));
            }
        }
    }
    let (px, py) = cell_of(room, x, y);
    let best = [(px + 1, py), (px - 1, py), (px, py + 1), (px, py - 1)]
        .into_iter()
        .filter(|&(nx, ny)| room.contains_cell(nx, ny))
        .filter(|&(nx, ny)| far[at(nx, ny)] != u16::MAX)
        .min_by_key(|&(nx, ny)| (far[at(nx, ny)], nx, ny));
    best.map_or((tx, ty), |(nx, ny)| center(nx, ny))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wall() -> Vec<Land> {
        // Ширмы столбцом x = 3 от y = 2 до y = 7: прямой путь слева закрыт.
        (2..8)
            .map(|cy| Land { id: cy as u32, kind: LandKind::Screen, cx: 3, cy, hp: 0, uses: 0, ready: 0 })
            .collect()
    }

    #[test]
    fn straight_when_open() {
        assert_eq!(waypoint(Room::default(), &[], 500, 5000, 8000, 5000), (8000, 5000));
    }

    #[test]
    fn goes_round_a_screen() {
        let lands = wall();
        assert!(screen_between(Room::default(), &lands, 500, 5000, 8000, 5000));
        let (x, y) = waypoint(Room::default(), &lands, 2500, 5500, 8000, 5000);
        let (cx, _) = cell_of(Room::default(), x, y);
        assert_ne!(cx, 3, "в ширму не идёт");
        // Шагая по точкам обхода, вредитель обходит стену и выходит к цели.
        let (mut px, mut py) = (2500, 5500);
        for _ in 0..40 {
            let (wx, wy) = waypoint(Room::default(), &lands, px, py, 8000, 5000);
            (px, py) = (wx, wy);
            if (px, py) == (8000, 5000) {
                break;
            }
            let (cx, cy) = cell_of(Room::default(), px, py);
            assert!(!screen(&lands, cx, cy));
        }
        assert_eq!((px, py), (8000, 5000));
    }

    #[test]
    fn nothing_on_the_work() {
        assert!(!can_place(Room::default(), &[], 7, 4, 12));
        assert!(!can_place(Room::default(), &[], 8, 5, 12));
        assert!(can_place(Room::default(), &[], 6, 4, 12));
    }
}
