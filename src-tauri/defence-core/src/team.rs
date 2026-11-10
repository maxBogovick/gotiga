//! Связи внутри отряда и с работой (план роста, этап 5): бонусы за состав и
//! ступень «Против опасных работе». Работает только у отряда с картой дерева
//! версии 2, поэтому прежние партии не меняются.
//!
//! Бонус считается по показателям карт (раса, дальность, глаголы), а не по
//! состоянию боя: он один на всю партию, пока состав не поменяли («Замена
//! помощника»). Движок считает его в [`sync`] после каждой команды между
//! волнами и записывает в `State::bonuses` — страница читает оттуда.

use serde::{Deserialize, Serialize};

use crate::balance::Balance;
use crate::card::{self, CardStats};
use crate::{Action, Material, PestKind};

/// Бонус за состав. Список закрыт.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SquadBonus {
    /// Две карты одной расы: у них больше здоровья.
    SameRace,
    /// Ближняя и дальняя карты вместе: все бьют сильнее.
    NearAndFar,
    /// Три карты трёх разных рас: способности готовы быстрее.
    ThreeRaces,
    /// В отряде есть и щит, и лечение: у всех больше брони.
    ShieldAndHeal,
    /// Оба помощника с одной третьей способностью: она у них сильнее.
    TwinHelpers,
}

/// Сколько бонус добавляет одной карте. Проценты и единицы брони.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Team {
    pub health: i32,
    pub hit: i32,
    pub armor: i32,
    pub power: i32,
    pub cut: i32,
}

impl Team {
    pub fn is_zero(&self) -> bool {
        *self == Team::default()
    }
}

/// Действующий бонус и места карт, которым он достался.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Active {
    pub kind: SquadBonus,
    pub slots: Vec<u8>,
}

/// Какие бонусы действуют у этих карт и кому достаются.
pub fn active(cards: &[&CardStats]) -> Vec<Active> {
    let n = cards.len();
    let ranged = |c: &CardStats| c.reach.max(1) >= 2;
    let mut out = Vec::new();

    // Две и более карты одной расы.
    let same: Vec<u8> = (0..n)
        .filter(|&i| !cards[i].race.is_empty() && (0..n).filter(|&j| cards[j].race == cards[i].race).count() >= 2)
        .map(|i| i as u8)
        .collect();
    if !same.is_empty() {
        out.push(Active { kind: SquadBonus::SameRace, slots: same });
    }
    // Есть и ближняя, и дальняя.
    if cards.iter().any(|c| !ranged(c)) && cards.iter().any(|c| ranged(c)) {
        out.push(Active { kind: SquadBonus::NearAndFar, slots: (0..n as u8).collect() });
    }
    // Три разные расы.
    if n >= 3 {
        let mut races: Vec<&str> = cards.iter().map(|c| c.race.as_str()).collect();
        races.sort_unstable();
        races.dedup();
        if races.len() == n && races.iter().all(|r| !r.is_empty()) {
            out.push(Active { kind: SquadBonus::ThreeRaces, slots: (0..n as u8).collect() });
        }
    }
    // Щит и лечение у кого-то из отряда.
    let acts: Vec<[Action; 3]> = cards.iter().map(|c| card::actions(c)).collect();
    let has = |a: Action| acts.iter().any(|x| x.contains(&a));
    if has(Action::Shield) && has(Action::Heal) {
        out.push(Active { kind: SquadBonus::ShieldAndHeal, slots: (0..n as u8).collect() });
    }
    // Оба помощника с одной третьей способностью.
    if n >= 3 && acts[1][2] == acts[2][2] {
        out.push(Active { kind: SquadBonus::TwinHelpers, slots: vec![1, 2] });
    }
    out
}

/// Что бонус добавляет одной карте (числа — `Balance::effects`).
pub fn effect(kind: SquadBonus, b: &Balance) -> Team {
    let e = &b.effects;
    match kind {
        SquadBonus::SameRace => Team { health: e.team_race_health, ..Team::default() },
        SquadBonus::NearAndFar => Team { hit: e.team_mixed_hit, ..Team::default() },
        SquadBonus::ThreeRaces => Team { cut: e.team_races_cut, ..Team::default() },
        SquadBonus::ShieldAndHeal => Team { armor: e.team_cover_armor, ..Team::default() },
        SquadBonus::TwinHelpers => Team { power: e.team_twins_power, ..Team::default() },
    }
}

/// Сумма бонусов для карты `slot`.
pub fn team_of(slot: u8, bonuses: &[Active], b: &Balance) -> Team {
    let mut t = Team::default();
    for a in bonuses.iter().filter(|a| a.slots.contains(&slot)) {
        let e = effect(a.kind, b);
        t.health += e.health;
        t.hit += e.hit;
        t.armor += e.armor;
        t.power += e.power;
        t.cut += e.cut;
    }
    t
}

/// Вредители, которым этот материал работы особенно подвержен (урон по работе
/// выше обычного): по ним бьёт ступень «Против опасных работе».
pub fn dangerous(kind: PestKind, material: Material, b: &Balance) -> bool {
    b.against(kind, material) > 100
}
