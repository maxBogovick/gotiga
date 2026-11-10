//! Дерево улучшений версии 2: эффекты способностей, финалы, свойства рас,
//! «Вернуть очко», пороги ступеней (план роста, этап 2).

mod common;

use common::{card, setup_v2};
use defence_core::tree::{self, Fx, Upgrade};
use defence_core::*;

fn ready(level: u8) -> State {
    let mut s = new_game(&setup_v2(3, 3, level, false));
    s.phase = Phase::Ready;
    s.offer.clear();
    s.dust = 1000;
    for f in &mut s.squad {
        f.points = 9;
    }
    s
}

fn run(s: State, c: Command) -> Result<State, Refusal> {
    command(s, &c).map(|r| r.0)
}

#[test]
fn draft_has_an_effect_and_two_finishes_per_branch() {
    let (t, fin) = tree::draft2(&card(5, 6, 2, 1, ""));
    for b in 0..3 {
        assert!(matches!(t[b][2], Upgrade::Fx(_)), "ступень 3 — эффект");
        assert_ne!(fin[b][0], fin[b][1], "финалы различаются");
        assert_eq!(t[b][3], fin[b][0], "в дереве лежит первый финал");
    }
}

#[test]
fn steps_open_earlier_in_version_two() {
    let b = balance::Balance::default();
    assert_eq!(b.opened_for(3, true), 3);
    assert_eq!(b.opened_for(4, true), 4);
    assert_eq!(b.opened_for(3, false), 2);
    assert_eq!(b.opened_for(4, false), 3);
}

#[test]
fn the_fourth_step_is_a_choice_of_two() {
    let mut s = ready(4);
    for _ in 0..3 {
        s = run(s, Command::Upgrade { slot: 0, branch: 0 }).unwrap();
    }
    assert_eq!(run(s.clone(), Command::Upgrade { slot: 0, branch: 0 }).unwrap_err(), "chooseFinish");
    assert_eq!(run(s.clone(), Command::Finish { slot: 0, branch: 0, pick: 2 }).unwrap_err(), "noSuchFinish");
    assert_eq!(run(s.clone(), Command::Finish { slot: 0, branch: 1, pick: 0 }).unwrap_err(), "stepNotNext");
    let a = run(s.clone(), Command::Finish { slot: 0, branch: 0, pick: 0 }).unwrap();
    let b = run(s, Command::Finish { slot: 0, branch: 0, pick: 1 }).unwrap();
    assert_eq!(a.squad[0].finish[0], 1);
    assert_eq!(b.squad[0].finish[0], 2);
    assert_ne!(a.squad[0].fx, b.squad[0].fx, "разный финал — разные эффекты");
}

#[test]
fn a_finish_waits_for_the_level() {
    let mut s = ready(3);
    for _ in 0..3 {
        s = run(s, Command::Upgrade { slot: 0, branch: 0 }).unwrap();
    }
    assert_eq!(run(s, Command::Finish { slot: 0, branch: 0, pick: 0 }).unwrap_err(), "stepClosed");
}

#[test]
fn retake_gives_the_point_back_once_and_gets_dearer() {
    let mut s = ready(4);
    for _ in 0..3 {
        s = run(s, Command::Upgrade { slot: 0, branch: 0 }).unwrap();
    }
    s = run(s, Command::Finish { slot: 0, branch: 0, pick: 1 }).unwrap();
    let (points, dust) = (s.squad[0].points, s.dust);
    let price = balance::Balance::default().effects.retake_price;
    s = run(s, Command::Retake { slot: 0, branch: 0 }).unwrap();
    assert_eq!(s.squad[0].points, points + 1);
    assert_eq!(s.squad[0].taken[0], 3);
    assert_eq!(s.squad[0].finish[0], 0, "финал снят");
    assert_eq!(s.dust, dust - price);
    assert_eq!(run(s.clone(), Command::Retake { slot: 0, branch: 0 }).unwrap_err(), "retakenAlready");
    // Другой карте — по новой, дороже на шаг.
    s = run(s, Command::Upgrade { slot: 1, branch: 0 }).unwrap();
    let dust = s.dust;
    s = run(s, Command::Retake { slot: 1, branch: 0 }).unwrap();
    assert_eq!(s.dust, dust - price - balance::Balance::default().effects.retake_step);
}

#[test]
fn retake_needs_dust_and_a_step() {
    let mut s = ready(4);
    assert_eq!(run(s.clone(), Command::Retake { slot: 0, branch: 0 }).unwrap_err(), "nothingToTake");
    s = run(s, Command::Upgrade { slot: 0, branch: 0 }).unwrap();
    s.dust = 0;
    assert_eq!(run(s, Command::Retake { slot: 0, branch: 0 }).unwrap_err(), "noDust");
}

