//! Свойства выстрела из чисел баланса: рикошет, цепь, осколки, бумеранг, взрыв,
//! разгон, толчок. По умолчанию все выключены (нули), поэтому партии прежние.

mod common;

use common::setup_races;
use defence_core::*;
use std::sync::Arc;

fn arena(knobs: &[(&str, i32)]) -> State {
    let mut s = new_game(&setup_races(3, 3, 4, false));
    s.phase = Phase::Fighting;
    s.pests.clear();
    s.spawns.clear();
    s.boss_called = true;
    s.squad[0].actions = [Action::Shot, Action::Area, Action::Dash];
    let b = Arc::make_mut(&mut s.balance);
    for (k, v) in knobs {
        assert!(b.set(k, *v), "нет числа {k}");
    }
    // Далёкая неподвижная мышь: волна не кончается и выстрелы не стираются.
    dummy(&mut s, -7000, -5000);
    s
}

/// Неподвижная мышь с большим запасом здоровья в `dx`, `dy` от героя.
fn dummy(s: &mut State, dx: i32, dy: i32) -> usize {
    let (x, y) = (s.squad[0].x + dx, s.squad[0].y + dy);
    let id = s.next_id;
    s.next_id += 1;
    s.pests.push(Pest {
        id,
        kind: PestKind::Mouse,
        x,
        y,
        hp: 100_000,
        max_hp: 100_000,
        cooldown: 0,
        target: Target::Fighter(0),
        slow_left: 0,
        deep: 0,
        wx: 0,
        wy: 0,
        blocked: 0,
        drip: 0,
        life: 0,
        speed: 0,
        variant: 0,
        windup: 0,
        loot: 0,
        kx: 0,
        ky: 0,
    });
    s.pests.len() - 1
}

/// Выстрел вправо вдоль строки героя, затем `n` шагов; события собираются.
fn fire_and_run(mut s: State, n: usize) -> (State, Vec<Event>) {
    let (x, y) = (s.squad[0].x, s.squad[0].y);
    let mut all = Vec::new();
    for k in 0..n {
        let pressed = if k == 0 { PRESS_ACT1 } else { 0 };
        let (next, ev) = step(s, &Input { pressed, aim_x: x + 4000, aim_y: y, ..Default::default() });
        s = next;
        all.extend(ev);
    }
    (s, all)
}

fn fx_count(ev: &[Event], kind: ShotFxKind) -> usize {
    ev.iter().filter(|e| matches!(e, Event::ShotFx { kind: k, .. } if *k == kind)).count()
}

#[test]
fn defaults_have_none_of_the_new_properties() {
    let mut s = arena(&[]);
    dummy(&mut s, 2000, 0);
    let (s, ev) = fire_and_run(s, 30);
    assert!(!ev.iter().any(|e| matches!(e, Event::ShotFx { .. })));
    assert!(s.shots.iter().all(|sh| !sh.frag && !sh.back));
}

#[test]
fn a_shot_bounces_off_the_wall_the_set_number_of_times() {
    let s = arena(&[("abilities.shotBounces", 2), ("abilities.shotLife", 200)]);
    let (s, ev) = fire_and_run(s, 120);
    assert_eq!(fx_count(&ev, ShotFxKind::Ricochet), 2, "две стены — два отражения");
    assert!(s.shots.iter().all(|sh| sh.bounces == 0), "отражения кончились");
    let plain = arena(&[("abilities.shotLife", 200)]);
    let (plain, ev) = fire_and_run(plain, 120);
    assert_eq!(fx_count(&ev, ShotFxKind::Ricochet), 0);
    assert!(plain.shots.is_empty(), "без рикошета вылетевший выстрел пропадает");
}

#[test]
fn damage_jumps_along_a_chain_and_weakens() {
    let mut s = arena(&[("abilities.shotChainJumps", 2)]);
    let a = dummy(&mut s, 2000, 0);
    let b = dummy(&mut s, 2000, 1500);
    let c = dummy(&mut s, 2000, 3000);
    let (s, ev) = fire_and_run(s, 12);
    let lost = |i: usize| 100_000 - s.pests[i].hp;
    assert!(lost(a) > 0 && lost(b) > 0 && lost(c) > 0, "задеты все трое: {} {} {}", lost(a), lost(b), lost(c));
    assert!(lost(a) > lost(b) && lost(b) > lost(c), "каждый прыжок слабее");
    assert_eq!(fx_count(&ev, ShotFxKind::Chain), 2);
}

