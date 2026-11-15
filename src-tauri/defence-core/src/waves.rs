//! Волны по умолчанию: десять, 5-я и 10-я с котом. Автор задаёт свои в админке
//! (TASKS-WORK-DEFENCE.md § 3.4), и сервер присылает их в настройке партии
//! (`Setup::waves`); эти — пока своих нет.

use serde::{Deserialize, Serialize};

use crate::{PestKind, Side};

/// Группа вредителей: выходит с одной стороны, по одному раз в `GAP` шагов.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Group {
    /// Шаг волны, на котором выходит первый.
    pub at: u32,
    pub kind: PestKind,
    pub count: u8,
    pub side: Side,
    /// Скорость вредителей группы, проценты от обычной.
    #[serde(default = "full")]
    pub speed: u16,
}

/// Обычная скорость группы, проценты.
pub const FULL: u16 = 100;

pub fn full() -> u16 {
    FULL
}

/// Шагов между вредителями одной группы.
pub const GAP: u32 = 8;

const fn g(at: u32, kind: PestKind, count: u8, side: Side) -> Group {
    Group { at, kind, count, side, speed: FULL }
}

use PestKind::{Alpha, Cat, Damp, Moth, Mouse, Queen, Sunbeam, Thief};
use Side::{Bottom, Left, Right, Top};

const WAVE_1: &[Group] = &[
    g(0, Mouse, 3, Left),
    g(240, Mouse, 3, Right),
    g(450, Moth, 2, Top),
    g(700, Mouse, 4, Bottom),
    g(900, Moth, 2, Bottom),
];

const WAVE_2: &[Group] = &[
    g(0, Moth, 3, Top),
    g(150, Mouse, 4, Left),
    g(400, Damp, 2, Right),
    g(600, Mouse, 5, Bottom),
    g(750, Thief, 2, Left),
    g(900, Moth, 4, Left),
    g(1100, Mouse, 4, Top),
];

const WAVE_3: &[Group] = &[
    g(0, Mouse, 6, Left),
    g(120, Moth, 4, Bottom),
    g(300, Sunbeam, 1, Right),
    g(420, Mouse, 6, Right),
    g(500, Alpha, 1, Left),
    g(650, Damp, 3, Top),
    g(800, Thief, 2, Top),
    g(900, Moth, 5, Right),
    g(1250, Mouse, 6, Left),
];

const WAVE_4: &[Group] = &[
    g(0, Moth, 6, Top),
    g(100, Mouse, 8, Bottom),
    g(300, Queen, 1, Top),
    g(400, Damp, 3, Left),
    g(550, Mouse, 8, Right),
    g(850, Moth, 6, Bottom),
    g(1000, Sunbeam, 1, Top),
    g(1100, Thief, 2, Left),
    g(1300, Moth, 8, Right),
];

/// Пятая — с главным врагом, котом.
const WAVE_5: &[Group] = &[
    g(0, Mouse, 5, Left),
    g(90, Cat, 1, Top),
    g(300, Mouse, 5, Right),
    g(500, Moth, 5, Bottom),
    g(800, Damp, 3, Left),
    g(1100, Moth, 6, Right),
];

const WAVE_6: &[Group] = &[
    g(0, Damp, 4, Bottom),
    g(150, Mouse, 8, Left),
    g(300, Sunbeam, 1, Left),
    g(500, Moth, 7, Top),
    g(600, Alpha, 1, Right),
    g(800, Mouse, 8, Right),
    g(1000, Sunbeam, 1, Bottom),
    g(1100, Queen, 1, Bottom),
    g(1200, Damp, 4, Top),
    g(1400, Moth, 7, Left),
];

const WAVE_7: &[Group] = &[
    g(0, Mouse, 10, Top),
    g(100, Moth, 8, Left),
    g(300, Thief, 3, Right),
    g(400, Damp, 5, Right),
    g(600, Mouse, 10, Bottom),
    g(800, Sunbeam, 2, Right),
    g(1100, Moth, 8, Bottom),
    g(1350, Mouse, 10, Left),
];

const WAVE_8: &[Group] = &[
    g(0, Moth, 10, Right),
    g(150, Damp, 5, Left),
    g(350, Mouse, 12, Top),
    g(450, Alpha, 1, Left),
    g(500, Sunbeam, 1, Bottom),
    g(700, Moth, 10, Left),
    g(800, Queen, 1, Top),
    g(900, Damp, 5, Bottom),
    g(1150, Sunbeam, 1, Top),
    g(1400, Mouse, 12, Right),
];

