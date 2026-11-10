//! Улучшения карт, версия 3 (`TASKS-DEFENCE-TREE-V3.md`): вместо ступеней дерева —
//! пул улучшений, из которого после каждой волны карта выбирает одно из трёх.
//! Улучшение можно брать несколько раз (ранг), у улучшения есть темы, а две
//! темы карты на втором ранге открывают сочетание.
//!
//! Этот файл — только правила: что есть, когда открыто, что предлагать. Действие
//! улучшений — в `act`, `refit` и `move_shots` (`lib.rs`).

use serde::{Deserialize, Serialize};

use crate::rng;
use crate::Action;

/// Улучшение. Список закрыт: новое — новый вид здесь и действие в `lib.rs`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Up {
    // Общие.
    Hit,
    Health,
    Armor,
    Reach,
    Speed,
    Stand,
    // Выстрел.
    ShotPierce,
    ShotRange,
    // Удар по площади.
    AreaWide,
    AreaKnock,
    // Рывок.
    DashLong,
    DashTwice,
    // Замедление.
    SlowWide,
    SlowLong,
    // Щит.
    ShieldStrong,
    // Сочетания.
    StickyWave,
    StickyTrail,
    SlowingShot,
}

pub const ALL: [Up; 18] = [
    Up::Hit,
    Up::Health,
    Up::Armor,
    Up::Reach,
    Up::Speed,
    Up::Stand,
    Up::ShotPierce,
    Up::ShotRange,
    Up::AreaWide,
    Up::AreaKnock,
    Up::DashLong,
    Up::DashTwice,
    Up::SlowWide,
    Up::SlowLong,
    Up::ShieldStrong,
    Up::StickyWave,
    Up::StickyTrail,
    Up::SlowingShot,
];

/// Тема улучшения. Список закрыт.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Theme {
    Slow,
    Area,
    Guard,
    Move,
    Range,
}

pub fn themes(u: Up) -> &'static [Theme] {
    use Theme::*;
    match u {
        Up::Reach | Up::ShotPierce | Up::ShotRange => &[Range],
        Up::Speed | Up::DashLong | Up::DashTwice => &[Move],
        Up::Stand | Up::ShieldStrong => &[Guard],
        Up::AreaWide | Up::AreaKnock => &[Area],
        Up::SlowWide | Up::SlowLong => &[Slow],
        _ => &[],
    }
}

pub fn is_combo(u: Up) -> bool {
    matches!(u, Up::StickyWave | Up::StickyTrail | Up::SlowingShot)
}

/// Какие две темы должны быть развиты, чтобы сочетание стало доступно.
pub fn combo_themes(u: Up) -> Option<(Theme, Theme)> {
    match u {
        Up::StickyWave => Some((Theme::Slow, Theme::Area)),
        Up::StickyTrail => Some((Theme::Slow, Theme::Move)),
        Up::SlowingShot => Some((Theme::Range, Theme::Slow)),
        _ => None,
    }
}

/// Способность, без которой улучшение карте не нужно.
pub fn ability(u: Up) -> Option<Action> {
    match u {
        Up::ShotPierce | Up::ShotRange | Up::SlowingShot => Some(Action::Shot),
        Up::AreaWide | Up::AreaKnock | Up::StickyWave => Some(Action::Area),
        Up::DashLong | Up::DashTwice | Up::StickyTrail => Some(Action::Dash),
        Up::SlowWide | Up::SlowLong => Some(Action::Slow),
        Up::ShieldStrong => Some(Action::Shield),
        _ => None,
    }
}

/// Что нужно взять раньше. Улучшения темы открываются по порядку, как цепочка
/// на схеме страницы; сочетание цепочки не имеет: его открывают две темы.
/// Правило действует, пока `upgrades.chainOrder` не ноль.
pub fn requires(u: Up) -> Option<Up> {
    match u {
        Up::SlowLong => Some(Up::SlowWide),
        Up::AreaKnock => Some(Up::AreaWide),
        Up::ShieldStrong => Some(Up::Stand),
        Up::ShotPierce => Some(Up::Reach),
        Up::ShotRange => Some(Up::ShotPierce),
        Up::DashLong => Some(Up::Speed),
        Up::DashTwice => Some(Up::DashLong),
        _ => None,
    }
}

/// Сколько раз можно взять: обычное — `base`, сочетание — на один меньше.
pub fn max_rank(u: Up, base: u8) -> u8 {
    if is_combo(u) {
        base.saturating_sub(1).max(1)
    } else {
        base
    }
}

/// С какого уровня обороны карты улучшение в пуле: сочетания — с третьего.
pub fn unlock_level(u: Up) -> u8 {
    if is_combo(u) {
        3
    } else {
        1
    }
}

/// Сколько раз улучшение взято (`ups` — список по порядку взятия).
pub fn rank_of(ups: &[Up], u: Up) -> u8 {
    ups.iter().filter(|&&x| x == u).count() as u8
}

/// Насколько развита тема: сумма рангов улучшений этой темы.
pub fn theme_level(ups: &[Up], t: Theme) -> u8 {
    ups.iter().filter(|&&u| themes(u).contains(&t)).count() as u8
}