#[test]
fn a_hit_splits_into_fragments_that_do_not_split_again() {
    let mut s = arena(&[("abilities.shotSplit", 3)]);
    dummy(&mut s, 2000, 0);
    let (s, ev) = fire_and_run(s, 8);
    assert_eq!(fx_count(&ev, ShotFxKind::Split), 1, "раскалывается один раз");
    assert_eq!(s.shots.iter().filter(|sh| sh.frag).count(), 3);
    assert!(s.shots.iter().all(|sh| sh.damage < 1000), "осколок слабее выстрела");
}

#[test]
fn a_boomerang_turns_and_comes_back_to_the_card() {
    let s = arena(&[("abilities.shotBoomerang", 1)]);
    let (s, ev) = fire_and_run(s, 40);
    assert!(fx_count(&ev, ShotFxKind::Return) >= 1, "повернул");
    let mut s = s;
    for _ in 0..40 {
        s = step(s, &Input::default()).0;
    }
    assert!(s.shots.is_empty(), "вернулся к карте и пропал");
}

#[test]
fn a_boomerang_turns_after_the_first_hit() {
    let mut s = arena(&[("abilities.shotBoomerang", 1)]);
    let a = dummy(&mut s, 2000, 0);
    let (s, ev) = fire_and_run(s, 6);
    assert!(100_000 - s.pests[a].hp > 0);
    assert_eq!(fx_count(&ev, ShotFxKind::Return), 1);
    assert!(s.shots.iter().any(|sh| sh.back));
}

#[test]
fn a_hit_explodes_around_the_point() {
    let mut s = arena(&[("abilities.shotBlastRadius", 1500)]);
    let a = dummy(&mut s, 2000, 0);
    let near = dummy(&mut s, 2000, 1000);
    let (s, ev) = fire_and_run(s, 8);
    assert!(100_000 - s.pests[a].hp > 0);
    assert!(100_000 - s.pests[near].hp > 0, "взрыв достал соседа, мимо которого выстрел прошёл");
    assert_eq!(fx_count(&ev, ShotFxKind::Blast), 1);
}

#[test]
fn acceleration_changes_the_speed_each_step() {
    let speed = |accel: i32| {
        let s = arena(&[("abilities.shotAccel", accel), ("abilities.shotLife", 100)]);
        let (s, _) = fire_and_run(s, 6);
        let sh = &s.shots[0];
        ((sh.vx as i64).pow(2) + (sh.vy as i64).pow(2)).isqrt()
    };
    assert!(speed(10) > speed(0) && speed(0) > speed(-10));
}

#[test]
fn a_hit_pushes_the_pest_along_the_shot() {
    let push = |knock: i32| {
        let mut s = arena(&[("abilities.shotKnock", knock)]);
        let a = dummy(&mut s, 2000, 0);
        let x0 = s.pests[a].x;
        let (s, _) = fire_and_run(s, 14);
        s.pests[a].x - x0
    };
    assert!(push(1500) > push(0), "толчок сдвигает попавшего вперёд");
}

#[test]
fn volley_pierce_and_slow_come_from_the_numbers() {
    let first = |knobs: &[(&str, i32)]| fire_and_run(arena(knobs), 1).0.shots;
    assert_eq!(first(&[]).len(), 1);
    assert_eq!(first(&[("abilities.shotVolley", 3)]).len(), 4, "добавочные выстрелы веером");
    assert!(first(&[("abilities.shotPierce", 3)])[0].pierce >= 3);
    assert!(first(&[("abilities.shotSlowSteps", 60)])[0].slow >= 60);
    let mut s = arena(&[("abilities.shotPierce", 2)]);
    let a = dummy(&mut s, 2000, 0);
    let b = dummy(&mut s, 3500, 0);
    let (s, _) = fire_and_run(s, 12);
    assert!(100_000 - s.pests[a].hp > 0 && 100_000 - s.pests[b].hp > 0, "насквозь: задеты оба");
}

