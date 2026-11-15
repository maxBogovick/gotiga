//! Числа из `Balance` действительно управляют партией: меняют бой, попадают в
//! состояние при начале партии и остаются там, а плохие значения не ломают игру.

mod common;
use common::setup;
use defence_core::balance::Balance;
use defence_core::ground::{self, LandKind};
use defence_core::*;

fn with(path: &str, v: i32) -> Balance {
    let mut b = Balance::default();
    assert!(b.set(path, v), "нет числа {path}");
    b
}

fn game(seed: u64, balance: Balance) -> State {
    new_game(&Setup { balance, ..setup(seed, 3, 1, false) })
}

fn quiet(mut s: State) -> State {
    s = begin_wave(s).0;
    s.pests.clear();
    s.spawns.clear();
    s
}

fn pest(id: u32, kind: PestKind, x: i32, y: i32) -> Pest {
    Pest {
        id,
        kind,
        x,
        y,
        hp: 1000,
        max_hp: 1000,
        cooldown: 0,
        target: Target::Fighter(0),
        slow_left: 0,
        deep: 0,
        wx: 0,
        wy: 0,
        blocked: 0,
        drip: 90,
        life: 0,
        speed: 100,
        variant: 0,
        windup: 0,
        loot: 0,
        kx: 0,
        ky: 0,
    }
}

#[test]
fn numbers_are_copied_into_the_state_when_the_game_starts() {
    let s = game(1, with("boss.beamLife", 123));
    assert_eq!(s.balance.boss.beam_life, 123);
    // После начала партии настройки больше не участвуют: правит только состояние.
    let json = serde_json::to_string(&s).unwrap();
    let back: State = serde_json::from_str(&json).unwrap();
    assert_eq!(back.balance.boss.beam_life, 123);
}

#[test]
fn a_state_without_numbers_reads_the_defaults() {
    let s = game(1, Balance::default());
    let mut v = serde_json::to_value(&s).unwrap();
    v.as_object_mut().unwrap().remove("balance");
    let back: State = serde_json::from_value(v).unwrap();
    assert_eq!(*back.balance, Balance::default());
}

