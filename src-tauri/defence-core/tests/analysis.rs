//! Разбор партии для человека (`analysis.rs`): цифры в таблицах сходятся с записью,
//! которую они пересказывают, и вердикт повторяет итог проверки.

use defence_core::analysis::{analyze, Level};
use defence_core::batch;
use defence_core::protocol::Body;
use defence_core::{Event, Who};

#[test]
fn the_tables_agree_with_the_raw_events() {
    for i in [1u64, 4, 7, 10, 25] {
        let (res, recs, report, _) = batch::play(i);
        let a = analyze(&recs, &report);

        // Независимый подсчёт по событиям, а не по расчётам, из которых собран разбор.
        let (mut downs, mut to_work) = (0u32, 0i32);
        let mut seen = std::collections::HashSet::new();
        for r in &recs {
            match &r.body {
                Body::Ev(Event::PestDown { id, .. }) => {
                    downs += 1;
                    seen.insert(*id);
                }
                Body::Ev(Event::Spawned { id, .. } | Event::BossAppears { id, .. }) => {
                    seen.insert(*id);
                }
                Body::Ev(Event::Hit { to: Who::Work, amount, .. }) => to_work += amount,
                _ => {}
            }
        }
        assert_eq!(a.waves.iter().map(|w| w.killed).sum::<u32>(), downs, "убитые, партия {i}");
        // Вышедшие: по расписанию и рождённые в бою (матка, босс); убитых не больше вышедших.
        let came: u32 = a.waves.iter().map(|w| w.spawned).sum();
        assert_eq!(came as usize, seen.len(), "вышли, партия {i}");
        assert!(a.waves.iter().all(|w| w.killed <= w.spawned), "убитых больше, чем вышло, партия {i}");
        // Потеря здоровья не больше суммы ударов (добивающий бьёт сверх остатка) и не меньше разницы снимков.
        let lost: i32 = a.waves.iter().map(|w| w.work_damage).sum();
        assert!(lost <= to_work, "потеря {lost} больше ударов {to_work}, партия {i}");
        assert_eq!(a.pests.iter().map(|p| p.work_damage).sum::<i32>(), lost, "урон работе по видам, партия {i}");
        for w in &a.waves {
            assert!(w.work_damage >= w.work_start - w.work_end, "волна {}: потеряно {}, а здоровье {} → {}", w.wave, w.work_damage, w.work_start, w.work_end);
            assert!(w.work_damage <= w.work_start + w.work_max, "волна {}", w.wave);
        }
        for w in &a.waves {
            assert_eq!(w.work_damage_by.iter().map(|k| k.amount).sum::<i32>(), w.work_damage, "волна {}", w.wave);
            assert_eq!(w.killed_by.iter().map(|k| k.count).sum::<u32>(), w.killed, "волна {}", w.wave);
        }
        // Урон работе почти весь приписан известному источнику: лучи босса определяются по снимкам.
        let other: i32 = a.pests.iter().filter(|p| p.kind == "other" || p.kind == "pest").map(|p| p.work_damage).sum();
        assert!(other * 10 <= lost.max(1), "неизвестный источник {other} из {lost}, партия {i}");
        assert!(a.cards.iter().map(|c| c.share).sum::<i32>() <= 100);
        assert!(a.cards.iter().any(|c| c.damage_blows + c.damage_abilities + c.damage_shots > 0), "партия {i}: карты ничего не сделали");
        assert_eq!(a.verdict.errors, report.errors());
        assert_eq!(a.verdict.outcome, if res.won { "won" } else { "lost" }, "партия {i}");
        assert!(!a.timeline.is_empty() && a.timeline.len() <= 901);
        assert!(!a.steps.is_empty());
    }
}

#[test]
fn a_clean_run_is_ok_and_a_broken_one_is_bad_with_an_explanation() {
    let (_, recs, report, _) = batch::play(2);
    let a = analyze(&recs, &report);
    assert_eq!(report.errors(), 0);
    assert!(matches!(a.verdict.level, Level::Ok | Level::Warn));
    assert!(a.explained.iter().all(|e| e.sev != defence_core::audit::Sev::Error));

    // Портим запись: у первого расчёта урона по вредителю меняем итог.
    let mut bad = recs.clone();
    let hit = bad.iter_mut().find_map(|r| match &mut r.body {
        Body::Calc(k) if matches!(k.to, Who::Pest(_)) => Some(k),
        _ => None,
    });
    hit.expect("расчёт").dealt += 7;
    let broken = defence_core::audit::audit(&bad);
    let a = analyze(&bad, &broken);
    assert_eq!(a.verdict.level, Level::Bad);
    let first = a.explained.first().expect("расшифровка");
    assert!(first.count > 0 && !first.title_ru.is_empty() && !first.meaning_en.is_empty());
    assert!(!first.title_ru.starts_with("Расхождение с правилами"), "{}", first.code);
}

#[test]
fn a_lost_run_explains_why() {
    // Среди первых партий есть проигранные: вывод «проиграна» называет волну и главного виновника.
    let found = (0..40u64).find_map(|i| {
        let (res, recs, report, _) = batch::play(i);
        (!res.won).then(|| analyze(&recs, &report))
    });
    let a = found.expect("проигранная партия");
    let lost = a.insights.iter().find(|x| x.code == "lost").expect("вывод «проиграна»");
    assert!(lost.wave.is_some());
    assert_eq!(lost.tone, "bad");
}
