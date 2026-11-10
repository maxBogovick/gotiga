//! Перевод показателей карты в числа реального времени — одна таблица
//! (TASKS-WORK-DEFENCE.md § 2). Страница присылает показатели карты как есть,
//! а сервер в очереди 2 возьмёт эту же функцию: два перевода разошлись бы.

use serde::{Deserialize, Serialize};

use crate::Action;

/// Показатели карты с полки, без перевода.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct CardStats {
    pub power: i32,
    pub health: i32,
    pub armor: i32,
    pub ward: i32,
    pub reach: i32,
    pub step: i32,
    /// Глаголы способностей карты (`verb` у `CardAbility`), по порядку.
    pub verbs: Vec<String>,
    /// Раса карты (`people`, `gnomes`, `witches`, `mages`, `undead`, `water`);
    /// пусто — свойства расы нет. Дерево версии 2 и свойство расы читают её.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub race: String,
}

/// Карта в числах режима.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Numbers {
    pub max_hp: i32,
    /// Урон обычного удара.
    pub hit: i32,
    /// Радиус обычного удара, в тысячных клетки.
    pub radius: i32,
    /// Шагов между обычными ударами.
    pub period: u16,
    /// Тысячных клетки за шаг.
    pub speed: i32,
    pub armor: i32,
    pub spell_defence: i32,
    /// Способности на клавишах 1–3.
    pub actions: [Action; 3],
}

pub fn numbers(b: &crate::balance::Balance, c: &CardStats) -> Numbers {
    let h = &b.heroes;
    let reach = c.reach.max(1);
    let ranged = reach >= 2;
    Numbers {
        max_hp: c.health.max(1) * h.health_per_point,
        hit: c.power.max(1) * h.hit_per_power + h.hit_base,
        radius: if ranged { h.ranged_radius_base + reach * h.ranged_radius_per_reach } else { h.melee_radius },
        period: (if ranged { h.ranged_period } else { h.melee_period }).clamp(1, 65535) as u16,
        speed: (h.speed_base + h.speed_per_step * (c.step.max(1) - 1)).min(h.speed_max),
        armor: c.armor.max(0) * h.armor_factor,
        spell_defence: c.ward.max(0) * h.spell_defence_factor,
        actions: actions(c),
    }
}

/// Способности на клавишах 1–3.
pub fn actions(c: &CardStats) -> [Action; 3] {
    let ranged = c.reach.max(1) >= 2;
    [if ranged { Action::Shot } else { Action::Dash }, Action::Area, third_action(&c.verbs)]
}

/// Третья способность — по первому глаголу карты. Новых способностей вне
/// закрытого списка нет: у каждого глагола есть ближайшее действие.
fn third_action(verbs: &[String]) -> Action {
    for v in verbs {
        match v.as_str() {
            "heal" | "hot" | "mend" => return Action::Heal,
            "bless" | "shield" | "veil" | "guard" => return Action::Shield,
            "curse" | "silence" | "control" | "stun" | "dot" | "slow" | "disarm" => {
                return Action::Slow;
            }
            _ => {}
        }
    }
    Action::Throw
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn melee_and_ranged() {
        let melee = numbers(&crate::balance::Balance::default(), &CardStats { power: 5, health: 6, armor: 2, reach: 1, step: 1, ..Default::default() });
        assert_eq!(melee.actions[0], Action::Dash);
        assert_eq!(melee.radius, 1100);
        assert_eq!(melee.max_hp, 72);
        let ranged = numbers(&crate::balance::Balance::default(), &CardStats {
            power: 3,
            health: 7,
            reach: 2,
            step: 1,
            verbs: vec!["heal".into()],
            ..Default::default()
        });
        assert_eq!(ranged.actions, [Action::Shot, Action::Area, Action::Heal]);
        assert!(ranged.radius > melee.radius);
    }

    #[test]
    fn zero_stats_do_not_break() {
        let n = numbers(&crate::balance::Balance::default(), &CardStats::default());
        assert!(n.max_hp > 0 && n.hit > 0 && n.speed > 0);
    }
}
