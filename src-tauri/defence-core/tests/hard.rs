//! Хард: волны по таймеру, вредители выходят в случайных местах комнаты не
//! ближе радиуса к работе, работа внизу, на поле не больше `pestsMax`.

mod common;
use common::setup;
use defence_core::*;

fn hard_setup(seed: u64) -> Setup {
    let mut s = setup(seed, 3, 5, true);
    // Работа с запасом: проверяется ход волны, а не выживание.
    s.work.health = 100_000;
    s
}

/// Карты, которых не убить: проверяется ход волны, а не выживание отряда.
fn tough(s: &mut State) {
    for f in &mut s.squad {
        f.hp = 1_000_000;
        f.max_hp = 1_000_000;
    }
}

fn start(seed: u64, wave: u8) -> State {
    let mut s = new_game(&hard_setup(seed));
    s.wave = wave;
    tough(&mut s);
    begin_wave(s).0
}

#[test]
fn the_work_stands_low_and_the_squad_stays_inside_the_room() {
    let s = new_game(&hard_setup(1));
    assert!(s.room.low);
    assert_eq!(s.room.cx(), s.room.w() / 2);
    assert_eq!(s.room.cy(), s.room.h() - ground::LOW_MARGIN);
    for f in &s.squad {
        assert!((0..=s.room.w()).contains(&f.x) && (0..=s.room.h()).contains(&f.y), "карта {} вне комнаты: {},{}", f.slot, f.x, f.y);
        assert!(dist2(f.x, f.y, s.room.cx(), s.room.cy()) >= (WORK_RADIUS + FIGHTER_RADIUS).pow(2) as i64 - 1, "карта {} на работе", f.slot);
    }
    // Клетки под работой по-прежнему закрыты для земель.
    let (wx, wy) = (s.room.cx() / ground::CELL, s.room.cy() / ground::CELL);
    assert!(!can_place(&s, wx, wy));
    assert!(!can_place(&s, wx - 1, wy - 1));
}

fn dist2(ax: i32, ay: i32, bx: i32, by: i32) -> i64 {
    i64::from(ax - bx).pow(2) + i64::from(ay - by).pow(2)
}

#[test]
fn calm_games_do_not_carry_hard_fields() {
    let s = new_game(&setup(1, 3, 1, false));
    let text = serde_json::to_string(&begin_wave(s).0).unwrap();
    assert!(!text.contains("\"low\""), "комната спокойного режима записала low");
    assert!(!text.contains("waveEnd"), "спокойный режим записал waveEnd");
    let s = begin_wave(new_game(&setup(1, 3, 1, false))).0;
    assert!(s.spawns.iter().all(|sp| sp.x == NO_SPOT && !sp.warn));
    assert_eq!(s.wave_end, 0);
}

#[test]
fn hard_ignores_the_authors_waves_and_uses_its_own_plan() {
    let mut set = hard_setup(2);
    set.waves = Some(vec![vec![waves::Group { at: 0, kind: PestKind::Cat, count: 1, side: Side::Top, speed: 100 }]]);
    let s = new_game(&set);
    assert_eq!(s.waves as i32, s.balance.hard.waves);
}

#[test]
fn every_group_comes_out_far_from_the_work_and_is_announced() {
    for wave in [0u8, 5, 11] {
        let s = start(3, wave);
        let h = &s.balance.hard;
        assert!(!s.spawns.is_empty());
        let near = i64::from(h.spawn_radius - 2 * h.spawn_spread - 1).pow(2);
        for sp in &s.spawns {
            assert_ne!(sp.x, NO_SPOT, "волна {wave}: нет места выхода");
            assert!(dist2(sp.x, sp.y, s.room.cx(), s.room.cy()) >= near, "волна {wave}: выход слишком близко к работе: {},{}", sp.x, sp.y);
            assert!((0..=s.room.w()).contains(&sp.x) && (0..=s.room.h()).contains(&sp.y), "вне комнаты");
        }
        assert!(s.spawns.iter().any(|sp| sp.warn), "ни одной подсветки");
    }
    // Места разные: группы выходят не из одной точки.
    let s = start(3, 4);
    let firsts: Vec<_> = s.spawns.iter().filter(|sp| sp.warn).map(|sp| (sp.x / 2000, sp.y / 2000)).collect();
    let mut uniq = firsts.clone();
    uniq.sort_unstable();
    uniq.dedup();
    assert!(uniq.len() >= 4, "группы выходят из слишком немногих мест: {uniq:?}");
}

#[test]
fn a_warning_comes_before_each_group_by_the_set_number_of_steps() {
    let mut s = start(4, 1);
    let warn = s.balance.hard.spawn_warn as u32;
    let groups: Vec<(u32, i32, i32)> = s.spawns.iter().filter(|sp| sp.warn).map(|sp| (sp.at, sp.x, sp.y)).collect();
    let mut seen = Vec::new();
    for _ in 0..400 {
        let (next, ev) = step(s, &Input::default());
        s = next;
        for e in ev {
            if let Event::SpawnWarned { x, y, steps, .. } = e {
                assert_eq!(steps, warn);
                seen.push((s.tick + warn, x, y));
            }
        }
        if s.phase != Phase::Fighting {
            break;
        }
    }
    let expected: Vec<_> = groups.into_iter().filter(|g| g.0 > warn && g.0 <= 400).collect();
    assert!(!expected.is_empty());
    for g in expected {
        assert!(seen.contains(&g), "нет подсветки для группы {g:?}");
    }
}

