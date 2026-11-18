//! Каждое число из `Balance` должно на что-то влиять: если число меняют, а ни одна
//! из партий не изменилась, число в движке не читается («мёртвая ручка»).
//! Тест долгий (сотни прогонов), поэтому запускается отдельно:
//! `cargo test --release --test knobs -- --ignored --nocapture`.

mod common;
use common::balance_digest;
use defence_core::balance::Balance;

/// Числа, которые партии из набора не задевают, и почему.
const UNREACHED: &[(&str, &str)] = &[
    ("coop.countPair", "совместная партия: числа coop читает только она; проверено в tests/coop.rs"),
    ("coop.countTrio", "то же"),
    ("coop.hpPair", "то же"),
    ("coop.hpTrio", "то же"),
    ("coop.hardHpPair", "то же"),
    ("coop.hardHpTrio", "то же"),
    ("coop.workPair", "то же"),
    ("coop.workTrio", "то же"),
    ("coop.reviveSteps", "то же"),
    ("coop.reviveRange", "то же"),
    ("coop.revivePercent", "то же"),
    ("coop.reviveDecay", "то же"),
    ("coop.giftWave", "то же"),
    ("coop.giftGame", "то же"),
    ("coop.dustPercent", "награды совместной партии считает сервер"),
    ("coop.xpPercent", "то же"),
    ("hard.xpPercent", "опыт карт начисляет сервер (`services/defence.rs`), движок опыта не считает; проверено в серверных тестах"),
    ("pests.vsMouseWood", "мышь бьёт работу, только когда карт нет; читается в `balance_calc::against_reads_the_numbers`"),
    ("pests.vsCatCeramic", "кот бьёт работу, только когда героя нет; там же"),
    ("boss.lastPhaseBeams", "боссы после первой волны ещё не введены"),
    ("boss.beamSpeed", "то же: лучи босса вне первой волны"),
    ("boss.saltReach", "бот на первой волне соль не ставит; проверено `salt_reach_reads_the_number` в tests/balance.rs"),
    ("heroes.revivePercent", "проверено `revived_cards_come_back_with_the_set_share` в tests/balance.rs"),
    ("lands.rugArmor", "проверено `rug_armor_reads_the_number` в tests/balance.rs"),
    ("effects.morePrice", "бот не нажимает «Другие варианты»; проверено в tests/choice.rs"),
    ("effects.moreStep", "то же"),
    ("effects.removeMax", "бот не убирает варианты; проверено `removing_is_limited` в tests/choice.rs"),
    ("effects.sellPercent", "бот ничего не продаёт; проверено `selling_gives_back_part_of_the_price…` в tests/choice.rs"),
    ("effects.retakePrice", "бот не возвращает очки; проверено `the_last_upgrade_can_be_taken_back_once` в tests/upgrades.rs"),
    ("effects.retakeStep", "то же"),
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
    ("upgrades.healStrongPercent", "бот лечит ранеными картами редко; проверено `heal_and_throw_numbers_are_read` в tests/upgrades.rs"),
    ("upgrades.healLowPercent", "то же"),
    ("upgrades.throwFarPercent", "бот бросает вблизи, дальше предела не метит; то же"),
    ("upgrades.healWidePercent", "бот не стоит так, чтобы круг шире достал до другой карты; проверено `quick_and_wide_numbers_are_read` в tests/upgrades.rs"),
    ("upgrades.slowQuickCut", "то же"),
    ("upgrades.shieldQuickCut", "то же"),
    ("upgrades.dashQuickCut", "то же"),
    ("upgrades.slowDeepPercent", "проверено `slow_depth_and_reflect_numbers_are_read` в tests/upgrades.rs"),
    ("upgrades.shieldReflectPercent", "то же"),
    ("upgrades.dashTwicePercent", "бот редко берёт цепочку до конца; проверено `combo_and_dash_numbers_are_read` в tests/upgrades.rs"),
    ("upgrades.shieldHealsPercent", "то же"),
    ("upgrades.dashHealsPercent", "то же"),
    ("upgrades.shieldKnock", "то же"),
    ("abilities.shotVolley", "по умолчанию выключено; проверено в tests/shots.rs"),
    ("abilities.shotPierce", "то же"),
    ("abilities.shotSlowSteps", "то же"),
    ("abilities.shotBounces", "по умолчанию выключено; проверено в tests/shots.rs"),
    ("abilities.shotChainJumps", "по умолчанию выключено; проверено в tests/shots.rs"),
    ("abilities.shotChainRadius", "по умолчанию выключено; проверено в tests/shots.rs"),
    ("abilities.shotChainPercent", "по умолчанию выключено; проверено в tests/shots.rs"),
    ("abilities.shotSplit", "по умолчанию выключено; проверено в tests/shots.rs"),
    ("abilities.shotSplitPercent", "по умолчанию выключено; проверено в tests/shots.rs"),
    ("abilities.shotBoomerang", "по умолчанию выключено; проверено в tests/shots.rs"),
    ("abilities.shotBlastRadius", "по умолчанию выключено; проверено в tests/shots.rs"),
    ("abilities.shotBlastPercent", "по умолчанию выключено; проверено в tests/shots.rs"),
    ("abilities.shotAccel", "по умолчанию выключено; проверено в tests/shots.rs"),
    ("abilities.shotKnock", "по умолчанию выключено; проверено в tests/shots.rs"),
    ("boss.quenchAim", "проверено `quench_aim_reads_the_number` в tests/balance.rs"),
    ("upgrades.dashWidePercent", "проверено `dash_shape_numbers_are_read` в tests/upgrades.rs"),
    ("upgrades.dashShieldPercent", "то же"),
    ("upgrades.dashSweepPercent", "то же"),
    ("upgrades.healQuickCut", "бот лечит редко; проверено `quick_and_wide_numbers_are_read` в tests/upgrades.rs"),
    ("upgrades.shieldStrongPercent", "бот не доходит до щита с этим улучшением; проверено `the_shield_upgrade_reads_its_number` в tests/upgrades.rs"),
    // Оружие: числа выстрела и действия читает `digest_weapons` (герой с оружием в руках); числа выпадения,
    // подбора, слотов, волны появления и цены бот не задевает (он не подбирает и не покупает).
    ("weapons.slots", "число слотов читают подбор и покупка; проверено `a_card_with_its_own_slot_count…` и `buying_is_refused_with_a_reason` в tests/weapons.rs"),
    ("weapons.dropSmall", "выпадение и подбор бот не использует; проверено `a_certain_drop_comes_from_a_dead_pest…` в tests/weapons.rs"),
    ("weapons.dropBig", "то же"),
    ("weapons.dropPity", "то же: `pity_makes_a_drop_come_sooner`"),
    ("weapons.dropPityMax", "то же"),
    ("weapons.dropLife", "то же: `a_weapon_left_alone_disappears`"),
    ("weapons.dropHold", "то же: `a_dropped_weapon_can_be_taken_back_after_the_hold`"),
    ("weapons.pickupReach", "то же: `touching_a_weapon_takes_it_into_a_free_slot`"),
    ("weapons.crossbowFrom", "волны появления читает выпадение и покупка; проверено `a_kind_stays_out_of_the_pool_until_its_wave` и `buying_is_refused_with_a_reason`"),
    ("weapons.shotgunFrom", "то же"),
    ("weapons.boomerangFrom", "то же"),
    ("weapons.iceFrom", "то же"),
    ("weapons.chainFrom", "то же"),
    ("weapons.potsFrom", "то же"),
    ("weapons.laserFrom", "то же"),
    ("weapons.minesFrom", "то же"),
    ("weapons.flameFrom", "то же"),
    ("weapons.ramFrom", "то же"),
    ("weapons.magnetFrom", "то же"),
    ("upgrades.shotVolleyPercent", "бот с оружием не берёт «Залп»; проверено `the_volley_upgrade_reads_its_percent_and_spread` в tests/shots.rs"),
    ("upgrades.shotVolleySpread", "то же"),
    ("pests.vsBeamCloth", "луч босса бьёт ткань только при работе из ткани и без отражения; читается в `balance_calc::against` вместе с `vsBeamResin` (проверено `against_reads_the_numbers` для соседних чисел)"),
    ("weapons.sellFoundPercent", "бот не продаёт найденное; проверено `a_found_weapon_sells_for_a_share_of_the_kind_price_by_charges_and_level` в tests/weapons.rs"),
    ("weapons.sellFoundLevel", "то же"),
    ("weapons.on", "в `digest_weapons` оружие включено всегда; выключенное проверено `weapons_do_nothing_while_the_number_is_zero` в tests/weapons.rs"),
    ("weapons.iceFrozen", "нужен посох на третьем уровне и два попадания подряд; проверено `an_ice_staff_slows_and_a_frozen_pest_takes_more`"),
    ("weapons.laserHeatMax", "бот не держит луч на одной цели дольше предела; проверено `the_laser_stops_heating_at_its_cap`"),
    ("weapons.ramKnock", "проверено `a_ram_rushes_through_pests_and_guards_the_card`"),
    ("weapons.ramShield", "то же"),
    ("weapons.magnetLootPull", "проверено `a_magnet_pulls_dust_and_pests_in`"),
    ("weapons.magnetSynergy", "проверено `the_magnet_makes_area_weapons_hit_harder`"),
    ("weapons.fireVsDamp", "проверено `fire_hurts_damp_twice_as_much`"),
    ("weapons.smallRare", "ступени выпадения бот не задевает; проверено `small_pests_never_drop_the_strong_tier_by_default` и `the_boss_drops_two_weapons…` в tests/weapons.rs"),
    ("weapons.smallStrong", "то же"),
    ("weapons.bigRare", "то же: `every_kind_can_drop_once_its_wave_comes`"),
    ("weapons.bigStrong", "то же"),
    ("weapons.bossStrong", "то же: `the_boss_drops_two_weapons_of_the_rare_or_strong_tier`"),
    ("weapons.boughtPercent", "в `digest_weapons` оружие найденное; проверено `a_bought_weapon_hits_softer_than_a_found_one` в tests/weapons.rs"),
    ("weapons.priceCrossbow", "цены читает покупка; проверено `buying_puts_a_weapon_in_a_slot_for_good` в tests/weapons.rs"),
    ("weapons.priceShotgun", "то же"),
    ("weapons.priceBoomerang", "то же"),
    ("weapons.priceIce", "то же"),
    ("weapons.priceChain", "то же"),
    ("weapons.pricePots", "то же"),
    ("weapons.priceLaser", "то же"),
    ("weapons.priceMines", "то же"),
    ("weapons.priceFlame", "то же"),
    ("weapons.priceRam", "то же"),
    ("weapons.priceMagnet", "то же"),
];

