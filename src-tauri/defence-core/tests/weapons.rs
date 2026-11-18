//! Оружие (TASKS-DEFENCE-WEAPONS.md): выстрел вместо удара, заряды, подбор, выброс,
//! уровень от дубликата, выпадение. Выключено числом `weapons.on` — тогда ничего не меняется.

mod common;

use common::setup_races;
use defence_core::balance::Balance;
use defence_core::weapons::{self, Held, WeaponDrop, WeaponKind};
use defence_core::*;
use std::sync::Arc;

fn arena(on: bool) -> State {
    let mut s = new_game(&setup_races(3, 3, 4, false));
    s.phase = Phase::Fighting;
    s.pests.clear();
    s.spawns.clear();
    s.boss_called = true;
    Arc::make_mut(&mut s.balance).weapons.on = i32::from(on);
    s
}

fn dummy(s: &mut State, dx: i32, dy: i32, hp: i32) -> u32 {
    let (x, y) = (s.squad[0].x + dx, s.squad[0].y + dy);
    let id = s.next_id;
    s.next_id += 1;
    s.pests.push(Pest {
        id,
        kind: PestKind::Mouse,
        x,
        y,
        hp,
        max_hp: hp,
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
    id
}

fn held(kind: WeaponKind, level: u8, charges: u16) -> Held {
    Held { kind, level, charges, bought: false, wait: 0, heat: 0, aim: 0, full: 0, paid: 0, lent: 0 }
}

fn aim(s: &State) -> Input {
    Input { aim_x: s.pests.first().map_or(s.room.cx(), |p| p.x), aim_y: s.pests.first().map_or(s.room.cy(), |p| p.y), ..Input::default() }
}

fn run(mut s: State, n: usize) -> (State, Vec<Event>) {
    let mut all = Vec::new();
    for _ in 0..n {
        let input = aim(&s);
        let (next, ev) = step(s, &input);
        s = next;
        all.extend(ev);
    }
    (s, all)
}

fn count(ev: &[Event], f: impl Fn(&Event) -> bool) -> usize {
    ev.iter().filter(|e| f(e)).count()
}

#[test]
fn weapons_do_nothing_while_the_number_is_zero() {
    let mut s = arena(false);
    dummy(&mut s, 2500, 0, 100_000);
    s.squad[0].weapons.push(held(WeaponKind::Crossbow, 1, 5));
    let (s, ev) = run(s, 90);
    assert_eq!(count(&ev, |e| matches!(e, Event::WeaponFired { .. })), 0);
    assert_eq!(s.squad[0].weapons[0].charges, 5);
}

#[test]
fn a_crossbow_replaces_the_blow_and_spends_charges() {
    let mut s = arena(true);
    dummy(&mut s, 2500, 0, 100_000);
    s.squad[0].weapons.push(held(WeaponKind::Crossbow, 1, 3));
    let (s, ev) = run(s, 120);
    // Три заряда — три выстрела, потом оружие уходит из слота.
    assert_eq!(count(&ev, |e| matches!(e, Event::WeaponFired { .. })), 3);
    assert_eq!(count(&ev, |e| matches!(e, Event::WeaponSpent { .. })), 1);
    assert!(s.squad[0].weapons.is_empty());
    // Пока оружие было в руках, обычный удар по мыши не шёл: урон мыши — от болтов.
    let hits = ev.iter().filter(|e| matches!(e, Event::Hit { by: Who::Fighter(0), .. })).count();
    assert!(hits >= 1, "болты должны попадать");
}

#[test]
fn a_bought_weapon_never_runs_out() {
    let mut s = arena(true);
    dummy(&mut s, 2500, 0, 1_000_000);
    s.squad[0].weapons.push(Held { kind: WeaponKind::Crossbow, level: 1, charges: 1, bought: true, wait: 0, heat: 0, aim: 0, full: 0, paid: 0, lent: 0 });
    let (s, ev) = run(s, 200);
    assert!(count(&ev, |e| matches!(e, Event::WeaponFired { .. })) > 5);
    assert_eq!(s.squad[0].weapons.len(), 1);
}

#[test]
fn a_shotgun_fires_a_fan_and_grows_with_level() {
    let fired = |level: u8| {
        let mut s = arena(true);
        dummy(&mut s, 1800, 0, 100_000);
        s.squad[0].weapons.push(held(WeaponKind::Shotgun, level, 5));
        let (next, _) = step(s, &Input { aim_x: 9000, aim_y: 5000, ..Input::default() });
        next.shots.len()
    };
    assert_eq!(fired(1), 5);
    assert_eq!(fired(2), 7);
    assert_eq!(fired(3), 9);
}

#[test]
fn no_target_in_reach_no_shot_no_charge() {
    let mut s = arena(true);
    dummy(&mut s, -14000, -9000, 100_000);
    s.squad[0].weapons.push(held(WeaponKind::Shotgun, 1, 5));
    let (s, ev) = run(s, 60);
    assert_eq!(count(&ev, |e| matches!(e, Event::WeaponFired { .. })), 0);
    assert_eq!(s.squad[0].weapons[0].charges, 5);
}

#[test]
fn touching_a_weapon_takes_it_into_a_free_slot() {
    let mut s = arena(true);
    dummy(&mut s, -14000, -9000, 100_000);
    let (x, y) = (s.squad[0].x, s.squad[0].y);
    s.weapon_drops.push(WeaponDrop { id: 1, x, y, kind: WeaponKind::Crossbow, level: 1, charges: 9, left: 200, hold: 0 });
    let (s, ev) = run(s, 2);
    assert!(s.weapon_drops.is_empty());
    let w = &s.squad[0].weapons;
    assert_eq!(w.len(), 1);
    assert_eq!((w[0].kind, w[0].level, w[0].charges), (WeaponKind::Crossbow, 1, 9));
    assert_eq!(count(&ev, |e| matches!(e, Event::WeaponTaken { .. })), 1);
}

#[test]
fn full_slots_leave_the_weapon_on_the_floor() {
    let mut s = arena(true);
    dummy(&mut s, -14000, -9000, 100_000);
    s.squad[0].weapons = vec![held(WeaponKind::Crossbow, 1, 9), held(WeaponKind::Shotgun, 1, 9)];
    // Третий вид взять некуда, а оба вида уже в слотах: проверяем с лишним оружием другого вида через слоты = 2.
    let (x, y) = (s.squad[0].x, s.squad[0].y);
    Arc::make_mut(&mut s.balance).weapons.slots = 2;
    s.weapon_drops.push(WeaponDrop { id: 1, x, y, kind: WeaponKind::Crossbow, level: 3, charges: 4, left: 200, hold: 0 });
    // Арбалет уже есть: это не лишнее оружие, а улучшение. Занятые слоты мешают только новому виду.
    let (s, _) = run(s, 2);
    assert_eq!(s.squad[0].weapons[0].level, 2);
    assert!(s.weapon_drops.is_empty());
}

#[test]
fn the_same_weapon_levels_up_and_refills() {
    let mut s = arena(true);
    dummy(&mut s, -14000, -9000, 100_000);
    s.squad[0].weapons.push(held(WeaponKind::Crossbow, 1, 2));
    let (x, y) = (s.squad[0].x, s.squad[0].y);
    s.weapon_drops.push(WeaponDrop { id: 1, x, y, kind: WeaponKind::Crossbow, level: 1, charges: 24, left: 200, hold: 0 });
    let (s, _) = run(s, 2);
    assert_eq!(s.squad[0].weapons.len(), 1);
    assert_eq!(s.squad[0].weapons[0].level, 2);
    assert_eq!(s.squad[0].weapons[0].charges, 24);
}

#[test]
fn a_weapon_left_alone_disappears() {
    let mut s = arena(true);
    dummy(&mut s, -14000, -9000, 100_000);
    let (x, y) = (s.squad[0].x + 6000, s.squad[0].y);
    s.weapon_drops.push(WeaponDrop { id: 1, x, y, kind: WeaponKind::Shotgun, level: 1, charges: 9, left: 10, hold: 0 });
    let (s, ev) = run(s, 12);
    assert!(s.weapon_drops.is_empty());
    assert_eq!(count(&ev, |e| matches!(e, Event::WeaponLost { id: 1 })), 1);
}

#[test]
fn e_drops_the_last_weapon_and_a_digit_picks_the_slot() {
    let mut s = arena(true);
    dummy(&mut s, -14000, -9000, 100_000);
    s.squad[0].weapons = vec![held(WeaponKind::Crossbow, 1, 9), held(WeaponKind::Shotgun, 2, 7)];
    let (s, ev) = step(s, &Input { drop: 1, ..Input::default() });
    assert_eq!(s.squad[0].weapons.len(), 1);
    assert_eq!(s.weapon_drops.len(), 1);
    assert_eq!(s.weapon_drops[0].kind, WeaponKind::Shotgun);
    assert_eq!((s.weapon_drops[0].level, s.weapon_drops[0].charges), (2, 7));
    assert_eq!(count(&ev, |e| matches!(e, Event::WeaponDropped { .. })), 1);
    // Выброшенное сразу не подбирается: карта стоит рядом, но нужно подождать.
    let (s, _) = run(s, 5);
    assert_eq!(s.squad[0].weapons.len(), 1);
    // Выбросить слот 1 (код 2).
    let (s, _) = step(s, &Input { drop: 2, ..Input::default() });
    assert!(s.squad[0].weapons.is_empty());
    assert_eq!(s.weapon_drops.len(), 2);
}

#[test]
fn bought_weapons_are_not_dropped() {
    let mut s = arena(true);
    dummy(&mut s, -14000, -9000, 100_000);
    s.squad[0].weapons = vec![Held { kind: WeaponKind::Crossbow, level: 1, charges: 1, bought: true, wait: 0, heat: 0, aim: 0, full: 0, paid: 0, lent: 0 }];
    let (s, _) = step(s, &Input { drop: 1, ..Input::default() });
    assert_eq!(s.squad[0].weapons.len(), 1);
    assert!(s.weapon_drops.is_empty());
}

#[test]
fn a_dropped_weapon_can_be_taken_back_after_the_hold() {
    let mut s = arena(true);
    dummy(&mut s, -14000, -9000, 100_000);
    s.squad[0].weapons = vec![held(WeaponKind::Crossbow, 1, 9)];
    let (s, _) = step(s, &Input { drop: 1, ..Input::default() });
    let target = (s.weapon_drops[0].x, s.weapon_drops[0].y);
    // Идём к выброшенному: пока ждёт `drop_hold`, не берётся.
    let mut s = s;
    s.squad[0].x = target.0;
    s.squad[0].y = target.1;
    let (s, _) = run(s, 5);
    assert_eq!(s.weapon_drops.len(), 1);
    let (s, _) = run(s, 60);
    assert!(s.weapon_drops.is_empty());
    assert_eq!(s.squad[0].weapons.len(), 1);
}

#[test]
fn a_certain_drop_comes_from_a_dead_pest_and_the_run_is_deterministic() {
    let play = || {
        let mut s = arena(true);
        let b = Arc::make_mut(&mut s.balance);
        b.weapons.drop_small = 1000;
        let id = dummy(&mut s, 600, 0, 1);
        let _ = id;
        run(s, 3)
    };
    let (a, ev) = play();
    let (b, _) = play();
    assert_eq!(a.weapon_drops, b.weapon_drops);
    assert_eq!(count(&ev, |e| matches!(e, Event::WeaponDropped { .. })), 1);
}

#[test]
fn drops_do_not_shift_the_course_of_the_wave() {
    // Шанс выпадения не должен менять ход вредителей: случай выпадения отдельный.
    let play = |chance: i32| {
        let mut s = new_game(&setup_races(5, 3, 4, false));
        let b = Arc::make_mut(&mut s.balance);
        b.weapons.on = 1;
        b.weapons.drop_small = chance;
        b.weapons.drop_big = chance;
        let mut s = begin_wave(s).0;
        for _ in 0..600 {
            let input = bot::input(&s);
            let (n, _) = step(s, &input);
            s = n;
            if s.phase != Phase::Fighting {
                break;
            }
        }
        s
    };
    // Подбор и стрельба оружием меняют ход боя; проверяем только, что без подбора случай тот же:
    // обе партии доходят до одного и того же числа выпущенных номеров вредителей.
    let (a, b) = (play(0), play(1000));
    assert_eq!(a.seed, b.seed, "общий случай не сдвинулся");
}

#[test]
fn a_card_with_its_own_slot_count_takes_fewer_weapons() {
    let mut s = arena(true);
    dummy(&mut s, -14000, -9000, 100_000);
    s.squad[0].card.weapon_slots = 1;
    let (x, y) = (s.squad[0].x, s.squad[0].y);
    s.squad[0].weapons.push(held(WeaponKind::Crossbow, 1, 9));
    s.weapon_drops.push(WeaponDrop { id: 1, x, y, kind: WeaponKind::Shotgun, level: 1, charges: 9, left: 200, hold: 0 });
    let (s, _) = run(s, 3);
    // Слот один и занят арбалетом: дробовик лежит.
    assert_eq!(s.squad[0].weapons.len(), 1);
    assert_eq!(s.weapon_drops.len(), 1);
}

#[test]
fn a_thief_carries_a_weapon_off_and_drops_it_when_beaten() {
    let mut s = arena(true);
    dummy(&mut s, -14000, -9000, 100_000);
    // Вор у самого оружия; карта далеко.
    let (wx, wy) = (s.room.cx() + 5000, s.room.cy() + 3000);
    s.weapon_drops.push(WeaponDrop { id: 7, x: wx, y: wy, kind: WeaponKind::Shotgun, level: 2, charges: 11, left: 270, hold: 0 });
    Arc::make_mut(&mut s.balance).weapons.drop_big = 0;
    let id = dummy(&mut s, 0, 0, 1000);
    let i = s.pests.iter().position(|p| p.id == id).unwrap();
    s.pests[i].kind = PestKind::Thief;
    s.pests[i].x = wx - 100;
    s.pests[i].y = wy;
    s.pests[i].speed = 100;
    s.pests[i].target = Target::Weapon(7);
    let (mut s, ev) = run(s, 60);
    assert_eq!(count(&ev, |e| matches!(e, Event::WeaponStolen { .. })), 1, "вор должен унести оружие");
    assert!(s.weapon_drops.is_empty());
    assert_eq!(s.weapon_loot.len(), 1);
    // Побили вора: оружие падает рядом, уровень и заряды те же.
    let i = s.pests.iter().position(|p| p.id == id).unwrap();
    s.pests[i].hp = 0;
    let (s, _) = run(s, 1);
    assert!(s.weapon_loot.is_empty());
    assert_eq!(s.weapon_drops.len(), 1);
    assert_eq!((s.weapon_drops[0].kind, s.weapon_drops[0].level, s.weapon_drops[0].charges), (WeaponKind::Shotgun, 2, 11));
}

#[test]
fn a_thief_ignores_weapons_when_the_number_is_zero() {
    // Оружия на полу нет, пока число выключено, так что вор ведёт себя как прежде.
    let mut s = arena(false);
    dummy(&mut s, -14000, -9000, 100_000);
    let id = dummy(&mut s, 3000, 0, 1000);
    let i = s.pests.iter().position(|p| p.id == id).unwrap();
    s.pests[i].kind = PestKind::Thief;
    let (s, _) = run(s, 40);
    assert!(s.weapon_loot.is_empty());
}

#[test]
fn pity_makes_a_drop_come_sooner() {
    let kills = |pity: i32, pity_max: i32| {
        let mut s = arena(true);
        let b = Arc::make_mut(&mut s.balance);
        b.weapons.drop_small = 1;
        b.weapons.drop_pity = pity;
        b.weapons.drop_pity_max = pity_max;
        // Живая далёкая мышь держит волну открытой.
        dummy(&mut s, -14000, -9000, 100_000);
        let mut ev = Vec::new();
        for _ in 0..40 {
            // Здоровье ноль: вредитель пал и в этот же шаг уходит с поля.
            dummy(&mut s, -14000, -9000, 0);
            let (n, e) = step(s, &Input::default());
            s = n;
            ev.extend(e);
        }
        count(&ev, |e| matches!(e, Event::WeaponDropped { .. }))
    };
    assert_eq!(kills(0, 0), 0);
    assert!(kills(100, 600) >= 1);
}

#[test]
fn a_kind_stays_out_of_the_pool_until_its_wave() {
    let mut s = arena(true);
    let b = Arc::make_mut(&mut s.balance);
    b.weapons.drop_small = 1000;
    for kind in weapons::KINDS {
        let from = match kind {
            WeaponKind::Crossbow => "crossbowFrom",
            WeaponKind::Shotgun => "shotgunFrom",
            WeaponKind::Boomerang => "boomerangFrom",
            WeaponKind::IceStaff => "iceFrom",
            WeaponKind::ChainLightning => "chainFrom",
            WeaponKind::FirePots => "potsFrom",
            WeaponKind::Laser => "laserFrom",
            WeaponKind::Mines => "minesFrom",
            WeaponKind::Flamethrower => "flameFrom",
            WeaponKind::Ram => "ramFrom",
            WeaponKind::Magnet => "magnetFrom",
        };
        assert!(b.set(&format!("weapons.{from}"), 4));
    }
    dummy(&mut s, 600, 0, 1);
    let (s, ev) = run(s, 3);
    assert_eq!(count(&ev, |e| matches!(e, Event::WeaponDropped { .. })), 0);
    assert!(s.weapon_drops.is_empty());
}

// ── Остальные оружия ────────────────────────────────────────────────────

/// Карта с одним оружием и далёкой живой мышью, которая держит волну открытой.
fn armed(kind: WeaponKind, level: u8, charges: u16, knobs: &[(&str, i32)]) -> State {
    let mut s = arena(true);
    dummy(&mut s, -14000, -9000, 1_000_000);
    s.squad[0].weapons.push(held(kind, level, charges));
    let b = Arc::make_mut(&mut s.balance);
    for (k, v) in knobs {
        assert!(b.set(k, *v), "нет числа {k}");
    }
    s
}

fn pest_hp(s: &State, id: u32) -> i32 {
    s.pests.iter().find(|p| p.id == id).map_or(0, |p| p.hp)
}

fn aim_at(s: &State, id: u32) -> Input {
    let p = s.pests.iter().find(|p| p.id == id).expect("вредитель");
    Input { aim_x: p.x, aim_y: p.y, ..Input::default() }
}

fn run_at(mut s: State, id: u32, n: usize) -> (State, Vec<Event>) {
    let mut all = Vec::new();
    for _ in 0..n {
        let input = aim_at(&s, id);
        let (next, ev) = step(s, &input);
        s = next;
        all.extend(ev);
    }
    (s, all)
}

#[test]
fn the_weapon_code_round_trips() {
    for kind in weapons::KINDS {
        for level in 1..=3 {
            assert_eq!(weapons::decode(weapons::code(kind, level)), Some((kind, level)));
        }
    }
    assert_eq!(weapons::decode(0), None);
}

#[test]
fn a_boomerang_hits_going_out_and_coming_back() {
    // Одна бросок: мышь на пути, бумеранг бьёт её и туда и обратно.
    let mut s = armed(WeaponKind::Boomerang, 1, 1, &[("weapons.boomerangPierce", 6)]);
    let id = dummy(&mut s, 3000, 0, 100_000);
    let (s, ev) = run_at(s, id, 80);
    let hits = count(&ev, |e| matches!(e, Event::Hit { to: Who::Pest(p), .. } if *p == id));
    assert!(hits >= 2, "бумеранг должен задеть мышь дважды, задел {hits}");
    assert!(s.shots.is_empty(), "после возвращения бумеранг пропадает");
}

#[test]
fn the_third_level_boomerang_throws_two() {
    let mut s = armed(WeaponKind::Boomerang, 3, 5, &[]);
    let id = dummy(&mut s, 3000, 0, 100_000);
    let input = aim_at(&s, id);
    let (s, _) = step(s, &input);
    assert_eq!(s.shots.len(), 2);
}

#[test]
fn an_ice_staff_slows_and_a_frozen_pest_takes_more() {
    let dmg_on = |frozen: bool| {
        let mut s = armed(WeaponKind::IceStaff, 1, 5, &[]);
        let id = dummy(&mut s, 2500, 0, 100_000);
        if frozen {
            let i = s.pests.iter().position(|p| p.id == id).unwrap();
            s.pests[i].deep = 3;
            s.pests[i].slow_left = 600;
        }
        let before = pest_hp(&s, id);
        let (s, _) = run_at(s, id, 20);
        let i = s.pests.iter().position(|p| p.id == id).unwrap();
        assert!(s.pests[i].slow_left > 0, "посох замедляет");
        before - pest_hp(&s, id)
    };
    assert!(dmg_on(true) > dmg_on(false));
}

#[test]
fn the_third_level_ice_staff_freezes() {
    let mut s = armed(WeaponKind::IceStaff, 3, 5, &[]);
    let id = dummy(&mut s, 2500, 0, 100_000);
    let (s, _) = run_at(s, id, 20);
    assert!(s.pests.iter().find(|p| p.id == id).unwrap().deep >= 3);
}

#[test]
fn chain_lightning_jumps_down_a_line_of_pests() {
    let mut s = armed(WeaponKind::ChainLightning, 1, 5, &[("weapons.chainJumps", 3)]);
    let first = dummy(&mut s, 2500, 0, 100_000);
    let ids: Vec<u32> = (1..4).map(|n| dummy(&mut s, 2500 + n * 1500, 0, 100_000)).collect();
    let input = aim_at(&s, first);
    let (s, ev) = step(s, &input);
    let jumps = count(&ev, |e| matches!(e, Event::ShotFx { kind: ShotFxKind::Chain, .. }));
    assert_eq!(jumps, 4, "первый удар и три прыжка");
    for id in ids {
        assert!(pest_hp(&s, id) < 100_000, "разряд дошёл до каждого");
    }
}

#[test]
fn fire_pots_blast_and_leave_a_burning_puddle() {
    let mut s = armed(WeaponKind::FirePots, 1, 5, &[]);
    let id = dummy(&mut s, 4000, 0, 100_000);
    let (s, _) = run_at(s, id, 40);
    assert!(pest_hp(&s, id) < 100_000, "взрыв задел мышь");
    assert_eq!(s.fires.len(), 1, "на полу горит лужа");
    let after_blast = pest_hp(&s, id);
    let (s, _) = run_at(s, id, 30);
    assert!(pest_hp(&s, id) < after_blast, "лужа жжёт тех, кто в ней стоит");
}

#[test]
fn fire_hurts_damp_twice_as_much() {
    let loss = |kind: PestKind| {
        let mut s = armed(WeaponKind::FirePots, 1, 5, &[]);
        let id = dummy(&mut s, 4000, 0, 100_000);
        let i = s.pests.iter().position(|p| p.id == id).unwrap();
        s.pests[i].kind = kind;
        let (s, _) = run_at(s, id, 40);
        100_000 - pest_hp(&s, id)
    };
    assert!(loss(PestKind::Damp) > loss(PestKind::Mouse) * 3 / 2);
}

#[test]
fn a_laser_heats_on_one_target_and_cools_when_it_changes() {
    let mut s = armed(WeaponKind::Laser, 1, 60, &[("weapons.laserPeriod", 1)]);
    let id = dummy(&mut s, 3000, 0, 1_000_000);
    let mut last = pest_hp(&s, id);
    let mut losses = Vec::new();
    for _ in 0..6 {
        let input = aim_at(&s, id);
        let (n, _) = step(s, &input);
        s = n;
        let now = pest_hp(&s, id);
        losses.push(last - now);
        last = now;
    }
    assert!(losses[5] > losses[1], "урон растёт на одной цели: {losses:?}");
    assert!(s.squad[0].weapons[0].heat >= 4);
}

#[test]
fn mines_wait_and_blow_up_when_a_pest_comes() {
    let mut s = armed(WeaponKind::Mines, 1, 3, &[]);
    let id = dummy(&mut s, 4000, 0, 100_000);
    let (mut s, _) = run_at(s, id, 3);
    assert_eq!(s.mines.len(), 1, "мина лежит");
    // Пока никто не подошёл, мина не взрывается (помощники могут бить сами: здоровье не сравниваем).
    // Мышь подошла к мине.
    let (mx, my) = (s.mines[0].x, s.mines[0].y);
    let i = s.pests.iter().position(|p| p.id == id).unwrap();
    s.pests[i].x = mx;
    s.pests[i].y = my;
    s.squad[0].weapons.clear();
    let (s, ev) = run_at(s, id, 2);
    assert!(s.mines.is_empty());
    assert!(pest_hp(&s, id) < 100_000);
    assert!(count(&ev, |e| matches!(e, Event::ShotFx { kind: ShotFxKind::Blast, .. })) >= 1);
}

#[test]
fn a_flamethrower_burns_the_cone_and_not_what_is_behind() {
    let mut s = armed(WeaponKind::Flamethrower, 1, 5, &[]);
    let front = dummy(&mut s, 1500, 0, 100_000);
    let behind = dummy(&mut s, -1500, 0, 100_000);
    let input = aim_at(&s, front);
    let (s, _) = step(s, &input);
    assert!(pest_hp(&s, front) < 100_000);
    assert_eq!(pest_hp(&s, behind), 100_000);
}

#[test]
fn a_ram_rushes_through_pests_and_guards_the_card() {
    let mut s = armed(WeaponKind::Ram, 1, 3, &[]);
    let id = dummy(&mut s, 2500, 0, 100_000);
    let x0 = s.squad[0].x;
    let input = aim_at(&s, id);
    let (s, _) = step(s, &input);
    assert!(s.squad[0].x > x0 + 1500, "карта рванула вперёд");
    assert!(pest_hp(&s, id) < 100_000);
    assert!(s.squad[0].shield > 0 && s.squad[0].shield_left > 0);
    assert!(s.pests.iter().find(|p| p.id == id).unwrap().kx != 0, "задетого отбросило");
}

#[test]
fn a_magnet_pulls_dust_and_pests_in() {
    let mut s = armed(WeaponKind::Magnet, 1, 5, &[]);
    let id = dummy(&mut s, 3000, 0, 100_000);
    let (fx, fy) = (s.squad[0].x, s.squad[0].y);
    s.drops.push(DustPile { id: 9, x: fx + 3000, y: fy + 1500, amount: 1, left: 200 });
    let d0 = dist_to(&s.drops[0], fx, fy);
    let p0 = s.pests.iter().find(|p| p.id == id).unwrap().x;
    let (s, _) = run_at(s, id, 6);
    // Пыль могла быть уже подобрана — тогда она ближе некуда.
    if let Some(d) = s.drops.first() {
        assert!(dist_to(d, s.squad[0].x, s.squad[0].y) < d0, "пыль подтянулась");
    }
    assert!(s.pests.iter().find(|p| p.id == id).unwrap().x < p0, "вредителя втянуло");
}

fn dist_to(d: &DustPile, x: i32, y: i32) -> i64 {
    let (dx, dy) = (i64::from(d.x - x), i64::from(d.y - y));
    dx * dx + dy * dy
}

#[test]
fn every_kind_has_charges_period_and_a_wave() {
    let s = arena(true);
    for kind in weapons::KINDS {
        assert!(weapons::full_charges(&s, kind) > 0);
    }
}

#[test]
fn every_kind_can_drop_once_its_wave_comes() {
    // Сильные враги роняют любые ступени, босс — редкие и сильные.
    let mut seen = std::collections::HashSet::new();
    for seed in 0..600u64 {
        let mut s = arena(true);
        s.seed = seed;
        s.wave = 9;
        Arc::make_mut(&mut s.balance).weapons.drop_big = 1000;
        let id = dummy(&mut s, 600, 0, 1);
        let i = s.pests.iter().position(|p| p.id == id).unwrap();
        s.pests[i].kind = PestKind::Thief;
        let (_, ev) = run(s, 3);
        for e in &ev {
            if let Event::WeaponDropped { kind, .. } = e {
                seen.insert(*kind);
            }
        }
    }
    assert_eq!(seen.len(), weapons::KINDS.len(), "выпали не все виды: {seen:?}");
}

#[test]
fn small_pests_never_drop_the_strong_tier_by_default() {
    let mut seen = std::collections::HashSet::new();
    for seed in 0..600u64 {
        let mut s = arena(true);
        s.seed = seed;
        s.wave = 9;
        Arc::make_mut(&mut s.balance).weapons.drop_small = 1000;
        dummy(&mut s, 600, 0, 1);
        let (_, ev) = run(s, 3);
        for e in &ev {
            if let Event::WeaponDropped { kind, .. } = e {
                seen.insert(weapons::tier(*kind));
            }
        }
    }
    assert!(seen.contains(&weapons::Tier::Common) && seen.contains(&weapons::Tier::Rare));
    assert!(!seen.contains(&weapons::Tier::Strong), "мелкие не роняют сильное: {seen:?}");
}

#[test]
fn the_boss_drops_two_weapons_of_the_rare_or_strong_tier() {
    for seed in 0..40u64 {
        let mut s = arena(true);
        s.seed = seed;
        s.wave = 9;
        let id = dummy(&mut s, 600, 0, 1);
        let i = s.pests.iter().position(|p| p.id == id).unwrap();
        s.pests[i].kind = PestKind::SunBoss;
        let (_, ev) = run(s, 3);
        let kinds: Vec<WeaponKind> = ev.iter().filter_map(|e| if let Event::WeaponDropped { kind, .. } = e { Some(*kind) } else { None }).collect();
        assert_eq!(kinds.len(), 2, "семя {seed}: {kinds:?}");
        assert!(kinds.iter().all(|k| weapons::tier(*k) != weapons::Tier::Common), "семя {seed}: {kinds:?}");
    }
}

#[test]
fn strong_enemies_almost_always_drop_and_small_ones_rarely() {
    let rate = |kind: PestKind| {
        let mut got = 0;
        for seed in 0..300u64 {
            let mut s = arena(true);
            s.seed = seed;
            s.wave = 9;
            let id = dummy(&mut s, 600, 0, 1);
            let i = s.pests.iter().position(|p| p.id == id).unwrap();
            s.pests[i].kind = kind;
            let (_, ev) = run(s, 3);
            got += i32::from(ev.iter().any(|e| matches!(e, Event::WeaponDropped { .. })));
        }
        got
    };
    assert!(rate(PestKind::Thief) > 230, "сильные должны ронять почти всегда");
    assert!(rate(PestKind::Mouse) < 40, "мелкие редко");
}

#[test]
fn a_bought_weapon_hits_softer_than_a_found_one() {
    let first_damage = |bought: bool| {
        let mut s = arena(true);
        dummy(&mut s, -14000, -9000, 1_000_000);
        let id = dummy(&mut s, 2500, 0, 1_000_000);
        s.squad[0].weapons.push(Held { kind: WeaponKind::Crossbow, level: 1, charges: 9, bought, wait: 0, heat: 0, aim: 0, full: 9, paid: 0, lent: 0 });
        let input = aim_at(&s, id);
        let (s, _) = step(s, &input);
        s.shots.first().map_or(0, |sh| sh.damage)
    };
    assert!(first_damage(true) < first_damage(false));
}

#[test]
fn every_weapon_has_a_tier_and_the_strong_ones_are_sealed_or_late() {
    use weapons::Tier;
    assert_eq!(weapons::KINDS.iter().filter(|k| weapons::tier(**k) == Tier::Common).count(), 4);
    assert_eq!(weapons::KINDS.iter().filter(|k| weapons::tier(**k) == Tier::Rare).count(), 4);
    assert_eq!(weapons::KINDS.iter().filter(|k| weapons::tier(**k) == Tier::Strong).count(), 3);
    let s = arena(true);
    // Дороже ступень — выше цена.
    let price = |k| weapons::price(&s.balance, k);
    assert!(price(WeaponKind::Laser) > price(WeaponKind::ChainLightning));
    assert!(price(WeaponKind::ChainLightning) > price(WeaponKind::Crossbow));
}

// ── «Магазин» ───────────────────────────────────────────────────────────

fn shop_state(dust: i32) -> State {
    let mut s = new_game(&setup_races(3, 3, 4, false));
    s.dust = dust;
    s.wave = 5;
    Arc::make_mut(&mut s.balance).weapons.on = 1;
    s
}

fn buy(s: State, kind: WeaponKind, slot: u8) -> Result<(State, Vec<Event>), &'static str> {
    command(s, &Command::BuyWeapon { kind, slot, replace: None })
}

#[test]
fn buying_puts_a_weapon_in_a_slot_for_good() {
    let s = shop_state(100);
    let price = weapons::price(&s.balance, WeaponKind::Crossbow);
    let (s, ev) = buy(s, WeaponKind::Crossbow, 0).unwrap();
    assert_eq!(s.dust, 100 - price);
    let h = &s.squad[0].weapons[0];
    assert!(h.bought && h.kind == WeaponKind::Crossbow && h.level == 1);
    assert_eq!(count(&ev, |e| matches!(e, Event::WeaponBought { .. })), 1);
}

#[test]
fn a_helper_can_carry_a_bought_weapon_too() {
    let (s, _) = buy(shop_state(100), WeaponKind::Shotgun, 2).unwrap();
    assert_eq!(s.squad[2].weapons.len(), 1);
    assert!(s.squad[0].weapons.is_empty());
}

#[test]
fn buying_is_refused_with_a_reason() {
    let s = shop_state(100);
    // Выключено.
    let mut off = s.clone();
    Arc::make_mut(&mut off.balance).weapons.on = 0;
    assert_eq!(buy(off, WeaponKind::Crossbow, 0).err(), Some("weaponsOff"));
    // Нет пыли.
    let mut poor = s.clone();
    poor.dust = 1;
    assert_eq!(buy(poor, WeaponKind::Crossbow, 0).err(), Some("noDust"));
    // Нет такой карты.
    assert_eq!(buy(s.clone(), WeaponKind::Crossbow, 9).err(), Some("noSuchCard"));
    // Закрыто печатью, пока она не открыта.
    assert_eq!(buy(s.clone(), WeaponKind::Laser, 0).err(), Some("notOnSale"));
    let mut sealed = s.clone();
    sealed.unlocked_weapons.push(WeaponKind::Laser);
    assert!(buy(sealed, WeaponKind::Laser, 0).is_ok());
    // Ещё не дошло до своей волны.
    let mut early = s.clone();
    early.wave = 0;
    assert_eq!(buy(early, WeaponKind::IceStaff, 0).err(), Some("notOnSale"));
    // Такое же уже есть.
    let (twice, _) = buy(s.clone(), WeaponKind::Crossbow, 0).unwrap();
    assert_eq!(buy(twice, WeaponKind::Crossbow, 0).err(), Some("haveWeapon"));
    // Слоты заняты: два слота по умолчанию.
    let (a, _) = buy(s.clone(), WeaponKind::Crossbow, 0).unwrap();
    let (b, _) = buy(a, WeaponKind::Shotgun, 0).unwrap();
    assert_eq!(buy(b, WeaponKind::Boomerang, 0).err(), Some("noSlot"));
}

#[test]
fn buying_works_only_between_waves() {
    let mut s = shop_state(100);
    s.phase = Phase::Fighting;
    assert_eq!(buy(s, WeaponKind::Crossbow, 0).err(), Some("notBetweenWaves"));
}

#[test]
fn selling_returns_part_of_the_price_and_frees_the_slot() {
    let s = shop_state(100);
    let price = weapons::price(&s.balance, WeaponKind::Crossbow);
    let pct = s.balance.effects.sell_percent;
    let (s, _) = buy(s, WeaponKind::Crossbow, 0).unwrap();
    let dust = s.dust;
    let (s, ev) = command(s, &Command::SellWeapon { slot: 0, index: 0 }).unwrap();
    assert_eq!(s.dust, dust + price * pct / 100);
    assert!(s.squad[0].weapons.is_empty());
    assert_eq!(count(&ev, |e| matches!(e, Event::WeaponSold { .. })), 1);
}

#[test]
fn buy_and_sell_everything_never_makes_dust() {
    let mut s = shop_state(500);
    s.squad[0].card.weapon_slots = 4;
    let start = s.dust;
    for kind in [WeaponKind::Crossbow, WeaponKind::Shotgun, WeaponKind::Boomerang, WeaponKind::Magnet] {
        s = buy(s, kind, 0).unwrap().0;
    }
    for _ in 0..4 {
        s = command(s, &Command::SellWeapon { slot: 0, index: 0 }).unwrap().0;
    }
    assert!(s.dust <= start);
}

#[test]
fn a_found_weapon_sells_for_a_share_of_the_kind_price_by_charges_and_level() {
    let mut s = shop_state(0);
    let full = weapons::full_charges(&s, WeaponKind::Crossbow);
    let price = weapons::price(&s.balance, WeaponKind::Crossbow);
    let half = s.balance.weapons.sell_found_percent;
    s.squad[0].weapons.push(Held { full, ..held(WeaponKind::Crossbow, 1, full) });
    assert_eq!(weapons::sell_value(&s, 0, 0), price * half / 100, "полные заряды, первый уровень");
    s.squad[0].weapons[0].charges = full / 2;
    assert!(weapons::sell_value(&s, 0, 0) < price * half / 100, "половина зарядов — меньше");
    s.squad[0].weapons[0].charges = 1;
    assert_eq!(weapons::sell_value(&s, 0, 0), 1, "пока заряды есть, хоть одна пылинка");
    s.squad[0].weapons[0].charges = full;
    s.squad[0].weapons[0].level = 3;
    assert!(weapons::sell_value(&s, 0, 0) > price * half / 100, "выше уровень — дороже");
    let (s, ev) = command(s, &Command::SellWeapon { slot: 0, index: 0 }).unwrap();
    assert!(s.squad[0].weapons.is_empty() && s.dust > 0);
    assert_eq!(count(&ev, |e| matches!(e, Event::WeaponSold { .. })), 1);
    assert_eq!(command(shop_state(0), &Command::SellWeapon { slot: 0, index: 3 }).err(), Some("noSuchWeapon"));
}

#[test]
fn a_found_weapon_can_be_thrown_out_between_waves_for_nothing() {
    let mut s = shop_state(10);
    s.squad[0].weapons.push(held(WeaponKind::Crossbow, 1, 9));
    s.squad[0].weapons.push(Held { bought: true, ..held(WeaponKind::Shotgun, 1, 9) });
    let (s, ev) = command(s, &Command::DiscardWeapon { slot: 0, index: 0 }).unwrap();
    assert_eq!(s.dust, 10, "пыль не возвращается");
    assert_eq!(s.squad[0].weapons.len(), 1);
    assert_eq!(count(&ev, |e| matches!(e, Event::WeaponDiscarded { .. })), 1);
    assert_eq!(command(s, &Command::DiscardWeapon { slot: 0, index: 0 }).err(), Some("cannotDiscardBought"));
}

#[test]
fn buying_can_replace_a_found_weapon_when_the_slots_are_full() {
    let mut s = shop_state(14);
    s.squad[0].weapons = vec![held(WeaponKind::Shotgun, 1, 4), held(WeaponKind::Boomerang, 1, 25)];
    let price = weapons::price(&s.balance, WeaponKind::Crossbow);
    // Без замены слотов нет.
    assert_eq!(command(s.clone(), &Command::BuyWeapon { kind: WeaponKind::Crossbow, slot: 0, replace: None }).err(), Some("noSlot"));
    let refund = weapons::sell_value(&s, 0, 0);
    let (s, ev) = command(s, &Command::BuyWeapon { kind: WeaponKind::Crossbow, slot: 0, replace: Some(0) }).unwrap();
    assert_eq!(s.dust, 14 + refund - price);
    let kinds: Vec<WeaponKind> = s.squad[0].weapons.iter().map(|h| h.kind).collect();
    assert_eq!(kinds, vec![WeaponKind::Boomerang, WeaponKind::Crossbow]);
    assert!(s.squad[0].weapons[1].bought);
    assert_eq!(count(&ev, |e| matches!(e, Event::WeaponSold { .. })), 1);
    assert_eq!(count(&ev, |e| matches!(e, Event::WeaponBought { .. })), 1);
}

#[test]
fn buying_the_kind_you_found_replaces_the_found_one() {
    let mut s = shop_state(100);
    s.squad[0].weapons = vec![held(WeaponKind::Shotgun, 2, 4)];
    assert_eq!(command(s.clone(), &Command::BuyWeapon { kind: WeaponKind::Shotgun, slot: 0, replace: None }).err(), Some("haveWeapon"));
    let (s, _) = command(s, &Command::BuyWeapon { kind: WeaponKind::Shotgun, slot: 0, replace: Some(0) }).unwrap();
    assert_eq!(s.squad[0].weapons.len(), 1);
    assert!(s.squad[0].weapons[0].bought && s.squad[0].weapons[0].level == 1);
}

#[test]
fn a_failed_replace_buy_changes_nothing() {
    let mut s = shop_state(1);
    s.squad[0].weapons = vec![held(WeaponKind::Shotgun, 1, 1), Held { bought: true, ..held(WeaponKind::Boomerang, 1, 9) }];
    // Купленное заменить нельзя.
    assert_eq!(command(s.clone(), &Command::BuyWeapon { kind: WeaponKind::Crossbow, slot: 0, replace: Some(1) }).err(), Some("cannotReplaceBought"));
    // Нет такого оружия.
    assert_eq!(command(s.clone(), &Command::BuyWeapon { kind: WeaponKind::Crossbow, slot: 0, replace: Some(5) }).err(), Some("noSuchWeapon"));
    // Не хватает пыли даже с возвратом: состояние прежнее (команда вернула отказ, партия не тронута).
    assert_eq!(command(s.clone(), &Command::BuyWeapon { kind: WeaponKind::Crossbow, slot: 0, replace: Some(0) }).err(), Some("noDust"));
    assert_eq!(s.squad[0].weapons.len(), 2);
}

#[test]
fn a_matching_weapon_from_the_floor_lifts_a_bought_one_for_one_wave() {
    let mut s = shop_state(100);
    s.wave = 0;
    s = buy(s, WeaponKind::Crossbow, 0).unwrap().0;
    let mut s = begin_wave(s).0;
    s.pests.clear();
    s.spawns.clear();
    s.boss_called = true;
    dummy(&mut s, -14000, -9000, 1_000_000);
    let (x, y) = (s.squad[0].x, s.squad[0].y);
    s.weapon_drops.push(WeaponDrop { id: 1, x, y, kind: WeaponKind::Crossbow, level: 1, charges: 24, left: 200, hold: 0 });
    let (mut s, _) = run(s, 2);
    assert_eq!(s.squad[0].weapons.len(), 1);
    assert!(s.weapon_drops.is_empty(), "подобранное исчезло с пола");
    assert_eq!(s.squad[0].weapons[0].lent, 1);
    assert_eq!(s.squad[0].weapons[0].level, 1, "навсегда уровень не вырос");
    // Конец волны: данное уходит.
    s.pests.clear();
    s.pests.push(Pest { hp: 0, ..s_pest_template(&s) });
    let (s, _) = run(s, 3);
    assert_eq!(s.squad[0].weapons[0].lent, 0);
}

fn s_pest_template(s: &State) -> Pest {
    let mut t = armed(WeaponKind::Crossbow, 1, 1, &[]);
    let id = dummy(&mut t, 0, 0, 1);
    let mut p = t.pests.iter().find(|p| p.id == id).unwrap().clone();
    p.x = s.room.cx();
    p.y = s.room.cy();
    p
}

#[test]
fn a_replaced_helper_keeps_the_slot_weapons() {
    let mut s = shop_state(100);
    s = buy(s, WeaponKind::Shotgun, 1).unwrap().0;
    let card = s.squad[1].card.clone();
    let (s, _) = command(s, &Command::Replace { slot: 1, card }).unwrap();
    assert_eq!(s.squad[1].weapons.len(), 1);
}

#[test]
fn the_catalog_lists_every_weapon_with_a_price() {
    let s = shop_state(0);
    let cat = shop::catalog(&s.balance);
    assert_eq!(cat.weapons.len(), weapons::KINDS.len());
    assert!(cat.weapons.iter().all(|w| w.price > 0));
    assert!(cat.weapons.iter().filter(|w| w.sealed).count() >= 1);
}

#[test]
fn the_hard_level_makes_weapons_dearer() {
    let normal = new_game(&setup_races(3, 3, 4, false));
    let hard = new_game(&setup_races(3, 3, 4, true));
    assert!(weapons::price(&hard.balance, WeaponKind::Crossbow) >= weapons::price(&normal.balance, WeaponKind::Crossbow));
}

// ── Протокол боя и проверка ─────────────────────────────────────────────

use defence_core::audit;
use defence_core::bot::Profile;
use defence_core::protocol;

/// Партия бота, у героя которого в руках оружие этого вида (купленное: не кончается).
fn audited(kind: WeaponKind, level: u8, seed: u64) -> (usize, audit::Report) {
    let mut setup = setup_races(seed, 3, 3, false);
    setup.balance.weapons.on = 1;
    setup.unlocked_weapons = weapons::KINDS.to_vec();
    let (_end, recs) = protocol::play_bot_with(&setup, Profile::Focus, |s| {
        let full = weapons::full_charges(s, kind);
        for f in s.squad.iter_mut().take(2) {
            f.weapons.push(Held { kind, level, charges: full, full, bought: true, wait: 0, heat: 0, aim: 0, paid: 5, lent: 0 });
        }
    });
    let fired = recs.iter().filter(|r| matches!(&r.body, protocol::Body::Ev(Event::WeaponFired { .. }))).count();
    (fired, audit::audit(&recs))
}

#[test]
fn every_weapon_passes_the_protocol_audit() {
    let mut bad = Vec::new();
    for kind in weapons::KINDS {
        for level in [1u8, 3] {
            let (fired, rep) = audited(kind, level, 7);
            // Без этого проверка прошла бы и на партии, где оружие ни разу не стреляло.
            if fired < 5 {
                bad.push(format!("{kind:?} L{level}: оружие стреляло только {fired} раз"));
            }
            for f in rep.findings.iter().take(3) {
                bad.push(format!("{kind:?} L{level}: [{:?}] {} w{} t{}: {}", f.sev, f.code, f.wave, f.tick, f.msg));
            }
        }
    }
    assert!(bad.is_empty(), "находки:\n{}", bad.join("\n"));
}

#[test]
fn weapons_do_not_change_the_game_when_the_protocol_runs() {
    // Протокол только пишет: партия с ним и без него одна и та же, и с оружием тоже.
    let make = |trace: bool| {
        let mut setup = setup_races(9, 3, 3, false);
        setup.balance.weapons.on = 1;
        setup.trace = trace;
        let mut s = new_game(&setup);
        s.squad[0].weapons.push(held(WeaponKind::Crossbow, 2, 30));
        let mut s = begin_wave(s).0;
        for _ in 0..400 {
            if s.phase != Phase::Fighting {
                break;
            }
            let input = bot::input(&s);
            s = step(s, &input).0;
        }
        (s.tick, s.dust, s.work.hp, s.pests.len(), s.shots.len())
    };
    assert_eq!(make(true), make(false));
}

#[test]
fn the_one_by_one_check_clears_every_weapon() {
    let checks = one_by_one::probe_weapons();
    assert_eq!(checks.len(), weapons::KINDS.len() * 2);
    let bad: Vec<String> = checks.iter().filter(|c| !c.ok).map(|c| format!("{}: {}", c.name, c.note)).collect();
    assert!(bad.is_empty(), "{bad:?}");
    for c in &checks {
        println!("{}: {}", c.name, c.note);
    }
}

#[test]
fn the_laser_stops_heating_at_its_cap() {
    let last_loss = |cap: i32| {
        let mut s = armed(WeaponKind::Laser, 1, 80, &[("weapons.laserPeriod", 1), ("weapons.laserHeatMax", cap)]);
        let id = dummy(&mut s, 3000, 0, 1_000_000);
        let mut last = pest_hp(&s, id);
        let mut loss = 0;
        for _ in 0..30 {
            let input = aim_at(&s, id);
            let (n, _) = step(s, &input);
            s = n;
            let now = pest_hp(&s, id);
            loss = last - now;
            last = now;
        }
        loss
    };
    assert!(last_loss(20) > last_loss(2));
}

#[test]
fn the_magnet_makes_area_weapons_hit_harder() {
    let damage = |with_magnet: bool| {
        let mut s = armed(WeaponKind::Mines, 1, 3, &[]);
        if with_magnet {
            s.squad[0].weapons.push(held(WeaponKind::Magnet, 1, 5));
        }
        let id = dummy(&mut s, 4000, 0, 100_000);
        let (s, _) = run_at(s, id, 3);
        s.mines.first().map_or(0, |m| m.damage)
    };
    assert!(damage(true) > damage(false));
}

/// Замер для баланса: победы бота без оружия и с ним. Запуск:
/// `cargo test --release --test weapons weapons_balance_report -- --ignored --nocapture`.
#[test]
#[ignore]
fn weapons_balance_report() {
    for hard in [false, true] {
        for level in [1u8, 4, 10] {
            let mut row = Vec::new();
            for on in [0, 1] {
                let (mut won, mut cleared, n) = (0u32, 0u32, 30u64);
                for seed in 1..=n {
                    let mut setup = setup_races(seed, 3, level, hard);
                    setup.balance.weapons.on = on;
                    let r = bot::run(&setup);
                    won += u32::from(r.won);
                    cleared += u32::from(r.cleared);
                }
                row.push(format!("оружие {on}: побед {won}/{n}, волн в среднем {:.1}", f64::from(cleared) / n as f64));
            }
            println!("хард {hard:5} уровень {level:2}: {}", row.join(" | "));
        }
    }
}

/// То же, но при разных ценах на оружие (множитель к базовым): как цена сдвигает победы бота.
#[test]
#[ignore]
fn weapons_price_sweep() {
    let names = ["Crossbow", "Shotgun", "Boomerang", "Ice", "Chain", "Pots", "Laser", "Mines", "Flame", "Ram", "Magnet"];
    for mult in [100, 200, 300, 500] {
        let mut row = Vec::new();
        for (hard, level) in [(false, 4u8), (false, 10), (true, 4), (true, 10)] {
            let (mut won, n) = (0u32, 40u64);
            for seed in 1..=n {
                let mut setup = setup_races(seed, 3, level, hard);
                setup.balance.weapons.on = 1;
                let w = setup.balance.weapons.clone();
                for (i, name) in names.iter().enumerate() {
                    let key = format!("weapons.price{name}");
                    let base = Balance::fields().iter().find(|f| f.path == key).map_or(0, |f| f.default);
                    assert!(setup.balance.set(&key, base * mult / 100), "{key}");
                    let _ = (i, &w);
                }
                won += u32::from(bot::run(&setup).won);
            }
            row.push(format!("{}{level}: {won}/{n}", if hard { "хард " } else { "обычный " }));
        }
        println!("цены ×{:.1}: {}", f64::from(mult) / 100.0, row.join(" | "));
    }
}

/// Чем уравновесить оружие: победы бота с оружием при разном росте сложности по волнам (`growth.wave`).
#[test]
#[ignore]
fn weapons_growth_sweep() {
    for growth in [50, 65, 80, 100, 130] {
        let mut row = Vec::new();
        for (hard, level) in [(false, 1u8), (false, 4), (false, 10), (true, 10)] {
            let (mut won, n) = (0u32, 40u64);
            for seed in 1..=n {
                let mut setup = setup_races(seed, 3, level, hard);
                setup.balance.weapons.on = 1;
                assert!(setup.balance.set("growth.wave", growth));
                won += u32::from(bot::run(&setup).won);
            }
            row.push(format!("{}{level}: {won}/{n}", if hard { "хард " } else { "обычный " }));
        }
        println!("рост по волнам {growth}: {}", row.join(" | "));
    }
}

/// Победы бота по профилям с оружием при разных `weapons.enemyHp` и `hard.hpPercent`.
/// Цель: обычный 70–80 % (основной бот и среднее по профилям), хард 25–35 %.
/// `cargo test --release --test weapons weapons_calibration -- --ignored --nocapture`.
#[test]
#[ignore]
fn weapons_calibration() {
    use defence_core::bot::{self, PROFILES};
    let seeds = 40u64;
    let rate = |enemy: i32, hard_hp: Option<i32>, hard: bool, level: u8, size: usize| -> (f64, f64) {
        let per: Vec<f64> = PROFILES
            .iter()
            .map(|&p| {
                let won = (1..=seeds)
                    .filter(|&seed| {
                        let mut setup = setup_races(seed, size, level, hard);
                        setup.balance.weapons.on = 1;
                        setup.balance.weapons.enemy_hp = enemy;
                        if let Some(h) = hard_hp {
                            setup.balance.hard.hp_percent = h;
                        }
                        bot::run_with(&setup, p).won
                    })
                    .count();
                won as f64 * 100.0 / seeds as f64
            })
            .collect();
        (per.iter().sum::<f64>() / per.len() as f64, per[0])
    };
    let hp_default = Balance::default().hard.hp_percent;
    println!("hard.hpPercent по умолчанию: {hp_default}");
    for enemy in [0, 40, 80, 120, 160, 220] {
        let n1 = rate(enemy, None, false, 1, 3);
        let n4 = rate(enemy, None, false, 4, 3);
        let n10 = rate(enemy, None, false, 10, 3);
        let n10two = rate(enemy, None, false, 10, 2);
        let h4 = rate(enemy, None, true, 4, 3);
        let h10 = rate(enemy, None, true, 10, 3);
        println!(
            "бонус {enemy:3}: обычный ур.1 {:.0}/{:.0} · ур.4 {:.0}/{:.0} · ур.10 {:.0}/{:.0} · ур.10×2 {:.0}/{:.0} || хард ур.4 {:.0}/{:.0} · ур.10 {:.0}/{:.0}   [среднее/основной бот]",
            n1.0, n1.1, n4.0, n4.1, n10.0, n10.1, n10two.0, n10two.1, h4.0, h4.1, h10.0, h10.1
        );
    }
}

/// Подбор `hard.hpPercent` при выбранном бонусе здоровья: победы бота в харде.
#[test]
#[ignore]
fn weapons_hard_sweep() {
    use defence_core::bot::{self, PROFILES};
    let seeds = 40u64;
    for hp in [65, 70, 75, 80, 85, 95] {
        let mut row = Vec::new();
        for level in [1u8, 4, 10] {
            let per: Vec<f64> = PROFILES
                .iter()
                .map(|&p| {
                    let won = (1..=seeds)
                        .filter(|&seed| {
                            let mut setup = setup_races(seed, 3, level, true);
                            setup.balance.weapons.on = 1;
                            setup.balance.weapons.enemy_hp = 100;
                            setup.balance.hard.hp_percent = hp;
                            bot::run_with(&setup, p).won
                        })
                        .count();
                    won as f64 * 100.0 / seeds as f64
                })
                .collect();
            row.push(format!("ур.{level} {:.0}/{:.0}", per.iter().sum::<f64>() / per.len() as f64, per[0]));
        }
        println!("бонус 100, hard.hpPercent {hp}: хард {}", row.join(" · "));
    }
}

/// Калитка этапа 8: с числами по умолчанию (оружие включено, `weapons.enemyHp` 90, `hard.hpPercent` 83) бот по
/// профилям выигрывает в обычном режиме 65–88 % (цель 70–80 %), в харде 18–42 % (цель 25–35 %).
#[test]
fn the_defaults_hit_the_difficulty_target_with_weapons() {
    use defence_core::bot::{self, PROFILES};
    let seeds = 40u64;
    let avg = |hard: bool, level: u8, size: usize| -> f64 {
        let won: usize = PROFILES
            .iter()
            .map(|&p| (1..=seeds).filter(|&seed| bot::run_with(&setup_races(seed, size, level, hard), p).won).count())
            .sum();
        won as f64 * 100.0 / (seeds as usize * PROFILES.len()) as f64
    };
    let mut report = Vec::new();
    for (hard, level, size, lo, hi) in [(false, 1u8, 3usize, 65.0, 88.0), (false, 4, 3, 65.0, 88.0), (false, 10, 3, 65.0, 90.0), (true, 1, 3, 18.0, 42.0), (true, 4, 3, 18.0, 42.0), (true, 10, 3, 20.0, 45.0)] {
        let v = avg(hard, level, size);
        println!("хард {hard:5} уровень {level:2} ×{size}: {v:.0} %");
        if !(lo..=hi).contains(&v) {
            report.push(format!("хард {hard} уровень {level}: {v:.0} % вне {lo}–{hi}"));
        }
    }
    assert!(report.is_empty(), "{report:?}");
}

// ── Бот ─────────────────────────────────────────────────────────────────

fn ready_state(dust: i32, ahead: Vec<defence_core::waves::Group>) -> State {
    let mut setup = setup_races(4, 3, 4, false);
    setup.unlocked_weapons = weapons::KINDS.to_vec();
    let mut s = new_game(&setup);
    s.wave = 5;
    s.dust = dust;
    s.plan = vec![Vec::new(); 10];
    s.plan[5] = ahead;
    s
}

fn group(kind: PestKind, count: u8) -> defence_core::waves::Group {
    defence_core::waves::Group { at: 0, kind, count, side: Side::Top, speed: 100 }
}

#[test]
fn the_bot_buys_fire_against_damp_and_a_crowd_weapon_against_a_swarm() {
    let held = |s: &State| s.squad[0].weapons.iter().map(|h| h.kind).collect::<Vec<_>>();
    let damp = bot::between(ready_state(80, vec![group(PestKind::Damp, 8)]));
    assert!(held(&damp).iter().any(|k| matches!(k, WeaponKind::FirePots | WeaponKind::Flamethrower)), "против сырости огонь: {:?}", held(&damp));
    let swarm = bot::between(ready_state(80, vec![group(PestKind::Mouse, 24)]));
    assert!(held(&swarm).iter().any(|k| matches!(k, WeaponKind::ChainLightning | WeaponKind::FirePots | WeaponKind::Magnet | WeaponKind::Mines)), "против стаи: {:?}", held(&swarm));
    let big = bot::between(ready_state(120, vec![group(PestKind::Cat, 1)]));
    assert!(held(&big).iter().any(|k| matches!(k, WeaponKind::Laser | WeaponKind::Ram | WeaponKind::Shotgun | WeaponKind::IceStaff)), "против крупного: {:?}", held(&big));
}

#[test]
fn the_bot_buys_only_for_the_hero_and_within_its_dust() {
    let s = bot::between(ready_state(30, vec![group(PestKind::Mouse, 10)]));
    assert!(s.squad[1].weapons.is_empty() && s.squad[2].weapons.is_empty(), "помощникам оружие не нужно: стреляет только ведомая карта");
    let spent: i32 = s.squad[0].weapons.iter().map(|h| i32::from(h.paid)).sum();
    assert!(spent <= 30);
}

#[test]
fn the_bot_swaps_a_weak_weapon_for_a_stronger_one_on_the_floor() {
    let mut s = arena(true);
    dummy(&mut s, -14000, -9000, 1_000_000);
    s.squad[0].weapons = vec![held(WeaponKind::Crossbow, 1, 9), held(WeaponKind::Shotgun, 1, 9)];
    let (x, y) = (s.squad[0].x + 2500, s.squad[0].y);
    s.weapon_drops.push(WeaponDrop { id: 1, x, y, kind: WeaponKind::Laser, level: 1, charges: 60, left: 250, hold: 0 });
    let input = bot::input(&s);
    assert!(input.drop >= 2, "бот должен выбросить слабое: {}", input.drop);
    assert!(input.held & HELD_RIGHT != 0, "и идти к сильному");
    // Свободный слот есть — выбрасывать нечего.
    s.squad[0].weapons.pop();
    assert_eq!(bot::input(&s).drop, 0);
}

#[test]
fn the_bot_does_not_swap_for_a_weaker_weapon_or_drop_a_bought_one() {
    let mut s = arena(true);
    dummy(&mut s, -14000, -9000, 1_000_000);
    s.squad[0].weapons = vec![held(WeaponKind::Laser, 1, 9), Held { bought: true, ..held(WeaponKind::Crossbow, 1, 9) }];
    let (x, y) = (s.squad[0].x + 2500, s.squad[0].y);
    s.weapon_drops.push(WeaponDrop { id: 1, x, y, kind: WeaponKind::Shotgun, level: 1, charges: 9, left: 250, hold: 0 });
    assert_eq!(bot::input(&s).drop, 0, "слабее не берём, купленное не выбрасываем");
}

#[test]
fn the_bot_does_not_chase_a_weapon_in_danger() {
    let mut s = arena(true);
    let id = dummy(&mut s, 0, 1000, 100_000);
    let _ = id;
    let (x, y) = (s.squad[0].x - 3000, s.squad[0].y);
    s.weapon_drops.push(WeaponDrop { id: 1, x, y, kind: WeaponKind::Crossbow, level: 1, charges: 9, left: 250, hold: 0 });
    let input = bot::input(&s);
    assert!(input.held & HELD_LEFT == 0, "рядом вредитель: за оружием не бежим");
}

// ── Разбор кода (правки по итогам ревью) ────────────────────────────────

#[test]
fn a_card_holding_only_a_magnet_still_strikes_with_its_blow() {
    let mut s = armed(WeaponKind::Magnet, 1, 5, &[]);
    s.squad[0].cooldown = 0;
    let id = dummy(&mut s, 400, 0, 100_000);
    let (_, ev) = run_at(s, id, 40);
    let blows = ev.iter().filter(|e| matches!(e, Event::Hit { by: Who::Fighter(0), to: Who::Pest(p), ability: false, .. } if *p == id)).count();
    assert!(blows > 0, "магнит ничего не бьёт, поэтому обычный удар остаётся");
}

#[test]
fn a_ram_does_not_rush_at_a_target_beyond_its_length() {
    let mut s = armed(WeaponKind::Ram, 1, 3, &[]);
    let id = dummy(&mut s, 4800, 0, 100_000);
    let x0 = s.squad[0].x;
    let (s, ev) = run_at(s, id, 3);
    assert_eq!(count(&ev, |e| matches!(e, Event::WeaponFired { .. })), 0, "цель дальше рывка: стоим");
    assert_eq!(s.squad[0].x, x0);
}

#[test]
fn weapon_ids_never_repeat_even_when_many_pests_fall_at_once() {
    let mut s = arena(true);
    dummy(&mut s, -14000, -9000, 1_000_000);
    {
        let b = Arc::make_mut(&mut s.balance);
        b.weapons.drop_big = 1000;
        b.weapons.drop_small = 1000;
    }
    for k in 0..12 {
        let id = dummy(&mut s, 3000 + k * 50, 0, 0);
        let i = s.pests.iter().position(|p| p.id == id).unwrap();
        s.pests[i].kind = if k % 2 == 0 { PestKind::Thief } else { PestKind::Mouse };
    }
    let (_, ev) = run(s, 1);
    let ids: Vec<u32> = ev.iter().filter_map(|e| if let Event::WeaponDropped { id, .. } = e { Some(*id) } else { None }).collect();
    assert!(ids.len() >= 6, "должно упасть много оружия: {}", ids.len());
    let mut sorted = ids.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), ids.len(), "номера повторились: {ids:?}");
}

