//! Каждое число из `Balance` должно на что-то влиять: если число меняют, а ни одна
//! из партий не изменилась, число в движке не читается («мёртвая ручка»).
//! Тест долгий (сотни прогонов), поэтому запускается отдельно:
//! `cargo test --release --test knobs -- --ignored --nocapture`.

mod common;
use common::balance_digest;
use defence_core::balance::Balance;

/// Числа, которые партии из набора не задевают, и почему.
const UNREACHED: &[(&str, &str)] = &[
    ("pests.vsMouseWood", "мышь бьёт работу, только когда карт нет; читается в `balance_calc::against_reads_the_numbers`"),
    ("pests.vsCatCeramic", "кот бьёт работу, только когда героя нет; там же"),
    ("boss.lastPhaseBeams", "боссы после первой волны ещё не введены"),
    ("boss.beamSpeed", "то же: лучи босса вне первой волны"),
    ("heroes.revivePercent", "проверено `revived_cards_come_back_with_the_set_share` в tests/balance.rs"),
    ("lands.rugArmor", "проверено `rug_armor_reads_the_number` в tests/balance.rs"),
    ("effects.morePrice", "бот не нажимает «Другие варианты»; проверено в tests/choice.rs"),
    ("effects.moreStep", "то же"),
    ("effects.removeMax", "бот не убирает варианты; проверено `removing_is_limited` в tests/choice.rs"),
    ("effects.sellPercent", "бот ничего не продаёт; проверено `selling_gives_back_part_of_the_price…` в tests/choice.rs"),
    ("effects.retakePrice", "бот не возвращает очки; проверено в tests/tree2.rs"),
    ("effects.retakeStep", "то же"),
    ("effects.reflectPercent", "бот не доходит до щита с отражением; проверено `reflect_number_hurts_the_attacker` в tests/tree2.rs"),
    ("effects.healLowPercent", "проверено `heal_numbers_change_the_healing` в tests/tree2.rs"),
    ("effects.workHealPercent", "то же"),
    ("effects.brittlePercent", "проверено `slow_numbers_change_the_slowing` в tests/tree2.rs"),
    ("effects.slowLongPercent", "то же"),
    ("effects.shieldLongPercent", "проверено `shield_numbers_change_the_shield` в tests/tree2.rs"),
    ("effects.shieldStrongPercent", "то же"),
    ("effects.endlessWaves", "бот в обычных партиях не играет бесконечные; проверено в tests/endless.rs"),
    ("effects.endlessCountStep", "то же"),
    ("effects.endlessHpStep", "то же"),
    ("effects.endlessHitStep", "то же"),
    ("effects.condMicePercent", "условия партии проверены `every_condition_changes_the_game_it_says` в tests/endless.rs"),
    ("effects.condMiceDustPercent", "то же"),
    ("effects.condBeamRatePercent", "то же"),
    ("effects.condWorkHealthPercent", "то же"),
    ("effects.condSwarmPercent", "то же"),
    ("effects.condSwarmDustPercent", "то же"),
    ("effects.condFrailCardPercent", "то же"),
    ("effects.condFrailWorkPercent", "то же"),
    ("effects.condExtraPoints", "проверено `no_lands_gives_an_extra_point_after_a_wave`"),
    ("upgrades.comboNeed", "сочетания бот берёт редко; проверено `the_combo_threshold_reads_the_number` в tests/upgrades.rs"),
    ("upgrades.stickyWaveSteps", "то же: `sticky_combos_slow_what_they_touch` в tests/upgrades.rs"),
    ("upgrades.stickyTrailSteps", "то же"),
    ("upgrades.slowingShotSteps", "то же: `shot_upgrades_pierce_and_slow`"),
    ("upgrades.shieldStrongPercent", "бот не доходит до щита с этим улучшением; проверено `the_shield_upgrade_reads_its_number` в tests/upgrades.rs"),
    ("effects.vsDangerPercent", "бот не берёт эту ступень; проверено `the_danger_step_hits_what_hurts_this_material` в tests/team.rs"),
];

/// Числа группы `effects` читают карты с деревом версии 2: партии с ними свои.
fn digest_v2(balance: &Balance) -> u64 {
    let mut total = 0u64;
    for size in 1..=3usize {
        for hard in [false, true] {
            for level in [1u8, 10] {
                for seed in 1..=5u64 {
                    let s = defence_core::Setup { balance: balance.clone(), ..common::setup_v2(seed, size, level, hard) };
                    total = total.rotate_left(7) ^ common::bot_digest(&s) ^ common::fuzz_digest(&s).rotate_left(3);
                }
            }
        }
    }
    total
}

/// Числа группы `upgrades` читают карты с улучшениями версии 3.
fn digest_v3(balance: &Balance) -> u64 {
    let mut total = 0u64;
    for size in 1..=3usize {
        for level in [1u8, 10] {
            for seed in 1..=6u64 {
                let s = defence_core::Setup { balance: balance.clone(), ..common::setup_v3(seed, size, level, false) };
                total = total.rotate_left(7) ^ common::bot_digest(&s) ^ common::fuzz_digest(&s).rotate_left(3);
            }
        }
    }
    total
}

#[test]
#[ignore]
fn every_number_changes_something() {
    let base = balance_digest(&Balance::default());
    let base_v2 = digest_v2(&Balance::default());
    let base_v3 = digest_v3(&Balance::default());
    let mut dead = Vec::new();
    for f in Balance::fields() {
        // Число меняют в обе стороны: одни числа заметны, когда их увеличили,
        // другие — когда уменьшили (предел, который иначе не достигается).
        let candidates = [(f.default * 2 + 1).clamp(f.hard.0, f.hard.1), (f.default / 2).clamp(f.hard.0, f.hard.1), f.soft.1.clamp(f.hard.0, f.hard.1), f.hard.0];
        let moved = candidates.into_iter().filter(|&to| to != f.default).any(|to| {
            let mut b = Balance::default();
            b.set(&f.path, to);
            if f.path.starts_with("effects.") {
                digest_v2(&b) != base_v2
            } else if f.path.starts_with("upgrades.") {
                digest_v3(&b) != base_v3
            } else {
                balance_digest(&b) != base
            }
        });
        if !moved && !UNREACHED.iter().any(|(p, _)| *p == f.path) {
            dead.push(f.path.clone());
        }
    }
    println!("не влияют: {dead:?}");
    assert!(dead.is_empty(), "числа не читаются движком: {dead:?}");
}