/// Числа группы `effects` читают расы и составы: партии с ними свои (у карт есть расы).
fn digest_effects(balance: &Balance) -> u64 {
    let mut total = 0u64;
    for size in 1..=3usize {
        for hard in [false, true] {
            for level in [1u8, 10] {
                for seed in 1..=5u64 {
                    let s = defence_core::Setup { balance: balance.clone(), ..common::setup_races(seed, size, level, hard) };
                    total = total.rotate_left(7) ^ common::bot_digest(&s) ^ common::fuzz_digest(&s).rotate_left(3);
                }
            }
        }
    }
    total
}

/// Числа группы `upgrades` читают улучшения карт.
fn digest_upgrades(balance: &Balance) -> u64 {
    let mut total = 0u64;
    for size in 1..=3usize {
        for level in [1u8, 10] {
            for seed in 1..=6u64 {
                let s = defence_core::Setup { balance: balance.clone(), ..common::setup_races(seed, size, level, false) };
                total = total.rotate_left(7) ^ common::bot_digest(&s) ^ common::fuzz_digest(&s).rotate_left(3);
            }
        }
    }
    total
}

/// Числа группы `weapons`: герой держит оружие каждого вида и уровня, бот играет партию.
fn digest_weapons(balance: &Balance) -> u64 {
    use defence_core::weapons::{self, Held};
    let mut total = 0u64;
    for kind in weapons::KINDS {
        for level in [1u8, 3] {
            for seed in 1..=2u64 {
                let mut setup = defence_core::Setup { balance: balance.clone(), ..common::setup_races(seed, 3, 3, false) };
                setup.balance.weapons.on = 1;
                let mut s = defence_core::new_game(&setup);
                let full = weapons::full_charges(&s, kind);
                for f in s.squad.iter_mut().take(2) {
                    f.weapons.push(Held { kind, level, charges: full, full, bought: false, wait: 0, heat: 0, aim: 0, paid: 0, lent: 0 });
                }
                let mut s = defence_core::begin_wave(s).0;
                for _ in 0..450 {
                    if s.phase != defence_core::Phase::Fighting {
                        break;
                    }
                    let input = defence_core::bot::input(&s);
                    s = defence_core::step(s, &input).0;
                }
                total = total.rotate_left(7) ^ common::digest_state(&s);
            }
        }
    }
    total
}

#[test]
#[ignore]
fn every_number_changes_something() {
    let base = balance_digest(&Balance::default());
    let base_effects = digest_effects(&Balance::default());
    let base_upgrades = digest_upgrades(&Balance::default());
    let base_weapons = digest_weapons(&Balance::default());
    let mut dead = Vec::new();
    for f in Balance::fields() {
        // Число меняют в обе стороны: одни числа заметны, когда их увеличили,
        // другие — когда уменьшили (предел, который иначе не достигается).
        let candidates = [(f.default * 2 + 1).clamp(f.hard.0, f.hard.1), (f.default / 2).clamp(f.hard.0, f.hard.1), f.soft.1.clamp(f.hard.0, f.hard.1), f.hard.0];
        let moved = candidates.into_iter().filter(|&to| to != f.default).any(|to| {
            let mut b = Balance::default();
            b.set(&f.path, to);
            if f.path.starts_with("effects.") {
                digest_effects(&b) != base_effects
            } else if f.path.starts_with("upgrades.") {
                digest_upgrades(&b) != base_upgrades
            } else if f.path.starts_with("weapons.") {
                digest_weapons(&b) != base_weapons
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
