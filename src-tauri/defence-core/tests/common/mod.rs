//! Общее для снимков партий: отряд, игроки-боты и свёртка итога в число.

#![allow(dead_code)]

use defence_core::card::CardStats;
use defence_core::ground::LandKind;
use defence_core::balance::Balance;
use defence_core::*;

pub fn card(power: i32, health: i32, armor: i32, reach: i32, verb: &str) -> CardStats {
    CardStats { power, health, armor, ward: 1, reach, step: 1, verbs: if verb.is_empty() { vec![] } else { vec![verb.into()] }, race: String::new() }
}

pub fn squad(variant: u64, size: usize, level: u8) -> Vec<Member> {
    let mut cards = if variant % 2 == 0 {
        [card(5, 6, 2, 1, ""), card(4, 5, 0, 3, "slow"), card(3, 7, 0, 2, "heal")]
    } else {
        [card(4, 6, 1, 2, "shield"), card(6, 5, 0, 1, ""), card(3, 6, 0, 3, "damage")]
    };
    // Разный шаг карты: скорость карт не одна и та же.
    for (c, step) in cards.iter_mut().zip([1, 3, 6]) {
        c.step = step;
    }
    cards.into_iter().take(size).map(|stats| Member { stats, level, ..Default::default() }).collect()
}

pub fn setup(seed: u64, size: usize, level: u8, hard: bool) -> Setup {
    let material = [Material::Cloth, Material::Wood, Material::Ceramic, Material::Resin, Material::Metal][(seed % 5) as usize];
    Setup {
        seed,
        work: WorkSpec { health: 100, armor: 1, material },
        squad: squad(seed, size, level),
        hard,
        // Печать открыла всё: проверяются и закрытые предметы с землями.
        unlocked_items: vec![
            shop::Item::CatBell,
            shop::Item::Thorns,
            shop::Item::DustMagnet,
            shop::Item::Pierce,
        ],
        unlocked_lands: vec![LandKind::Mousetrap, LandKind::Rug],
        ..Default::default()
    }
}

/// То же, что `setup`, но у каждой карты своя раса.
pub fn setup_races(seed: u64, size: usize, level: u8, hard: bool) -> Setup {
    let mut s = setup(seed, size, level, hard);
    let races = ["people", "gnomes", "witches", "mages", "undead", "water"];
    // Каждый третий отряд — с двумя картами одной расы, чтобы сработал и этот бонус.
    let at = |k: usize| races[(seed as usize + k) % 6].to_string();
    let pick = if seed % 3 == 0 { [at(0), at(0), at(3)] } else { [at(0), at(2), at(4)] };
    for (i, m) in s.squad.iter_mut().enumerate() {
        m.stats.race = pick[i % 3].clone();
    }
    s
}

pub fn fnv(text: &str) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for b in text.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// Состояние без поля `balance` и без скорости у вредителей и выходов: они
/// появились позже снимка (скорость 100 % ничего не меняет).
pub fn digest_state(s: &State) -> u64 {
    let mut v = serde_json::to_value(s).unwrap();
    if let Some(o) = v.as_object_mut() {
        o.remove("balance");
        o.remove("stats");
        o.remove("workBase");
        o.remove("trace");
        for key in ["pests", "spawns"] {
            if let Some(list) = o.get_mut(key).and_then(|x| x.as_array_mut()) {
                for item in list {
                    if let Some(m) = item.as_object_mut() {
                        m.remove("speed");
                    }
                }
            }
        }
        if let Some(plan) = o.get_mut("plan").and_then(|x| x.as_array_mut()) {
            for wave in plan {
                for item in wave.as_array_mut().into_iter().flatten() {
                    if let Some(m) = item.as_object_mut() {
                        m.remove("speed");
                    }
                }
            }
        }
    }
    fnv(&v.to_string())
}

pub fn bot_digest(setup: &Setup) -> u64 {
    // В отчёт позже добавили профиль и пыль по волнам: игра от них не
    // менялась, поэтому в снимок идёт отчёт прежней формы (те же поля, тот же порядок).
    #[derive(serde::Serialize)]
    #[serde(rename_all = "camelCase")]
    struct OldWave {
        wave: u8,
        seconds: u32,
        work_hp: i32,
        lost: bool,
        boss_seconds: u32,
        reflections: u32,
        fire_peak: u8,
    }
    #[derive(serde::Serialize)]
    #[serde(rename_all = "camelCase")]
    struct Old {
        seed: u64,
        won: bool,
        cleared: u8,
        waves: Vec<OldWave>,
        harm: Vec<(String, i32)>,
    }
    let r = bot::run(setup);
    let old = Old {
        seed: r.seed,
        won: r.won,
        cleared: r.cleared,
        waves: r
            .waves
            .iter()
            .map(|w| OldWave {
                wave: w.wave,
                seconds: w.seconds,
                work_hp: w.work_hp,
                lost: w.lost,
                boss_seconds: w.boss_seconds,
                reflections: w.reflections,
                fire_peak: w.fire_peak,
            })
            .collect(),
        harm: r.harm.clone(),
    };
    fnv(&serde_json::to_string(&old).unwrap())
}

