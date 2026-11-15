//! Бесконечные волны и условия партии (план роста, этап 6).

mod common;

use common::{setup, setup_races};
use defence_core::condition::{Condition, ALL};
use defence_core::*;

fn endless(seed: u64, level: u8) -> Setup {
    Setup { endless: true, ..setup_races(seed, 3, level, false) }
}

#[test]
fn endless_has_thirty_waves_and_grows() {
    let s = new_game(&endless(1, 10));
    assert_eq!(s.waves, 30);
    assert!(s.endless);
    let n = |w: &[waves::Group]| w.iter().map(|g| u32::from(g.count)).sum::<u32>();
    assert!(n(&s.plan[29]) > n(&s.plan[9]));
    let normal = new_game(&setup_races(1, 3, 10, false));
    assert_eq!(normal.waves, 10);
    assert!(!normal.endless);
}

#[test]
fn winning_the_tenth_wave_does_not_end_endless() {
    let mut s = new_game(&endless(1, 10));
    s.wave = 9;
    s.phase = Phase::Fighting;
    s.pests.clear();
    s.spawns.clear();
    let (s, _) = step(s, &Input::default());
    assert_eq!(s.phase, Phase::Ready, "после десятой волны игра идёт дальше");
    assert_eq!(s.wave, 10);
}

#[test]
fn the_trial_is_never_endless() {
    let st = Setup { wave_limit: Some(3), ..endless(1, 1) };
    assert_eq!(new_game(&st).waves, 3);
}

fn with(c: Condition) -> State {
    new_game(&Setup { condition: Some(c), ..setup_races(2, 3, 10, false) })
}

#[test]
fn every_condition_changes_the_game_it_says() {
    let plain = new_game(&setup_races(2, 3, 10, false));
    let mice = |s: &State| s.plan.iter().flatten().filter(|g| g.kind == PestKind::Mouse).map(|g| u32::from(g.count)).sum::<u32>();
    let all = |s: &State| s.plan.iter().flatten().map(|g| u32::from(g.count)).sum::<u32>();

    let s = with(Condition::MoreMice);
    assert!(mice(&s) > mice(&plain));
    assert!(s.balance.economy.kill_dust_mouse >= plain.balance.economy.kill_dust_mouse);
    assert!(s.balance.economy.kill_dust_cat > plain.balance.economy.kill_dust_cat);

    let s = with(Condition::FastBeams);
    assert!(s.balance.boss.period_1 < plain.balance.boss.period_1);
    assert!(s.work.max_hp > plain.work.max_hp);

    let s = with(Condition::NoLands);
    assert_eq!(s.land_picks, 0);
    assert_eq!(s.balance.lands.picks_per_wave, 0);
    assert_eq!(s.extra_points, 1);

    let s = with(Condition::Swarm);
    assert!(all(&s) > all(&plain));
    assert!(s.balance.economy.wave_dust_base > plain.balance.economy.wave_dust_base);

    let s = with(Condition::Frail);
    assert!(s.squad[0].max_hp < plain.squad[0].max_hp, "карты хрупче");
    assert!(s.work.max_hp > plain.work.max_hp, "работа крепче");
}

#[test]
fn no_lands_gives_an_extra_point_after_a_wave() {
    let mut s = with(Condition::NoLands);
    s.wave = 1;
    s.phase = Phase::Fighting;
    s.pests.clear();
    s.spawns.clear();
    let (s, _) = step(s, &Input::default());
    assert_eq!(s.squad[0].points, 2, "очко волны и ещё одно по условию");
}

#[test]
fn old_saves_are_unaffected() {
    let v = serde_json::to_value(new_game(&setup(1, 3, 1, false))).unwrap();
    for key in ["endless", "condition", "extraPoints"] {
        assert!(v.get(key).is_none(), "{key} попало в запись пустым");
    }
}

/// Матрица ботов: как далеко доходят в бесконечных волнах и с условиями.
/// `cargo test --release --test endless -- --ignored --nocapture`.
#[test]
#[ignore]
fn bot_matrix() {
    let run = |make: &dyn Fn(u64) -> Setup| {
        let (mut won, mut waves, mut deepest) = (0u32, 0u32, 0u8);
        for seed in 1..=40u64 {
            let r = bot::run(&make(seed));
            won += u32::from(r.won);
            waves += u32::from(r.cleared);
            deepest = deepest.max(r.cleared);
        }
        (won, f64::from(waves) / 40.0, deepest)
    };
    for (level, size) in [(1u8, 3usize), (10, 3), (10, 1)] {
        println!("\nуровень {level}, карт {size}");
        let (w, avg, deep) = run(&|s| Setup { endless: true, ..setup_races(s, size, level, false) });
        println!("  бесконечные: побед {w}, в среднем волн {avg:.1}, дальше всех {deep}");
        let (w, avg, deep) = run(&|s| Setup { endless: true, hard: true, ..setup_races(s, size, level, true) });
        println!("  бесконечные + тяжёлый: побед {w}, в среднем волн {avg:.1}, дальше всех {deep}");
        let (w, avg, _) = run(&|s| setup_races(s, size, level, false));
        println!("  без условия: побед {w}, в среднем волн {avg:.1}");
        for c in ALL {
            let (w, avg, _) = run(&|s| Setup { condition: Some(c), ..setup_races(s, size, level, false) });
            println!("  {c:?}: побед {w}, в среднем волн {avg:.1}");
        }
    }
}