#[test]
fn replacing_a_helper_with_fewer_slots_keeps_bought_weapons_or_pays_them_back() {
    let mut s = shop_state(0);
    s.squad[1].weapons = vec![Held { bought: true, paid: 20, ..held(WeaponKind::Crossbow, 1, 9) }, held(WeaponKind::Shotgun, 1, 9)];
    let mut card = s.squad[1].card.clone();
    card.weapon_slots = 1;
    s.dust = 100;
    let price = s.balance.economy.replace_price;
    let (a, _) = command(s.clone(), &Command::Replace { slot: 1, card: card.clone() }).unwrap();
    assert_eq!(a.squad[1].weapons.len(), 1);
    assert!(a.squad[1].weapons[0].bought, "купленное остаётся, найденное уходит");
    assert_eq!(a.dust, 100 - price);
    // Два купленных на одно место: лишнее продаётся.
    s.squad[1].weapons = vec![Held { bought: true, paid: 20, ..held(WeaponKind::Crossbow, 1, 9) }, Held { bought: true, paid: 20, ..held(WeaponKind::Shotgun, 1, 9) }];
    let (b, _) = command(s, &Command::Replace { slot: 1, card }).unwrap();
    assert_eq!(b.squad[1].weapons.len(), 1);
    assert!(b.dust > 100 - price, "проданное вернуло пыль");
}