const WAVE_9: &[Group] = &[
    g(0, Mouse, 12, Left),
    g(60, Mouse, 12, Right),
    g(200, Alpha, 2, Top),
    g(300, Sunbeam, 2, Top),
    g(450, Moth, 12, Bottom),
    g(700, Damp, 6, Top),
    g(900, Thief, 3, Left),
    g(950, Moth, 12, Left),
    g(1200, Sunbeam, 1, Right),
    g(1450, Mouse, 14, Bottom),
];

/// Десятая — снова с котом, и котов два.
const WAVE_10: &[Group] = &[
    g(0, Mouse, 10, Left),
    g(90, Cat, 1, Top),
    g(300, Moth, 10, Right),
    g(400, Queen, 1, Left),
    g(500, Damp, 5, Bottom),
    g(700, Sunbeam, 1, Left),
    g(900, Cat, 1, Bottom),
    g(1100, Mouse, 12, Right),
    g(1300, Moth, 12, Top),
];

const WAVES: &[&[Group]] = &[WAVE_1, WAVE_2, WAVE_3, WAVE_4, WAVE_5, WAVE_6, WAVE_7, WAVE_8, WAVE_9, WAVE_10];

/// Волны по умолчанию: пока автор не задал своих (§ 3.4).
pub fn built_in() -> Vec<Vec<Group>> {
    WAVES.iter().map(|w| w.iter().map(|g| crowd(*g)).collect()).collect()
}

/// Мышей в готовых волнах в два с половиной раза больше: поле всегда занято,
/// а каждая гибнет с одного-двух ударов. Мышь идёт на карту, а не на работу,
/// поэтому толпа мышей давит игрока, но не работу. Моли идут прямо к работе:
/// их прибавлено вдвое меньше (в полтора раза), иначе работа гибнет за секунды.
const MOUSE_CROWD_PERCENT: u32 = 250;
const MOTH_CROWD_PERCENT: u32 = 150;

fn crowd(g: Group) -> Group {
    let percent = match g.kind {
        Mouse => MOUSE_CROWD_PERCENT,
        Moth => MOTH_CROWD_PERCENT,
        _ => return g,
    };
    Group { count: (g.count as u32 * percent / 100).clamp(1, 60) as u8, ..g }
}

/// Хард: размер каждой группы в `percent` процентах от расписания (по умолчанию 100).
pub fn harder(groups: &[Group], percent: i32) -> Vec<Group> {
    let percent = percent.clamp(1, 1000) as u32;
    groups.iter().map(|gr| Group { count: (gr.count as u32 * percent / 100).clamp(1, 60) as u8, ..*gr }).collect()
}

// ── Хард ────────────────────────────────────────────────────────────────

/// Последние шаги волны харда, когда новые группы уже не выходят: успеть дойти.
const HARD_TAIL: i32 = 150;

/// Длина волны харда в шагах: первая — `wave_len`, каждая следующая длиннее на
/// `wave_len_step`, но не длиннее `wave_len_max`.
pub fn hard_wave_len(b: &crate::balance::HardBalance, wave: u8) -> u32 {
    let first = b.wave_len.max(1);
    let len = first + b.wave_len_step.max(0) * i32::from(wave);
    len.min(b.wave_len_max.max(first)).max(1) as u32
}

/// Волны харда: группы выходят одна за другой через `group_gap` шагов до конца
/// волны. Вид вредителей по порядку: к новым волнам добавляются новые виды.
/// Места выхода здесь не заданы — их выбирает движок при начале волны.
pub fn hard_plan(b: &crate::balance::HardBalance) -> Vec<Vec<Group>> {
    (0..b.waves.clamp(1, 60) as u8).map(|n| hard_wave(b, n)).collect()
}

/// Виды вредителей, которые выходят в этой волне харда.
fn hard_kinds(n: u8) -> Vec<PestKind> {
    let mut kinds = vec![Mouse, Moth, Mouse];
    for (from, kind) in [(1, Damp), (2, Thief), (3, Sunbeam), (4, Alpha), (6, Queen), (7, Cat)] {
        if n >= from {
            kinds.push(kind);
        }
    }
    kinds
}