#[test]
fn race_trait_is_always_on() {
    let mut stats = card(5, 6, 2, 1, "");
    let plain = Member::v2(stats.clone(), 1);
    stats.race = "people".into();
    let people = Member::v2(stats.clone(), 1);
    stats.race = "gnomes".into();
    let gnomes = Member::v2(stats, 1);
    let mk = |m: Member| {
        let mut st = setup_v2(1, 1, 1, false);
        st.squad = vec![m];
        new_game(&st)
    };
    let (a, b, c) = (mk(plain), mk(people), mk(gnomes));
    assert!(b.squad[0].max_hp > a.squad[0].max_hp);
    assert!(c.squad[0].armor > a.squad[0].armor);
}

fn with_effect(fx: Fx) -> State {
    let mut s = ready(10);
    s.phase = Phase::Fighting;
    s.squad[0].fx = vec![fx];
    s
}

fn mouse(s: &mut State, x: i32, y: i32) -> usize {
    let id = s.next_id;
    s.next_id += 1;
    s.pests.push(Pest {
        id,
        kind: PestKind::Mouse,
        x,
        y,
        hp: 10_000,
        max_hp: 10_000,
        cooldown: 0,
        target: Target::Fighter(0),
        slow_left: 0,
        brittle: false,
        wx: 0,
        wy: 0,
        blocked: 0,
        drip: 0,
        life: 0,
        speed: 100,
    });
    s.pests.len() - 1
}

#[test]
fn area_knock_pushes_pests_away() {
    let mut s = with_effect(Fx::AreaKnock);
    let (fx, fy) = (s.squad[0].x, s.squad[0].y);
    s.squad[0].actions[1] = Action::Area;
    let i = mouse(&mut s, fx + 800, fy);
    let before = s.pests[i].x;
    let input = Input { pressed: PRESS_ACT2, aim_x: fx, aim_y: fy, ..Default::default() };
    let (s, _) = step(s, &input);
    assert!(s.pests[i].x > before + 500, "вредителя отбросило: {} → {}", before, s.pests[i].x);
}

#[test]
fn slow_brittle_pests_take_more_damage() {
    let hit = |brittle: bool| {
        let mut s = with_effect(Fx::SlowBrittle);
        let (fx, fy) = (s.squad[0].x, s.squad[0].y);
        s.squad[0].actions[1] = Action::Area;
        let i = mouse(&mut s, fx + 500, fy);
        s.pests[i].slow_left = 100;
        s.pests[i].brittle = brittle;
        let input = Input { pressed: PRESS_ACT2, aim_x: fx, aim_y: fy, ..Default::default() };
        let (s, _) = step(s, &input);
        10_000 - s.pests[i].hp
    };
    assert!(hit(true) > hit(false));
}

#[test]
fn heal_work_heals_the_work_too() {
    let mut s = with_effect(Fx::HealWork);
    s.squad[0].actions[2] = Action::Heal;
    s.squad[0].hp = 1;
    s.work.hp = 10;
    let (fx, fy) = (s.squad[0].x, s.squad[0].y);
    let input = Input { pressed: PRESS_ACT3, aim_x: fx, aim_y: fy, ..Default::default() };
    let (s, _) = step(s, &input);
    assert!(s.work.hp > 10);
}

#[test]
fn heavy_shot_hits_harder_and_waits_longer() {
    let go = |fx: Option<Fx>| {
        let mut s = ready(10);
        s.phase = Phase::Fighting;
        s.squad[0].actions[0] = Action::Shot;
        s.squad[0].fx = fx.into_iter().collect();
        let (x, y) = (s.squad[0].x, s.squad[0].y);
        let input = Input { pressed: PRESS_ACT1, aim_x: x + 4000, aim_y: y, ..Default::default() };
        let (s, _) = step(s, &input);
        (s.shots[0].damage, s.squad[0].ready[0])
    };
    let (plain_hit, plain_wait) = go(None);
    let (heavy_hit, heavy_wait) = go(Some(Fx::ShotHeavy));
    assert!(heavy_hit > plain_hit);
    assert!(heavy_wait > plain_wait);
}

#[test]
fn old_trees_still_work_as_before() {
    let mut st = common::setup(2, 3, 10, false);
    st.squad[0].finishes = None;
    let mut s = new_game(&st);
    s.phase = Phase::Ready;
    s.offer.clear();
    s.squad[0].points = 9;
    for _ in 0..4 {
        s = run(s, Command::Upgrade { slot: 0, branch: 0 }).unwrap();
    }
    assert_eq!(s.squad[0].taken[0], 4);
}