/// Улучшения, которые карта с такими способностями и уровнем может взять сейчас.
pub fn available(actions: &[Action; 3], level: u8, ups: &[Up], need: u8, base_rank: u8, chain: bool) -> Vec<Up> {
    ALL.into_iter()
        .filter(|&u| level >= unlock_level(u))
        .filter(|&u| ability(u).is_none_or(|a| actions.contains(&a)))
        .filter(|&u| rank_of(ups, u) < max_rank(u, base_rank))
        .filter(|&u| !chain || requires(u).is_none_or(|r| rank_of(ups, r) > 0))
        .filter(|&u| match combo_themes(u) {
            Some((a, b)) => theme_level(ups, a) >= need && theme_level(ups, b) >= need,
            None => true,
        })
        .collect()
}

/// Три улучшения на выбор: одно развивает уже взятое, одно новое, одно любое.
/// `avoid` — что уже показано (чтобы «Другие варианты» не повторяли его).
pub fn menu(avail: &[Up], ups: &[Up], avoid: &[Up], size: usize, seed: &mut u64) -> Vec<Up> {
    let mut fresh: Vec<Up> = avail.iter().copied().filter(|u| !avoid.contains(u)).collect();
    if fresh.len() < size {
        fresh = avail.to_vec();
    }
    // «Развивает»: уже взято, или та же способность, или та же тема, что у взятого.
    let develops = |u: Up| {
        rank_of(ups, u) > 0
            || ups.iter().any(|&o| (ability(o).is_some() && ability(o) == ability(u)) || themes(o).iter().any(|t| themes(u).contains(t)))
    };
    let mut out: Vec<Up> = Vec::new();
    let take = |pool: &mut Vec<Up>, out: &mut Vec<Up>, seed: &mut u64| {
        if pool.is_empty() {
            return;
        }
        let i = (rng::next(seed) % pool.len() as u64) as usize;
        out.push(pool.remove(i));
    };
    let mut dev: Vec<Up> = fresh.iter().copied().filter(|&u| develops(u)).collect();
    take(&mut dev, &mut out, seed);
    let mut new: Vec<Up> = fresh.iter().copied().filter(|&u| rank_of(ups, u) == 0 && !out.contains(&u)).collect();
    take(&mut new, &mut out, seed);
    let mut any: Vec<Up> = fresh.iter().copied().filter(|u| !out.contains(u)).collect();
    while out.len() < size && !any.is_empty() {
        take(&mut any, &mut out, seed);
    }
    out
}

/// Описание улучшения для страницы: у неё своей таблицы правил нет.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Info {
    pub id: Up,
    pub themes: Vec<Theme>,
    /// У сочетания — две темы, которые должны быть развиты.
    pub combo: Option<[Theme; 2]>,
    pub max_rank: u8,
    pub unlock: u8,
    /// Что нужно взять раньше (пусто, когда порядок выключен числом).
    pub requires: Option<Up>,
    /// Способность, к которой относится улучшение.
    pub ability: Option<Action>,
    /// Что даёт один ранг: число и единица (`count`, `percent`, `cells`, `seconds`, `speed`).
    /// Страница показывает «сейчас → станет» из этого числа, а не из текста.
    pub step: i32,
    pub unit: &'static str,
}

/// Один ранг улучшения: число из `Balance` и в чём оно измеряется. Клетки —
/// тысячные доли клетки в числах баланса; секунды — шаги, делённые на `STEPS_PER_SECOND`.
pub fn per_rank(u: Up, g: &crate::balance::UpgradesBalance) -> (i32, &'static str) {
    match u {
        Up::Hit => (g.gen_hit, "count"),
        Up::Health => (g.gen_health, "percent"),
        Up::Armor => (g.gen_armor, "count"),
        Up::Reach => (g.gen_reach, "cells"),
        Up::Speed => (g.gen_speed, "speed"),
        Up::Stand => (g.gen_stand, "count"),
        Up::ShotPierce => (g.shot_pierce, "count"),
        Up::ShotRange => (g.shot_range_percent, "percent"),
        Up::AreaWide => (g.area_wide_percent, "percent"),
        Up::AreaKnock => (g.area_knock, "cells"),
        Up::DashLong => (g.dash_long_percent, "percent"),
        Up::DashTwice => (g.dash_twice_percent, "percent"),
        Up::SlowWide => (g.slow_wide_percent, "percent"),
        Up::SlowLong => (g.slow_long_percent, "percent"),
        Up::ShieldStrong => (g.shield_strong_percent, "percent"),
        Up::StickyWave => (g.sticky_wave_steps, "seconds"),
        Up::StickyTrail => (g.sticky_trail_steps, "seconds"),
        Up::SlowingShot => (g.slowing_shot_steps, "seconds"),
    }
}

pub fn info(b: &crate::balance::Balance) -> Vec<Info> {
    let base = b.upgrades.rank_max.clamp(1, 255) as u8;
    ALL.iter()
        .map(|&u| Info {
            id: u,
            themes: themes(u).to_vec(),
            combo: combo_themes(u).map(|(a, b)| [a, b]),
            max_rank: max_rank(u, base),
            unlock: unlock_level(u),
            requires: if b.upgrades.chain_order > 0 { requires(u) } else { None },
            ability: ability(u),
            step: per_rank(u, &b.upgrades).0,
            unit: per_rank(u, &b.upgrades).1,
        })
        .collect()
}