fn hard_wave(b: &crate::balance::HardBalance, n: u8) -> Vec<Group> {
    let len = hard_wave_len(b, n) as i32;
    let gap = (b.group_gap - b.group_gap_cut * i32::from(n)).max(b.group_gap_min).max(1);
    let size = (b.group_size * (100 + b.group_growth * i32::from(n)) / 100).max(1);
    let kinds = hard_kinds(n);
    let step = i32::from(n) / 6;
    let mut out = Vec::new();
    let (mut at, mut k) = (0, 0usize);
    while at < (len - HARD_TAIL).max(1) {
        let kind = kinds[(k + usize::from(n)) % kinds.len()];
        let count = match kind {
            Mouse => size,
            Moth => size * 3 / 4,
            Damp => size / 2,
            Thief => size / 4,
            Sunbeam => 1 + step,
            Alpha => 1 + step,
            Queen => 1,
            _ => 1 + step,
        };
        out.push(Group { at: at as u32, kind, count: count.clamp(1, 60) as u8, side: Top, speed: FULL });
        at += gap;
        k += 1;
    }
    out
}

/// Продолжить волны до `total`: каждая следующая — копия волны из `base` по
/// кругу, в которой вредителей на `step` процентов больше за каждую волну сверх
/// `base` (кот остаётся в каждой пятой, потому что идёт по кругу). Это
/// бесконечные волны: они кончаются на `total`-й.
pub fn endless(base: &[Vec<Group>], total: usize, step: i32) -> Vec<Vec<Group>> {
    let mut out = base.to_vec();
    if base.is_empty() {
        return out;
    }
    for n in base.len()..total {
        let grown = 100 + step.max(0) * (n - base.len() + 1) as i32;
        let wave = &base[n % base.len()];
        out.push(wave.iter().map(|gr| Group { count: (i32::from(gr.count) * grown / 100).clamp(1, 60) as u8, ..*gr }).collect());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ten_waves_cats_in_fifth_and_tenth() {
        let w = built_in();
        assert_eq!(w.len(), 10);
        for (n, wave) in w.iter().enumerate() {
            let cat = wave.iter().any(|g| g.kind == Cat);
            assert_eq!(cat, n == 4 || n == 9, "волна {}", n + 1);
        }
    }

    #[test]
    fn groups_in_time_order() {
        for wave in built_in() {
            assert!(wave.windows(2).all(|w| w[0].at <= w[1].at));
        }
    }

    #[test]
    fn endless_goes_on_with_more_pests_and_cats_every_fifth() {
        let w = endless(&built_in(), 30, 6);
        assert_eq!(w.len(), 30);
        let n = |g: &[Group]| g.iter().map(|x| x.count as u32).sum::<u32>();
        assert!(n(&w[29]) > n(&w[9]));
        assert!(n(&w[19]) > n(&w[9]));
        for (i, wave) in w.iter().enumerate() {
            assert_eq!(wave.iter().any(|g| g.kind == Cat), i % 5 == 4, "волна {}", i + 1);
        }
    }

    #[test]
    fn hard_plan_is_a_timed_flow_with_growing_waves() {
        let b = crate::balance::HardBalance::default();
        let plan = hard_plan(&b);
        assert_eq!(plan.len(), b.waves as usize);
        let n = |g: &[Group]| g.iter().map(|x| x.count as u32).sum::<u32>();
        assert!(n(&plan[11]) > n(&plan[0]) * 4, "поздняя волна должна быть в разы гуще");
        for (i, wave) in plan.iter().enumerate() {
            assert!(wave.windows(2).all(|w| w[0].at <= w[1].at), "волна {i}");
            let len = hard_wave_len(&b, i as u8);
            assert!(wave.iter().all(|g| g.at < len), "волна {i}: группа выходит после конца волны");
        }
        assert!(hard_wave_len(&b, 0) < hard_wave_len(&b, 11));
        assert!(hard_wave_len(&b, 40) <= b.wave_len_max as u32);
    }

    #[test]
    fn harder_has_more() {
        let w = built_in();
        let n = |g: &[Group]| g.iter().map(|x| x.count as u32).sum::<u32>();
        assert!(n(&harder(&w[0], 150)) > n(&w[0]));
    }
}