#[test]
fn a_card_shoots_by_its_own_build_while_others_keep_the_shared_numbers() {
    // Общие числа: цепи нет. У героя своя сборка: цепь на два прыжка и свой отскок.
    let mut s = arena(&[]);
    s.squad[0].card.shot.insert("shotChainJumps".to_owned(), 2);
    s.squad[0].card.shot.insert("cooldownShot".to_owned(), 11);
    let a = dummy(&mut s, 2000, 0);
    let b = dummy(&mut s, 2000, 1500);
    let (s, ev) = fire_and_run(s, 12);
    assert!(100_000 - s.pests[a].hp > 0 && 100_000 - s.pests[b].hp > 0, "цепь из сборки сработала");
    assert_eq!(fx_count(&ev, ShotFxKind::Chain), 1);
    // Перезарядка из сборки (11) намного короче общей (60).
    let mut own = arena(&[]);
    own.squad[0].card.shot.insert("cooldownShot".to_owned(), 11);
    let (own, _) = fire_and_run(own, 2);
    let (shared, _) = fire_and_run(arena(&[]), 2);
    assert!(own.squad[0].ready[0] < 20 && shared.squad[0].ready[0] > 40, "{} против {}", own.squad[0].ready[0], shared.squad[0].ready[0]);
}

#[test]
fn a_build_survives_the_state_round_trip_and_unknown_keys_are_ignored() {
    let mut s = arena(&[]);
    s.squad[0].card.shot.insert("shotSpeed".to_owned(), 777);
    let text = serde_json::to_string(&s).unwrap();
    let back: State = serde_json::from_str(&text).unwrap();
    assert_eq!(back.squad[0].card.shot.get("shotSpeed"), Some(&777));
    let mut dirty = std::collections::BTreeMap::new();
    dirty.insert("mouseHp".to_owned(), 1);
    dirty.insert("shotSpeed".to_owned(), i32::MAX);
    let clean = shot_build::clean(&dirty);
    assert_eq!(clean.len(), 1);
    assert!(clean["shotSpeed"] < i32::MAX);
}

#[test]
fn auto_fire_range_follows_the_cards_own_shot_numbers() {
    let presses = |s: &State, dx: i32| {
        let mut s = s.clone();
        s.squad[0].ready = [0; 3];
        let i = dummy(&mut s, dx, 0);
        auto_presses(&s, s.pests[i].x, s.pests[i].y) & PRESS_ACT1 != 0
    };
    // Общие числа: 9,6 клетки полёта минус широкое попадание — 9000, как было.
    let shared = arena(&[]);
    assert!(presses(&shared, 8800), "в 8,8 клетки общий выстрел достаёт");
    assert!(!presses(&shared, 9300), "дальше 9 клеток общий выстрел не идёт");
    // Долгий полёт в сборке: карта стреляет и по цели в 12 клетках.
    let mut long = arena(&[]);
    long.squad[0].card.shot.insert("shotLife".to_owned(), 40);
    assert!(presses(&long, 12000));
    // Короткий полёт: по цели в 5 клетках сборка уже не стреляет, общий выстрел — да.
    let mut short = arena(&[]);
    short.squad[0].card.shot.insert("shotLife".to_owned(), 10);
    assert!(presses(&shared, 5000));
    assert!(!presses(&short, 5000), "выстрел сборки до цели не долетит");
}

#[test]
fn the_volley_upgrade_reads_its_percent_and_spread() {
    use defence_core::upgrades::Up;
    let volley = |knobs: &[(&str, i32)]| {
        let mut s = arena(knobs);
        s.squad[0].ups = vec![Up::ShotVolley];
        fire_and_run(s, 1).0.shots
    };
    let base = volley(&[]);
    assert_eq!(base.len(), 2, "один добавочный выстрел за ранг");
    let strong = volley(&[("upgrades.shotVolleyPercent", 100)]);
    let weak = volley(&[("upgrades.shotVolleyPercent", 20)]);
    assert!(strong[1].damage > weak[1].damage, "процент урона добавочного читается");
    let wide = volley(&[("upgrades.shotVolleySpread", 40)]);
    let narrow = volley(&[("upgrades.shotVolleySpread", 5)]);
    assert!(wide[1].vy.abs() > narrow[1].vy.abs(), "разброс веера читается");
}