#[test]
fn partial_json_keeps_the_other_numbers() {
    let b: Balance = serde_json::from_str(r#"{"boss":{"intro":10},"pests":{"mouseHp":99}}"#).unwrap();
    assert_eq!((b.boss.intro, b.pests.mouse_hp), (10, 99));
    assert_eq!(b.boss.period_1, Balance::default().boss.period_1);
    assert_eq!(b.economy, Balance::default().economy);
}

#[test]
fn numbers_outside_the_hard_limits_are_pulled_back() {
    let s = game(1, with("pests.mouseSpeed", 0));
    assert_eq!(s.balance.pests.mouse_speed, 1, "скорость 0 остановила бы мышь навсегда");
    let s = game(1, with("pests.mouseHp", 9_999_999));
    assert!(s.balance.pests.mouse_hp <= 100_000);
}

#[test]
fn faster_mice_cover_more_ground() {
    let run = |speed: i32| {
        let mut s = quiet(game(2, with("pests.mouseSpeed", speed)));
        s.pests.push(pest(50, PestKind::Mouse, 600, 600));
        s.pests[0].target = Target::Work;
        for _ in 0..30 {
            s = step(s, &Input::default()).0;
        }
        let p = &s.pests[0];
        (f64::from(p.x - 600).powi(2) + f64::from(p.y - 600).powi(2)).sqrt() as i32
    };
    let (slow, fast) = (run(60), run(240));
    assert!(fast > slow * 3, "быстрая мышь прошла {fast}, медленная {slow}");
}

#[test]
fn boss_beam_pause_and_count_follow_the_numbers() {
    let first_beam = |b: Balance| {
        let mut s = game(3, b);
        s = quiet(s);
        s = step(s, &Input::default()).0;
        s.boss.as_ref().expect("босс вышел").next_beam
    };
    let base = first_beam(Balance::default());
    assert!(first_beam(with("boss.intro", 400)) > base + 200);
    assert!(first_beam(with("boss.period1", 500)) > base + 300);
}

#[test]
fn boss_health_share_and_pace_follow_the_numbers() {
    let hp = |b: Balance| {
        let mut s = game(3, b);
        s = quiet(s);
        s.squad.truncate(1);
        s = step(s, &Input::default()).0;
        s.pests.iter().find(|p| p.kind == PestKind::SunBoss).unwrap().hp
    };
    assert!(hp(with("boss.hpShareSolo", 100)) > hp(Balance::default()));
}

#[test]
fn hard_multipliers_are_baked_into_the_numbers() {
    let mut b = Balance::default();
    b.set("hard.speedPercent", 200);
    b.set("hard.pricePercent", 150);
    b.set("hard.beamRatePercent", 200);
    let normal = new_game(&Setup { balance: b.clone(), ..setup(1, 3, 1, false) });
    let hard = new_game(&Setup { balance: b, ..setup(1, 3, 1, true) });
    assert_eq!(normal.balance.pests.mouse_speed, 95);
    assert_eq!(hard.balance.pests.mouse_speed, 190);
    assert_eq!(hard.balance.economy.heal_price, normal.balance.economy.heal_price * 3 / 2);
    assert_eq!(hard.balance.boss.period_1, normal.balance.boss.period_1 / 2);
}

#[test]
fn hard_group_size_and_health_follow_the_numbers() {
    let groups = waves::built_in()[0].clone();
    let total = |g: &[waves::Group]| g.iter().map(|x| u32::from(x.count)).sum::<u32>();
    assert!(total(&waves::harder(&groups, 300)) > total(&waves::harder(&groups, 150)));
    let hp = |pct: i32| {
        let s = new_game(&Setup { balance: with("hard.hpPercent", pct), ..setup(1, 3, 1, true) });
        scaled_hp_of(&s, PestKind::Mouse)
    };
    assert!(hp(200) > hp(120));
}

fn scaled_hp_of(s: &State, kind: PestKind) -> i32 {
    let mut s = quiet(s.clone());
    s.spawns.push(Spawn::edge(1, kind, Side::Top, 100));
    let s = step(s, &Input::default()).0;
    s.pests[0].hp
}

#[test]
fn prices_and_dust_follow_the_numbers() {
    let mut b = Balance::default();
    b.set("economy.priceArmorAll", 3);
    b.set("economy.healPrice", 1);
    b.set("economy.waveDustBase", 50);
    let s = game(1, b);
    assert_eq!(s.balance.price(shop::Item::ArmorAll), 3);
    assert_eq!(s.balance.wave_dust(0), 50);
    assert_eq!(shop::catalog(&s.balance).heal, 1);
}

#[test]
fn ability_cooldown_follows_the_numbers() {
    let ready_after = |cd: i32| {
        let mut s = quiet(game(1, with("abilities.cooldownArea", cd)));
        let i = s.squad[0].actions.iter().position(|a| *a == Action::Area).unwrap();
        let press = [PRESS_ACT1, PRESS_ACT2, PRESS_ACT3][i];
        s = step(s, &Input { pressed: press, ..Input::default() }).0;
        s.squad[0].ready[i]
    };
    assert!(ready_after(300) > ready_after(60) + 150);
}

#[test]
fn revived_cards_come_back_with_the_set_share() {
    for (pct, want) in [(50, 50), (100, 100), (10, 10)] {
        let mut s = game(1, with("heroes.revivePercent", pct));
        s.squad[1].fallen = true;
        s.squad[1].hp = 0;
        let s = begin_wave(s).0;
        let f = &s.squad[1];
        assert!(!f.fallen);
        assert_eq!(f.hp, (f.max_hp * want / 100).max(1));
    }
}

#[test]
fn rug_armor_reads_the_number() {
    let hit_taken = |armor: i32| {
        let mut b = with("lands.rugArmor", armor);
        b.set("pests.mouseHit", 20);
        let mut s = new_game(&Setup { balance: b, unlocked_lands: vec![LandKind::Rug], ..setup(1, 3, 1, false) });
        s.land_picks = 1;
        let (hx, hy) = home(defence_core::Room::default(), 0);
        let (cx, cy) = ground::cell_of(defence_core::Room::default(), hx, hy);
        s = command(s, &Command::Place { land: LandKind::Rug, cx: cx as u8, cy: cy as u8 }).unwrap().0;
        s = quiet(s);
        s.squad[0].armor = 0;
        let (hx, hy) = home(defence_core::Room::default(), 0);
        s.pests.push(pest(70, PestKind::Mouse, hx + 300, hy));
        for _ in 0..(3 + WINDUP_STEPS) {
            let (next, ev) = step(s, &Input::default());
            s = next;
            for e in ev {
                if let Event::Hit { to: Who::Fighter(0), amount, .. } = e {
                    return amount;
                }
            }
        }
        panic!("мышь не ударила");
    };
    assert_eq!(hit_taken(0), 20);
    assert_eq!(hit_taken(5), 15);
}

#[test]
fn salt_reach_reads_the_number() {
    // Соль на клетке (6, 3) стоит рядом с работой: огонь гаснет, пока число её
    // дальности достаёт до работы, и не гаснет, когда его уменьшили.
    let put_out = |reach: i32| {
        let mut b = with("boss.saltReach", reach);
        b.set("boss.quenchSteps", 100_000);
        let s = new_game(&Setup { balance: b, unlocked_lands: vec![LandKind::Salt], ..setup(3, 3, 1, false) });
        let s = command(s, &Command::Place { land: LandKind::Salt, cx: 6, cy: 3 }).unwrap().0;
        let mut s = quiet(s);
        s.work.fire = 2;
        step(s, &Input::default()).0.work.fire == 0
    };
    assert!(put_out(2500));
    assert!(!put_out(0));
}

#[test]
fn land_limits_follow_the_numbers() {
    let mut s = new_game(&Setup { balance: with("lands.landsMax", 1), ..setup(1, 3, 1, false) });
    s.land_picks = 3;
    s = command(s, &Command::Place { land: LandKind::Tape, cx: 1, cy: 1 }).unwrap().0;
    assert_eq!(command(s, &Command::Place { land: LandKind::Tape, cx: 2, cy: 1 }).unwrap_err(), "cellTaken");
}

#[test]
fn light_state_leaves_the_numbers_out_and_the_full_one_keeps_them() {
    let s = game(1, with("boss.beamLife", 123));
    let full = serde_json::to_string(&s).unwrap();
    let light = defence_core::light(|| serde_json::to_string(&s).unwrap());
    assert!(full.contains("\"balance\"") && full.contains("\"beamLife\":123"));
    assert!(!light.contains("\"balance\""));
    assert!(light.len() + 3000 < full.len(), "лёгкая запись {} байт, полная {}", light.len(), full.len());
    // Лёгкий режим не залипает.
    assert!(serde_json::to_string(&s).unwrap().contains("\"balance\""));
}

/// Выгрузка описаний чисел для проверки формы админки без сервера:
/// `cargo test --test balance dump_fields -- --ignored --nocapture`.
#[test]
#[ignore]
fn dump_fields() {
    println!("FIELDS_JSON{}", serde_json::to_string(&Balance::fields()).unwrap());
    println!("BALANCE_JSON{}", serde_json::to_string(&Balance::default()).unwrap());
    println!("WAVES_JSON{}", serde_json::to_string(&waves::built_in()).unwrap());
}

#[test]
fn quench_aim_reads_the_number() {
    // Мышь в двух клетках от центра работы: гасит огонь, только если число допуска это позволяет.
    let fire_after = |aim: i32| {
        let mut b = with("boss.quenchAim", aim);
        b.set("boss.quenchReach", 5000);
        let s = new_game(&Setup { balance: b, ..setup(3, 3, 1, false) });
        let mut s = begin_wave(s).0;
        s.pests.clear();
        s.spawns = vec![Spawn::edge(99_999, PestKind::Mouse, Side::Top, 100)];
        s.work.fire = 2;
        let steps = s.balance.boss.quench_steps as usize * 2 + 5;
        for _ in 0..steps {
            s = step(s, &Input { aim_x: CENTER_X + 2000, aim_y: CENTER_Y, ..Default::default() }).0;
        }
        s.work.fire
    };
    assert_eq!(fire_after(3000), 0);
    assert!(fire_after(0) > 0);
}
