//! Дерево улучшений карты и уровень обороны (TASKS-WORK-DEFENCE.md § 2).
//!
//! У каждой карты три ветки по четыре ступени. Черновик собирает [`draft`] из
//! способностей карты; автор правит его в админке, и сервер присылает в
//! настройке партии уже утверждённое дерево. Уровень обороны (навсегда, до
//! [`LEVEL_MAX`]) открывает ступени; в каждой партии игрок заново выбирает, что
//! из открытого взять: после каждой волны у каждой карты одно очко дерева.

use serde::{Deserialize, Serialize};

use crate::card::CardStats;
use crate::Action;

pub const LEVEL_MAX: u8 = 10;
pub const BRANCHES: usize = 3;
pub const STEPS: usize = 4;
/// С какого уровня обороны открыта ступень `k` (с нуля) каждой ветки.
pub const STEP_LEVEL: [u8; STEPS] = [1, 2, 4, 7];
/// Сколько раз за партию карта может взять общее усиление за очко.
pub const BOOST_MAX: u8 = 5;
/// Общее усиление: столько процентов здоровья и удара за раз.
pub const BOOST_PERCENT: i32 = 3;

/// Одна ступень. Список закрыт: новая ступень — новый вид здесь и ветка в
/// `apply`, а не поле с произвольным действием.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "kind", content = "slot")]
pub enum Upgrade {
    /// +2 к урону обычного удара и способностей.
    Hit,
    /// +12 к здоровью.
    Health,
    /// +2 к броне (в числах режима).
    Armor,
    /// +400 к радиусу обычного удара.
    Reach,
    /// +15 к скорости.
    Speed,
    /// Стоящая карта получает ещё +2 к броне.
    StillGuard,
    /// Способность на клавише `slot` готова на 15 % раньше.
    Faster(u8),
    /// Способность на клавише `slot` на 30 % сильнее.
    Stronger(u8),
    /// Эффект способности (дерево версии 2).
    Fx(Fx),
    /// Весь отряд сильнее бьёт вредителей, опасных материалу работы
    /// (дерево версии 2, `team.rs`).
    Vs,
}

pub type Tree = [[Upgrade; STEPS]; BRANCHES];

/// Два варианта четвёртой ступени каждой ветки (дерево версии 2): игрок берёт
/// один. У дерева версии 1 их нет, четвёртая ступень там одна.
pub type Finishes = [[Upgrade; 2]; BRANCHES];

/// Эффект способности: ступень 3 ветки меняет поведение, ступень 4 даёт на
/// выбор один из двух. Список закрыт: новый эффект — новый вид здесь и ветка в
/// `act` (`lib.rs`), а не поле с произвольным действием.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Fx {
    // Ступень 3: по одному на способность.
    /// Выстрел пробивает ещё одного вредителя.
    ShotPierce,
    /// Удар по площади отбрасывает вредителей.
    AreaKnock,
    /// Бросок замедляет вредителей там, куда упал.
    ThrowSlow,
    /// Щит возвращает часть поглощённого урона тому, кто бил.
    ShieldReflect,
    /// Лечение сильнее для карт с низким здоровьем.
    HealLow,
    /// Замедленные вредители получают больше урона.
    SlowBrittle,
    /// Рывок бьёт и там, откуда карта ушла.
    DashTwice,
    // Ступень 4: по два на способность.
    /// Выстрел пробивает ещё двух.
    ShotRicochet,
    /// Выстрел тяжелее, но способность готова позже.
    ShotHeavy,
    /// Удар по площади шире.
    AreaWide,
    /// Удар по площади замедляет всех, кого задел.
    AreaStun,
    /// Бросок падает шире.
    ThrowWide,
    /// Бросок бьёт сильнее, но способность готова позже.
    ThrowHeavy,
    /// Щит держится дольше.
    ShieldLong,
    /// Щит поглощает больше.
    ShieldStrong,
    /// Лечение отчасти лечит и работу.
    HealWork,
    /// Лечение достаёт дальше.
    HealWide,
    /// Замедление накрывает больший круг.
    SlowWide,
    /// Замедление держится дольше.
    SlowLong,
    /// Рывок длиннее.
    DashLong,
    /// Рывок готов намного раньше.
    DashQuick,
}

/// Черновик дерева по показателям карты: ветка на каждую способность, в ней
/// усиление и ускорение этой способности вперемежку с общей ступенью.
pub fn draft(c: &CardStats) -> Tree {
    let ranged = c.reach >= 2;
    let tough = if c.armor >= 2 { Upgrade::Armor } else { Upgrade::Health };
    let far = if ranged { Upgrade::Reach } else { Upgrade::Speed };
    [
        [Upgrade::Stronger(0), Upgrade::Hit, Upgrade::Faster(0), Upgrade::Stronger(0)],
        [Upgrade::Faster(1), tough, Upgrade::Stronger(1), Upgrade::StillGuard],
        [Upgrade::Stronger(2), far, Upgrade::Faster(2), Upgrade::Hit],
    ]
}