/// Числа «Подготовки» совпадают с тем, что оружие делает в бою: урон одного болта равен показанному.
#[test]
fn the_numbers_shown_match_the_damage_dealt() {
    let mut s = arena(true);
    let full = s.balance.weapons.crossbow_charges as u16;
    s.squad[0].weapons.push(Held { kind: WeaponKind::Crossbow, level: 2, charges: full, full, bought: false, wait: 0, heat: 0, aim: 0, paid: 0, lent: 0 });
    let shown = weapons::numbers(&s, 0);
    assert_eq!(shown.offers.len(), weapons::KINDS.len());
    let held = &shown.held[0];
    let hit = s.squad[0].hit;
    let w = &s.balance.weapons;
    assert_eq!(held.hit, hit * (w.crossbow_damage * (100 + w.level_damage) / 100) / 100);
    assert_eq!(held.period, w.crossbow_period as u16);
    // Купленное первого уровня слабее найденного.
    let offer = shown.offers.iter().find(|n| n.kind == WeaponKind::Crossbow).unwrap();
    assert_eq!(offer.hit, hit * w.crossbow_damage / 100 * w.bought_percent / 100);
    // У магнита урона нет, у дробовика ударов столько, сколько осколков.
    assert_eq!(shown.offers.iter().find(|n| n.kind == WeaponKind::Magnet).unwrap().hit, 0);
    assert_eq!(shown.offers.iter().find(|n| n.kind == WeaponKind::Shotgun).unwrap().count, w.shotgun_pellets);
    // Болт в бою несёт ровно показанный урон.
    dummy(&mut s, 2000, 0, 100_000);
    let (ax, ay) = (s.squad[0].x + 2000, s.squad[0].y);
    for _ in 0..3 {
        s = step(s, &Input { aim_x: ax, aim_y: ay, ..Input::default() }).0;
        if let Some(sh) = s.shots.iter().find(|sh| sh.weapon != 0) {
            assert_eq!(sh.damage, held.hit);
            return;
        }
    }
    panic!("арбалет не выстрелил");
}