/// Таблица разброса для дерева версии 2: `cargo test --release --test tree2 --
/// --nocapture --ignored`.
#[test]
#[ignore]
fn profiles_with_version_two() {
    use defence_core::bot::{self, PROFILES};
    for (level, size) in [(1u8, 3usize), (10, 3), (10, 2)] {
        println!("\nдерево 2, уровень {level}, карт {size}");
        let mut rates = Vec::new();
        for profile in PROFILES {
            let (mut won, mut waves) = (0u32, 0u32);
            for seed in 1..=60u64 {
                let r = bot::run_with(&setup_v2(seed, size, level, false), profile);
                won += u32::from(r.won);
                waves += u32::from(r.cleared);
            }
            let rate = f64::from(won) * 100.0 / 60.0;
            rates.push(rate);
            println!("  {profile:?}: побед {won} ({rate:.0} %), в среднем волн {:.1}", f64::from(waves) / 60.0);
        }
        let (lo, hi) = rates.iter().fold((f64::MAX, f64::MIN), |(l, h), &r| (l.min(r), h.max(r)));
        println!("  разброс: {:.0} п. п.", hi - lo);
    }
}

// ── Числа эффектов читаются движком ─────────────────────────────────────
// Бот и случайный игрок не доходят до этих эффектов (`tests/knobs.rs` называет
// их исключениями), поэтому каждое число проверяется здесь: меняем число — и
// результат способности меняется.

fn with_balance(mut s: State, edit: impl Fn(&mut balance::Balance)) -> State {
    let mut b = (*s.balance).clone();
    edit(&mut b);
    s.balance = std::sync::Arc::new(b);
    s
}

fn press(s: State, key: u8) -> State {
    let (x, y) = (s.squad[0].x, s.squad[0].y);
    step(s, &Input { pressed: key, aim_x: x, aim_y: y, ..Default::default() }).0
}

#[test]
fn shield_numbers_change_the_shield() {
    let go = |edit: &dyn Fn(&mut balance::Balance), fx: Fx| {
        let mut s = with_effect(fx);
        s.squad[0].actions[2] = Action::Shield;
        let s = with_balance(s, |b| edit(b));
        let s = press(s, PRESS_ACT3);
        (s.squad[0].shield, s.squad[0].shield_left)
    };
    let plain = go(&|_| {}, Fx::ShieldLong);
    assert!(go(&|b| b.effects.shield_long_percent = 150, Fx::ShieldLong).1 > plain.1);
    let strong = go(&|_| {}, Fx::ShieldStrong);
    assert!(go(&|b| b.effects.shield_strong_percent = 150, Fx::ShieldStrong).0 > strong.0);
}

#[test]
fn heal_numbers_change_the_healing() {
    let low = |pct: i32| {
        let mut s = with_effect(Fx::HealLow);
        s.squad[0].actions[2] = Action::Heal;
        s.squad[0].hp = 1;
        let s = with_balance(s, |b| b.effects.heal_low_percent = pct);
        press(s, PRESS_ACT3).squad[0].hp
    };
    assert!(low(200) > low(0));
    let work = |pct: i32| {
        let mut s = with_effect(Fx::HealWork);
        s.squad[0].actions[2] = Action::Heal;
        s.squad[0].hp = 1;
        s.work.hp = 10;
        let s = with_balance(s, |b| b.effects.work_heal_percent = pct);
        press(s, PRESS_ACT3).work.hp
    };
    assert!(work(100) > work(0));
}

#[test]
fn slow_numbers_change_the_slowing() {
    let steps = |pct: i32| {
        let mut s = with_effect(Fx::SlowLong);
        s.squad[0].actions[2] = Action::Slow;
        let (x, y) = (s.squad[0].x, s.squad[0].y);
        let i = mouse(&mut s, x + 300, y);
        let s = with_balance(s, |b| b.effects.slow_long_percent = pct);
        press(s, PRESS_ACT3).pests[i].slow_left
    };
    assert!(steps(150) > steps(0));
    let hit = |pct: i32| {
        let mut s = with_effect(Fx::SlowBrittle);
        let (x, y) = (s.squad[0].x, s.squad[0].y);
        s.squad[0].actions[1] = Action::Area;
        let i = mouse(&mut s, x + 400, y);
        s.pests[i].slow_left = 100;
        s.pests[i].brittle = true;
        let s = with_balance(s, |b| b.effects.brittle_percent = pct);
        let s = press(s, PRESS_ACT2);
        10_000 - s.pests[i].hp
    };
    assert!(hit(100) > hit(0));
}

#[test]
fn reflect_number_hurts_the_attacker() {
    let hp = |pct: i32| {
        let mut s = with_effect(Fx::ShieldReflect);
        s.squad[0].shield = 500;
        s.squad[0].shield_left = 300;
        s.squad[0].cooldown = 10_000;
        let (x, y) = (s.squad[0].x, s.squad[0].y);
        let i = mouse(&mut s, x + 100, y);
        s.pests[i].target = Target::Fighter(0);
        let mut s = with_balance(s, |b| b.effects.reflect_percent = pct);
        for _ in 0..90 {
            s = step(s, &Input::default()).0;
        }
        s.pests.get(i).map_or(0, |p| p.hp)
    };
    assert!(hp(100) < hp(0), "щит вернул урон: {} против {}", hp(100), hp(0));
}