#[test]
fn the_wave_ends_by_the_timer_and_not_before() {
    let mut s = start(5, 0);
    let end = s.wave_end;
    assert_eq!(end, waves::hard_wave_len(&s.balance.hard, 0));
    while s.phase == Phase::Fighting {
        let input = bot::input(&s);
        let (next, _) = step(s, &input);
        s = next;
        if s.phase == Phase::Fighting {
            assert!(s.tick < end || s.spawns.is_empty(), "волна идёт после таймера");
        }
        assert!(s.tick <= end + 5, "волна не кончилась по таймеру");
    }
    assert_eq!(s.phase, Phase::Ready, "волна должна кончиться победой по таймеру");
    assert_eq!(s.tick, end, "волна кончилась не на последнем шаге таймера");
    assert!(s.pests.is_empty() && s.spawns.is_empty(), "после таймера вредители остались");
}

#[test]
fn the_field_never_holds_more_than_the_limit() {
    let mut s = start(6, 11);
    let limit = s.balance.hard.pests_max as usize;
    let mut peak = 0;
    // Герой стоит у работы и не бьёт: вредителей копится сколько позволит предел.
    for _ in 0..1500 {
        let (next, _) = step(s, &Input::default());
        s = next;
        let live = s.pests.iter().filter(|p| p.hp > 0 && p.kind.targetable() && p.kind != PestKind::SunBoss).count();
        peak = peak.max(live);
        assert!(live <= limit, "на поле {live} вредителей при пределе {limit}");
        if s.phase != Phase::Fighting {
            break;
        }
    }
    assert!(peak >= 60, "волна не показала толпы: пик {peak}");
}

#[test]
fn boss_comes_in_every_sixth_wave_on_time_and_holds_the_wave() {
    for wave in 0..12u8 {
        let want = wave == 5 || wave == 11;
        let s = start(7, wave);
        assert_eq!(boss::kind_in(&s, wave).is_some(), want, "волна {}", wave + 1);
    }
    let mut s = start(7, 5);
    let at = s.balance.hard.boss_at as u32;
    let mut came = None;
    while s.phase == Phase::Fighting && s.tick < s.wave_end + 600 {
        let input = bot::input(&s);
        let (next, ev) = step(s, &input);
        s = next;
        if came.is_none() && ev.iter().any(|e| matches!(e, Event::BossAppears { .. })) {
            came = Some(s.tick);
        }
        if s.tick > s.wave_end + 1 && s.phase == Phase::Fighting {
            // Таймер вышел, босс жив: волна держится.
            assert!(s.boss.is_some() || s.pests.iter().any(|p| p.kind == PestKind::SunBoss));
            break;
        }
    }
    assert_eq!(came, Some(at), "босс вышел не в срок");
}

#[test]
fn dust_and_hits_follow_the_hard_percents() {
    let calm = {
        let mut set = hard_setup(8);
        set.hard = false;
        let s = new_game(&set);
        s.balance.wave_dust(0)
    };
    let mut s = start(8, 0);
    let before = s.dust_earned;
    while s.phase == Phase::Fighting {
        let input = bot::input(&s);
        s = step(s, &input).0;
    }
    let got_wave = s.balance.wave_dust(0) * s.balance.hard.dust_percent / 100;
    assert!(got_wave > calm, "пыль за волну в харде не выросла");
    assert!(s.dust_earned - before >= got_wave);
}

#[test]
fn the_same_seed_plays_the_same_hard_wave() {
    let run = || {
        let mut s = start(9, 2);
        let input = Input { aim_x: s.room.cx(), aim_y: 3000, auto: true, ..Input::default() };
        for _ in 0..900 {
            s = step(s, &input).0;
        }
        serde_json::to_string(&s).unwrap()
    };
    assert_eq!(run(), run());
}

#[test]
fn a_run_of_the_old_hard_step_keeps_the_old_rules() {
    // Партия «Тяжёлого», начатая до харда: `hard`, работа в центре, расписание обычное, таймера нет.
    let mut s = new_game(&hard_setup(10));
    s.room.low = false;
    s.plan = waves::built_in();
    s.waves = s.plan.len() as u8;
    s.wave_end = 0;
    tough(&mut s);
    assert!(!s.timed());
    let mut s = begin_wave(s).0;
    assert_eq!(s.wave_end, 0, "у старой партии нет таймера волны");
    assert!(s.spawns.iter().all(|sp| sp.x == NO_SPOT && !sp.warn), "у старой партии выходы у краёв");
    for _ in 0..60 {
        let input = bot::input(&s);
        s = step(s, &input).0;
    }
    assert_eq!(s.phase, Phase::Fighting, "волна старой партии не должна кончиться сразу");
    assert!(!s.spawns.is_empty() || !s.pests.is_empty());
}
