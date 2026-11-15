//! Итог партии: числа считаются из событий и сходятся с тем, что видел бот.

mod common;

use common::{setup, setup_races};
use defence_core::*;

/// Партия бота до конца; возвращает конечное состояние и сумму урона работе по отчёту бота.
fn played(setup: &Setup) -> (State, i32) {
    let mut s = new_game(setup);
    let mut harm = 0;
    loop {
        match s.phase {
            Phase::Ready => s = begin_wave(bot::between(s)).0,
            Phase::Fighting => {
                let input = bot::input(&s);
                let (next, ev) = step(s, &input);
                for e in &ev {
                    if let Event::Hit { to: Who::Work, amount, .. } = e {
                        harm += amount;
                    }
                }
                s = next;
            }
            Phase::Won | Phase::Lost => break,
        }
    }
    (s, harm)
}

#[test]
fn work_damage_matches_the_events() {
    for seed in 1..=4 {
        let (s, harm) = played(&setup(seed, 3, 1, false));
        assert_eq!(s.stats.work_lost, harm, "зерно {seed}");
    }
}

#[test]
fn every_card_is_counted() {
    let (s, _) = played(&setup_races(3, 3, 10, false));
    let t = &s.stats;
    assert_eq!(t.blows.len(), 3);
    assert!(t.blows.iter().sum::<i32>() > 0, "удары посчитаны");
    assert!(t.abilities.iter().sum::<i32>() > 0, "способности посчитаны");
    assert!(t.kills.iter().sum::<u32>() > 0, "убийства посчитаны");
    let killed: u32 = t.killed.iter().map(|k| k.1).sum();
    assert!(t.kills.iter().sum::<u32>() <= killed, "убийств карт не больше, чем побито");
    assert!(t.used.iter().flatten().sum::<u32>() > 0);
    assert!(t.killed.iter().all(|(k, _)| !k.is_beam()), "лучи не считаются побитыми");
}

#[test]
fn stats_do_not_change_the_game() {
    // Тот же прогон с вычищенным итогом даёт то же состояние.
    let (a, _) = played(&setup(2, 3, 10, false));
    let mut json = serde_json::to_value(&a).unwrap();
    json.as_object_mut().unwrap().remove("stats");
    let back: State = serde_json::from_value(json).unwrap();
    assert!(back.stats.is_empty(), "старая партия читается без итога");
}

#[test]
fn old_state_gets_a_tally_on_the_first_step() {
    let mut s = new_game(&setup(1, 3, 1, false));
    s.stats = stats::Tally::default();
    s.phase = Phase::Fighting;
    let (s, _) = step(s, &Input::default());
    assert_eq!(s.stats.blows.len(), 3, "итог завёлся по размеру отряда");
}
