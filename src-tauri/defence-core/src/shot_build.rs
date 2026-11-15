//! Сборка выстрела карты: свои числа выстрела вместо общих из баланса.
//!
//! Карта с непустой сборкой стреляет по её числам, остальные — по общим
//! (`balance.abilities`). Ключи те же, что в балансе (`shotSpeed`, `cooldownShot`…).
//! Сборка лежит в `Member::shot`, то есть в состоянии партии, и переигровка на
//! сервере видит то же, что игрок.

use std::collections::BTreeMap;

use crate::balance::AbilitiesBalance;

/// Числа, которые сборка может переопределить: свойства выстрела и его перезарядка.
pub const KEYS: [&str; 19] = [
    "shotSpeed",
    "shotLife",
    "shotHitRadius",
    "shotDamage",
    "cooldownShot",
    "shotVolley",
    "shotPierce",
    "shotSlowSteps",
    "shotBounces",
    "shotChainJumps",
    "shotChainRadius",
    "shotChainPercent",
    "shotSplit",
    "shotSplitPercent",
    "shotBoomerang",
    "shotBlastRadius",
    "shotBlastPercent",
    "shotAccel",
    "shotKnock",
];

/// Оставить только известные ключи и привести значения к жёстким границам баланса.
pub fn clean(numbers: &BTreeMap<String, i32>) -> BTreeMap<String, i32> {
    let mut probe = AbilitiesBalance::default();
    let mut out = BTreeMap::new();
    for (k, &v) in numbers {
        if !KEYS.contains(&k.as_str()) || !probe.set(k, v) {
            continue;
        }
        probe.clamp_hard();
        if let Some(v) = probe.get(k) {
            out.insert(k.clone(), v);
        }
    }
    out
}

/// Подставить числа сборки в копию общих чисел способностей.
pub fn apply(ab: &mut AbilitiesBalance, numbers: &BTreeMap<String, i32>) {
    for (k, &v) in numbers {
        if KEYS.contains(&k.as_str()) {
            ab.set(k, v);
        }
    }
    ab.clamp_hard();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_drops_unknown_and_clamps() {
        let mut m = BTreeMap::new();
        m.insert("shotSpeed".to_owned(), 99_999_999);
        m.insert("mouseHp".to_owned(), 5);
        m.insert("nope".to_owned(), 1);
        let c = clean(&m);
        assert_eq!(c.len(), 1);
        assert!(c["shotSpeed"] < 99_999_999);
    }

    #[test]
    fn apply_changes_only_named_numbers() {
        let mut ab = AbilitiesBalance::default();
        let before = ab.clone();
        let mut m = BTreeMap::new();
        m.insert("shotSpeed".to_owned(), 777);
        apply(&mut ab, &m);
        assert_eq!(ab.shot_speed, 777);
        assert_eq!(ab.shot_life, before.shot_life);
    }
}
