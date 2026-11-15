//! Подбор общей сложности (этап C плана `TASKS-DEFENCE-TREE-V3.md`): средняя доля
//! побед бота по профилям при разных значениях одного числа. Печатает таблицу:
//! `cargo test --release --test difficulty -- --ignored --nocapture`.
//! Цель этапа C: основной бот (`Rotate`) и среднее по профилям на высшем уровне при
//! трёх картах — 70–80 %. Выбрано `growth.wave` 22 и `growth.level` 3 (10 ноября 2026).

mod common;

use defence_core::bot::{self, PROFILES};
use defence_core::*;

const SEEDS: u64 = 60;

fn rates(sets: &[(&str, i32)]) -> Vec<(f64, f64, f64)> {
    let mut b = balance::Balance::default();
    for (path, value) in sets {
        assert!(b.set(path, *value), "нет числа {path}");
    }
    [(1u8, 3usize), (4, 3), (10, 3), (10, 2)]
        .into_iter()
        .map(|(level, size)| {
            let per: Vec<f64> = PROFILES
                .iter()
                .map(|&p| {
                    let won = (1..=SEEDS)
                        .filter(|&seed| bot::run_with(&Setup { balance: b.clone(), ..common::setup(seed, size, level, false) }, p).won)
                        .count();
                    won as f64 * 100.0 / SEEDS as f64
                })
                .collect();
            let avg = per.iter().sum::<f64>() / per.len() as f64;
            let spread = per.iter().cloned().fold(f64::MIN, f64::max) - per.iter().cloned().fold(f64::MAX, f64::min);
            (avg, spread, per[0])
        })
        .collect()
}

#[test]
#[ignore]
fn sweep() {
    for wave in [55] {
        for level in [3] {
            let r = rates(&[("growth.wave", wave), ("growth.level", level)]);
            println!(
                "волна {wave}, уровень {level}: ур.1×3 {:.0}/{:.0} · ур.4×3 {:.0}/{:.0} · ур.10×3 {:.0}/{:.0} (±{:.0}) · ур.10×2 {:.0}/{:.0}   [среднее/основной бот]",
                r[0].0, r[0].2, r[1].0, r[1].2, r[2].0, r[2].2, r[2].1, r[3].0, r[3].2
            );
        }
    }
}

/// Хард (14 ноября 2026): `groupSize` 7, здоровье и урон 110 %. Бот (все профили, 30 зёрен): уровень 1 —
/// 5 % побед и 6,4 волны, уровень 10 с тремя картами — 12 % и 7,1 волны, с одной картой — 3 % и 4,5 волны.
/// Цель — хард, где бот проходит до конца редко; побеждает человек, который играет лучше автоудара.
/// Хард: доля побед и средняя пройденная волна основного бота и среднее по профилям.
/// `cargo test --release --test difficulty -- --ignored --nocapture hard_sweep`
#[test]
#[ignore]
fn hard_sweep() {
    let configs: Vec<(&str, Vec<(&str, i32)>)> = vec![
        ("размер 7, 110/110", vec![("hard.groupSize", 7), ("hard.hpPercent", 110), ("hard.hitPercent", 110)]),
        ("размер 7, 105/110", vec![("hard.groupSize", 7), ("hard.hpPercent", 105), ("hard.hitPercent", 110)]),
        ("размер 6, 110/110", vec![("hard.groupSize", 6), ("hard.hpPercent", 110), ("hard.hitPercent", 110)]),
    ];
    for (name, sets) in configs {
        let mut b = balance::Balance::default();
        for (path, value) in &sets {
            assert!(b.set(path, *value), "нет числа {path}");
        }
        let mut line = format!("{name:<28}");
        for (level, size) in [(1u8, 3usize), (4, 3), (10, 3), (10, 1)] {
            let (mut won, mut cleared, mut n) = (0u32, 0u32, 0u32);
            for &p in PROFILES.iter() {
                for seed in 1..=30u64 {
                    let r = bot::run_with(&Setup { balance: b.clone(), ..common::setup(seed, size, level, true) }, p);
                    won += u32::from(r.won);
                    cleared += u32::from(r.cleared);
                    n += 1;
                }
            }
            line += &format!(" · ур.{level}×{size}: побед {:.0}%, волн {:.1}", f64::from(won) * 100.0 / f64::from(n), f64::from(cleared) / f64::from(n));
        }
        println!("{line}");
    }
}