/// Эффект, который ждёт игрок от способности (ступень 3 дерева версии 2).
fn effect_of(a: Action) -> Fx {
    match a {
        Action::Shot => Fx::ShotPierce,
        Action::Area => Fx::AreaKnock,
        Action::Throw => Fx::ThrowSlow,
        Action::Shield => Fx::ShieldReflect,
        Action::Heal => Fx::HealLow,
        Action::Slow => Fx::SlowBrittle,
        Action::Dash => Fx::DashTwice,
    }
}

/// Два финала способности (ступень 4 дерева версии 2).
fn finishes_of(a: Action) -> [Fx; 2] {
    match a {
        Action::Shot => [Fx::ShotRicochet, Fx::ShotHeavy],
        Action::Area => [Fx::AreaWide, Fx::AreaStun],
        Action::Throw => [Fx::ThrowWide, Fx::ThrowHeavy],
        Action::Shield => [Fx::ShieldLong, Fx::ShieldStrong],
        Action::Heal => [Fx::HealWork, Fx::HealWide],
        Action::Slow => [Fx::SlowWide, Fx::SlowLong],
        Action::Dash => [Fx::DashLong, Fx::DashQuick],
    }
}

/// Черновик дерева версии 2: ветка на способность. Ступени 1–2 — числа,
/// ступень 3 — эффект способности, ступень 4 — первый из двух финалов (вторая
/// лежит в [`Finishes`]). Игрок на четвёртой ступени выбирает из двух.
pub fn draft2(c: &CardStats) -> (Tree, Finishes) {
    let ranged = c.reach >= 2;
    let tough = if c.armor >= 2 { Upgrade::Armor } else { Upgrade::Health };
    let far = if ranged { Upgrade::Reach } else { Upgrade::Speed };
    // Ближняя карта вместо скорости знает, кто опасен работе: ступень на весь отряд.
    let far = if ranged { far } else { Upgrade::Vs };
    let number = [Upgrade::Hit, tough, far];
    let acts = crate::card::actions(c);
    let mut tree = [[Upgrade::Hit; STEPS]; BRANCHES];
    let mut fin = [[Upgrade::Hit; 2]; BRANCHES];
    for k in 0..BRANCHES {
        let [a, b] = finishes_of(acts[k]);
        tree[k] = [Upgrade::Stronger(k as u8), number[k], Upgrade::Fx(effect_of(acts[k])), Upgrade::Fx(a)];
        fin[k] = [Upgrade::Fx(a), Upgrade::Fx(b)];
    }
    (tree, fin)
}

/// Опыт, нужный для уровня `level`: от уровня `l` до `l + 1` — 60 × `l`.
pub fn xp_for(level: u8) -> u32 {
    let l = u32::from(level.clamp(1, LEVEL_MAX));
    60 * (l - 1) * l / 2
}

/// Уровень обороны по накопленному опыту.
pub fn level_for(xp: u32) -> u8 {
    (1..=LEVEL_MAX).rev().find(|&l| xp >= xp_for(l)).unwrap_or(1)
}

/// Сколько ступеней каждой ветки открыто на этом уровне.
pub fn opened(level: u8) -> u8 {
    STEP_LEVEL.iter().filter(|&&need| level >= need).count() as u8
}

/// Опыт каждой карты отряда за выигранную волну `wave` (с нуля).
pub fn wave_xp(wave: u8) -> u32 {
    10 + 2 * (u32::from(wave) + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_grow_and_stop() {
        assert_eq!(level_for(0), 1);
        assert_eq!(level_for(59), 1);
        assert_eq!(level_for(60), 2);
        assert_eq!(level_for(1_000_000), LEVEL_MAX);
        assert!((1..LEVEL_MAX).all(|l| xp_for(l) < xp_for(l + 1)));
    }

    #[test]
    fn steps_open_by_level() {
        assert_eq!(opened(1), 1);
        assert_eq!(opened(2), 2);
        assert_eq!(opened(3), 2);
        assert_eq!(opened(4), 3);
        assert_eq!(opened(7), 4);
        assert_eq!(opened(10), 4);
    }

    #[test]
    fn draft_touches_every_action() {
        let t = draft(&CardStats { reach: 3, ..Default::default() });
        for k in 0..3u8 {
            assert!(t.iter().flatten().any(|u| *u == Upgrade::Stronger(k)));
        }
        assert!(t.iter().flatten().any(|u| *u == Upgrade::Reach));
    }
}
