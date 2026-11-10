//! Разброс между тем, как бот тратит очки дерева, и экономика пыли по волнам
//! (план роста, этап 0). Печатает таблицу: `cargo test --release --test
//! profiles -- --nocapture`. Новые ступени дерева проверяются этой таблицей:
//! ни один профиль не должен заметно обгонять остальные.

mod common;

use defence_core::bot::{self, Profile, PROFILES};
use defence_core::tree::LEVEL_MAX;

const SEEDS: u64 = 60;

#[test]
fn rotate_is_the_old_bot() {
    for seed in 1..=5 {
        let s = common::setup(seed, 3, 1, false);
        let a = bot::run(&s);
        let b = bot::run_with(&s, Profile::Rotate);
        assert_eq!((a.won, a.cleared), (b.won, b.cleared));
    }
}

#[test]
fn profiles_spread_and_dust_economy() {
    for (level, size) in [(1u8, 3usize), (LEVEL_MAX, 3), (LEVEL_MAX, 2)] {
        println!("\nуровень {level}, карт {size}, партий {SEEDS}");
        let mut rates = Vec::new();
        for profile in PROFILES {
            let (mut won, mut waves) = (0u32, 0u32);
            // По номеру волны: сумма набранного, потраченного, оставшегося и число партий.
            let mut dust = [(0i64, 0i64, 0i64, 0i64); 10];
            for seed in 1..=SEEDS {
                let r = bot::run_with(&common::setup(seed, size, level, false), profile);
                won += u32::from(r.won);
                waves += u32::from(r.cleared);
                for w in r.waves.iter().filter(|w| !w.lost) {
                    let d = &mut dust[(w.wave as usize).min(9)];
                    d.0 += i64::from(w.dust_earned);
                    d.1 += i64::from(w.dust_spent);
                    d.2 += i64::from(w.dust_left);
                    d.3 += 1;
                }
            }
            let rate = f64::from(won) * 100.0 / SEEDS as f64;
            rates.push(rate);
            println!("  {:?}: побед {won} ({rate:.0} %), в среднем волн {:.1}", profile, f64::from(waves) / SEEDS as f64);
            if profile == Profile::Rotate {
                for (i, d) in dust.iter().enumerate().filter(|(_, d)| d.3 > 0) {
                    println!(
                        "    волна {:>2}: набрано {:>3}, потрачено {:>3}, осталось {:>3} (партий {})",
                        i + 1,
                        d.0 / d.3,
                        d.1 / d.3,
                        d.2 / d.3,
                        d.3
                    );
                }
            }
        }
        let (lo, hi) = rates.iter().fold((f64::MAX, f64::MIN), |(l, h), &r| (l.min(r), h.max(r)));
        println!("  разброс между профилями: {:.0} п. п.", hi - lo);
    }
}
