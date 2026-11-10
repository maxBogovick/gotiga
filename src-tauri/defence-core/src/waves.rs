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
pub const GAP: u32 = 12;

const fn g(at: u32, kind: PestKind, count: u8, side: Side) -> Group {
    Group { at, kind, count, side, speed: FULL }
}

use PestKind::{Cat, Damp, Moth, Mouse, Sunbeam};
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
    g(900, Moth, 4, Left),
    g(1100, Mouse, 4, Top),
];

const WAVE_3: &[Group] = &[
    g(0, Mouse, 6, Left),
    g(120, Moth, 4, Bottom),
    g(300, Sunbeam, 1, Right),
    g(420, Mouse, 6, Right),
    g(650, Damp, 3, Top),
    g(900, Moth, 5, Right),
    g(1250, Mouse, 6, Left),
];

const WAVE_4: &[Group] = &[
    g(0, Moth, 6, Top),
    g(100, Mouse, 8, Bottom),
    g(400, Damp, 3, Left),
    g(550, Mouse, 8, Right),
    g(850, Moth, 6, Bottom),
    g(1000, Sunbeam, 1, Top),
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
    g(800, Mouse, 8, Right),
    g(1000, Sunbeam, 1, Bottom),
    g(1200, Damp, 4, Top),
    g(1400, Moth, 7, Left),
];

const WAVE_7: &[Group] = &[
    g(0, Mouse, 10, Top),
    g(100, Moth, 8, Left),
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
    g(500, Sunbeam, 1, Bottom),
    g(700, Moth, 10, Left),
    g(900, Damp, 5, Bottom),
    g(1150, Sunbeam, 1, Top),
    g(1400, Mouse, 12, Right),
];

const WAVE_9: &[Group] = &[
    g(0, Mouse, 12, Left),
    g(60, Mouse, 12, Right),
    g(300, Sunbeam, 2, Top),
    g(450, Moth, 12, Bottom),
    g(700, Damp, 6, Top),
    g(950, Moth, 12, Left),
    g(1200, Sunbeam, 1, Right),
    g(1450, Mouse, 14, Bottom),
];

/// Десятая — снова с котом, и котов два.
const WAVE_10: &[Group] = &[
    g(0, Mouse, 10, Left),
    g(90, Cat, 1, Top),
    g(300, Moth, 10, Right),
    g(500, Damp, 5, Bottom),
    g(700, Sunbeam, 1, Left),
    g(900, Cat, 1, Bottom),
    g(1100, Mouse, 12, Right),
    g(1300, Moth, 12, Top),
];

const WAVES: &[&[Group]] = &[WAVE_1, WAVE_2, WAVE_3, WAVE_4, WAVE_5, WAVE_6, WAVE_7, WAVE_8, WAVE_9, WAVE_10];

/// Волны по умолчанию: пока автор не задал своих (§ 3.4).
pub fn built_in() -> Vec<Vec<Group>> {
    WAVES.iter().map(|w| w.to_vec()).collect()
}

/// На ступени «Тяжёлый» в каждой группе больше вредителей: `percent` — их доля
/// от обычного числа (по умолчанию 150).
pub fn harder(groups: &[Group], percent: i32) -> Vec<Group> {
    let percent = percent.clamp(1, 1000) as u32;
    groups.iter().map(|gr| Group { count: (gr.count as u32 * percent / 100).clamp(1, 60) as u8, ..*gr }).collect()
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
    fn harder_has_more() {
        let w = built_in();
        let n = |g: &[Group]| g.iter().map(|x| x.count as u32).sum::<u32>();
        assert!(n(&harder(&w[0], 150)) > n(&w[0]));
    }
}