/// Случайный, но повторяемый игрок: нажимает всё подряд, в том числе способности,
/// и между волнами покупает, ставит земли и берёт улучшения.
pub fn fuzz_digest(setup: &Setup) -> u64 {
    let mut rng = setup.seed.wrapping_mul(7919).wrapping_add(13);
    let mut s = new_game(setup);
    let mut input;
    let mut guard = 0u32;
    loop {
        guard += 1;
        if guard > 400_000 {
            break;
        }
        match s.phase {
            Phase::Ready => {
                if rng::next(&mut rng) % 2 == 0 {
                    s = bot::between(s);
                    s = begin_wave(s).0;
                    continue;
                }
                let run = |s: State, cmd: Command| command(s.clone(), &cmd).map_or(s, |r| r.0);
                if !s.offer.is_empty() {
                    s = run(s, Command::Reward { index: (rng::next(&mut rng) % 3) as u8 });
                }
                for _ in 0..3 {
                    let n = s.squad.len().max(1) as u64;
                    let slot = (rng::next(&mut rng) % n) as u8;
                    s = run(s, Command::Pick { slot, index: (rng::next(&mut rng) % 3) as u8 });
                    let open = upgrades_open(&s, slot as usize);
                    if !open.is_empty() {
                        let up = open[(rng::next(&mut rng) % open.len() as u64) as usize];
                        s = run(s, Command::Take { slot, up });
                        s = run(s, Command::Free { slot, up });
                    }
                    if rng::next(&mut rng) % 4 == 0 {
                        s = run(s, Command::MoreUpgrades { slot });
                        s = run(s, Command::Retake { slot });
                    }
                }
                let kinds = [LandKind::Tape, LandKind::Lamp, LandKind::Salt, LandKind::Screen, LandKind::Mousetrap, LandKind::Rug];
                for _ in 0..3 {
                    let land = kinds[(rng::next(&mut rng) % 6) as usize];
                    let (cx, cy) = ((rng::next(&mut rng) % 16) as u8, (rng::next(&mut rng) % 10) as u8);
                    s = run(s, Command::Place { land, cx, cy });
                }
                s = run(s, Command::Repair);
                s = run(s, Command::Heal);
                if rng::next(&mut rng) % 3 == 0 && s.squad.len() > 1 {
                    s = run(s, Command::Replace { slot: 1, card: Member { stats: card(5, 6, 1, 2, "heal"), level: 1, ..Default::default() } });
                }
                for _ in 0..4 {
                    s = run(s, Command::Buy { index: (rng::next(&mut rng) % 4) as u8 });
                }
                s = begin_wave(s).0;
            }
            Phase::Fighting => {
                // Бот ведёт партию, но то и дело нажимает случайные способности,
                // ходит как попало и включает автоудар: так проходят все ветки.
                input = bot::input(&s);
                let r = rng::next(&mut rng);
                if r % 8 == 0 {
                    input.pressed = ((r >> 8) & 15) as u8;
                }
                if (s.tick / 45) % 5 == 4 {
                    input.held = (r >> 12 & 15) as u8;
                    input.aim_x = ((r >> 16) % 16_000) as i32;
                    input.aim_y = ((r >> 32) % 10_000) as i32;
                }
                input.auto = input.auto || r & 0x100 != 0;
                s = step(s, &input).0;
                if s.tick >= replay::MAX_WAVE_STEPS {
                    break;
                }
            }
            Phase::Won | Phase::Lost => break,
        }
    }
    if std::env::var("GOLDEN_WAVES").is_ok() { println!("волн пройдено {} фаза {:?} тик {}", s.wave, s.phase, s.tick); }
    digest_state(&s) ^ u64::from(s.wave)
}

/// Свёртка набора партий при числах `balance`: меняется, если хоть одно число
/// из набора на что-то влияет.
pub fn balance_digest(balance: &Balance) -> u64 {
    let mut total = 0u64;
    for size in 1..=3usize {
        for hard in [false, true] {
            for level in [1u8, 10] {
                for seed in 1..=5u64 {
                    let s = Setup { balance: balance.clone(), ..setup(seed, size, level, hard) };
                    total = total.rotate_left(7) ^ bot_digest(&s) ^ fuzz_digest(&s).rotate_left(3);
                }
            }
        }
    }
    total
}

pub fn all_digests() -> Vec<(String, u64)> {
    let mut out = Vec::new();
    for size in 1..=3usize {
        for hard in [false, true] {
            for level in [1u8, 10] {
                for seed in 1..=4u64 {
                    let s = setup(seed, size, level, hard);
                    out.push((format!("bot size={size} hard={hard} level={level} seed={seed}"), bot_digest(&s)));
                    out.push((format!("fuzz size={size} hard={hard} level={level} seed={seed}"), fuzz_digest(&s)));
                }
            }
        }
    }
    out
}

