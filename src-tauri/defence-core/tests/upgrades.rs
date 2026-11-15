//! Улучшения карт версии 3: предложение, выбор, ранги, сочетания, свободные очки,
//! действие улучшений (план `TASKS-DEFENCE-TREE-V3.md`).

mod common;

use common::{card, setup, setup_races};
use defence_core::upgrades::{self, Theme, Up};
use defence_core::*;

fn new(level: u8) -> State {
    new_game(&setup_races(3, 3, level, false))
}

/// Состояние после выигранной волны `wave` (с нуля): у каждой карты очко и предложение.
fn after_wave(level: u8, wave: u8) -> State {
    let mut s = new(level);
    s.wave = wave;
    s.phase = Phase::Fighting;
    s.pests.clear();
    s.spawns.clear();
    s.boss_called = true;
    s.dust = 500;
    step(s, &Input::default()).0
}

fn run(s: State, c: Command) -> Result<State, Refusal> {
    command(s, &c).map(|r| r.0)
}

#[test]
fn a_cleared_wave_gives_a_point_and_three_different_options() {
    let s = after_wave(4, 1);
    assert_eq!(s.phase, Phase::Ready);
    for f in &s.squad {
        assert_eq!(f.points, 1);
        assert_eq!(f.menu.len(), 3);
        let mut m = f.menu.clone();
        m.sort_by_key(|u| format!("{u:?}"));
        m.dedup();
        assert_eq!(m.len(), 3, "варианты разные");
    }
    assert!(new(4).squad.iter().all(|f| f.menu.is_empty()), "до первой волны предложения нет");
}

#[test]
fn picking_takes_the_point_and_makes_a_rank() {
    let s = after_wave(4, 1);
    let up = s.squad[0].menu[0];
    let s = run(s, Command::Pick { slot: 0, index: 0 }).unwrap();
    assert_eq!(s.squad[0].ups, vec![up]);
    assert_eq!(s.squad[0].points, 0);
    assert!(s.squad[0].menu.is_empty());
    assert_eq!(run(s.clone(), Command::Pick { slot: 0, index: 0 }).unwrap_err(), "noPoints");
    let s = after_wave(4, 1);
    assert_eq!(run(s, Command::Pick { slot: 0, index: 9 }).unwrap_err(), "noSuchUpgrade");
}

#[test]
fn an_upgrade_stops_at_its_maximum_rank() {
    let mut s = new(4);
    s.squad[0].ups = vec![Up::Hit, Up::Hit, Up::Hit];
    assert!(!upgrades_open(&s, 0).contains(&Up::Hit));
    s.squad[0].ups = vec![Up::Hit, Up::Hit];
    assert!(upgrades_open(&s, 0).contains(&Up::Hit));
}

#[test]
fn abilities_a_card_does_not_have_are_not_offered() {
    let s = new(4);
    let f = &s.squad[0];
    for u in upgrades_open(&s, 0) {
        if let Some(a) = upgrades::ability(u) {
            assert!(f.actions.contains(&a), "{u:?} нужна способность {a:?}");
        }
    }
}

#[test]
fn a_combo_needs_two_developed_themes_and_level_three() {
    let mut st = setup_races(3, 3, 4, false);
    // Карта с рывком, площадью и замедлением: все три способности есть.
    let mut c = card(5, 6, 2, 1, "slow");
    c.race = "people".into();
    st.squad[0] = Member::new(c, 4);
    let mut s = new_game(&st);
    assert!(!upgrades_open(&s, 0).contains(&Up::StickyWave));
    s.squad[0].ups = vec![Up::SlowWide, Up::SlowLong, Up::AreaWide];
    assert!(!upgrades_open(&s, 0).contains(&Up::StickyWave), "площадь развита на один ранг");
    s.squad[0].ups.push(Up::AreaKnock);
    assert!(upgrades_open(&s, 0).contains(&Up::StickyWave));
    assert_eq!(upgrades::theme_level(&s.squad[0].ups, Theme::Slow), 2);
    // Ниже третьего уровня сочетаний в пуле нет.
    s.squad[0].card.level = 2;
    assert!(!upgrades_open(&s, 0).contains(&Up::StickyWave));
}

#[test]
fn the_first_option_develops_what_the_card_already_has() {
    let mut developed = 0;
    for seed in 1..=40u64 {
        let mut s = new(4);
        s.seed = seed;
        s.squad[0].ups = vec![Up::AreaWide];
        s.offer_seed = 0;
        let open = upgrades_open(&s, 0);
        let mut sd = seed;
        let menu = upgrades::menu(&open, &s.squad[0].ups, &[], 3, &mut sd);
        assert_eq!(menu.len(), 3);
        if upgrades::ability(menu[0]) == Some(Action::Area) || upgrades::themes(menu[0]).contains(&Theme::Area) {
            developed += 1;
        }
    }
    assert_eq!(developed, 40, "первый вариант всегда развивает взятое");
}

#[test]
fn the_squad_gets_a_free_point_after_waves_three_six_nine() {
    let mut got = Vec::new();
    for wave in 0..9u8 {
        // Волна 0 с боссом: пропускаем, как и в других тестах.
        let s = after_wave(4, wave + 0);
        if s.phase == Phase::Ready {
            got.push((wave + 1, s.free_points));
        }
    }
    for (n, free) in got {
        assert_eq!(free, u8::from(n % 3 == 0), "после волны {n}");
    }
}

#[test]
fn a_free_point_takes_any_open_upgrade_and_only_open_ones() {
    let mut s = after_wave(4, 2);
    assert_eq!(s.free_points, 1);
    assert_eq!(run(s.clone(), Command::Free { slot: 0, up: Up::StickyWave }).unwrap_err(), "upgradeClosed");
    let open = upgrades_open(&s, 1);
    let pick = *open.iter().find(|u| !upgrades::is_combo(**u)).unwrap();
    s = run(s, Command::Free { slot: 1, up: pick }).unwrap();
    assert_eq!(s.squad[1].ups, vec![pick]);
    assert_eq!(s.free_points, 0);
    assert_eq!(run(s, Command::Free { slot: 1, up: pick }).unwrap_err(), "noFreePoints");
}

#[test]
fn other_upgrades_cost_dust_and_change_the_list_without_touching_the_game_seed() {
    let s = after_wave(4, 1);
    let (seed, dust, before) = (s.seed, s.dust, s.squad[0].menu.clone());
    let s = run(s, Command::MoreUpgrades { slot: 0 }).unwrap();
    assert_eq!(s.seed, seed);
    assert_eq!(s.dust, dust - balance::Balance::default().effects.more_price);
    assert_ne!(s.squad[0].menu, before);
    assert_eq!(s.squad[0].menu.len(), 3);
    let picked = run(s, Command::Pick { slot: 0, index: 0 }).unwrap();
    assert_eq!(run(picked, Command::MoreUpgrades { slot: 0 }).unwrap_err(), "nothingToChange");
}

#[test]
fn the_last_upgrade_can_be_taken_back_once() {
    let mut s = after_wave(4, 1);
    s.squad[0].points = 2;
    s = run(s, Command::Pick { slot: 0, index: 0 }).unwrap();
    s = run(s, Command::Pick { slot: 0, index: 0 }).unwrap();
    assert_eq!(s.squad[0].ups.len(), 2);
    let dust = s.dust;
    s = run(s, Command::Retake { slot: 0 }).unwrap();
    assert_eq!(s.squad[0].ups.len(), 1);
    assert_eq!(s.squad[0].points, 1);
    assert_eq!(s.dust, dust - balance::Balance::default().effects.retake_price);
    assert_eq!(run(s, Command::Retake { slot: 0 }).unwrap_err(), "retakenAlready");
}

fn fighting(ups: Vec<Up>, actions: [Action; 3]) -> State {
    let mut s = new(4);
    s.phase = Phase::Fighting;
    s.squad[0].ups = ups;
    s.squad[0].actions = actions;
    s
}

fn mouse_at(s: &mut State, dx: i32, dy: i32) -> usize {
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
        speed: 100,
        variant: 0,
        windup: 0,
        loot: 0,
        kx: 0,
        ky: 0,
    });
    s.pests.len() - 1
}

/// Дальше всего вредитель `i` уходит по x за несколько шагов: отбрасывание
/// идёт шагами, а потом вредитель возвращается к цели.
fn peak_push(mut s: State, i: usize, before: i32) -> i32 {
    let mut peak = s.pests[i].x - before;
    for _ in 0..8 {
        s = step(s, &Input::default()).0;
        peak = peak.max(s.pests[i].x - before);
    }
    peak
}

fn press(s: State, key: u8) -> State {
    let (x, y) = (s.squad[0].x, s.squad[0].y);
    step(s, &Input { pressed: key, aim_x: x, aim_y: y, ..Default::default() }).0
}

#[test]
fn general_upgrades_change_the_card() {
    let plain = new(4).squad[0].clone();
    let mut s = new(4);
    s.squad[0].ups = vec![Up::Hit, Up::Reach, Up::Speed, Up::Stand];
    let (m, q, b) = (s.mods.clone(), s.quick, s.balance.clone());
    refit(&mut s.squad[0], &m, q, &b);
    let f = &s.squad[0];
    assert!(f.hit > plain.hit && f.radius > plain.radius && f.speed > plain.speed && f.guard > plain.guard);
}

#[test]
fn work_upgrades_change_the_work_and_are_given_back() {
    let mut s = after_wave(4, 1);
    s.squad[0].points = 3;
    let (hp, armor) = (s.work.max_hp, s.work.armor);
    s.squad[0].menu = vec![Up::Health, Up::Armor];
    s = run(s, Command::Pick { slot: 0, index: 0 }).unwrap();
    assert!(s.work.max_hp > hp, "здоровье работы выросло");
    s.squad[0].menu = vec![Up::Armor];
    s = run(s, Command::Pick { slot: 0, index: 0 }).unwrap();
    assert!(s.work.armor > armor, "броня работы выросла");
    // Снятие возвращает ровно то, что дало последнее улучшение.
    s = run(s, Command::Retake { slot: 0 }).unwrap();
    assert_eq!(s.work.armor, armor);
    assert!(s.work.max_hp > hp);
}

#[test]
fn area_wide_reaches_farther_and_knock_pushes() {
    let hurt = |ups: Vec<Up>| {
        let mut s = fighting(ups, [Action::Dash, Action::Area, Action::Throw]);
        for f in &mut s.squad {
            f.cooldown = 10_000;
        }
        let r = s.balance.abilities.area_radius;
        let i = mouse_at(&mut s, r + 250, 0);
        let (x, y) = (s.squad[0].x, s.squad[0].y);
        let (s, _) = step(s, &Input { pressed: PRESS_ACT2, aim_x: x, aim_y: y, ..Default::default() });
        100_000 - s.pests[i].hp
    };
    assert_eq!(hurt(vec![]), 0, "без улучшения не достаёт");
    assert!(hurt(vec![Up::AreaWide, Up::AreaWide, Up::AreaWide]) > 0, "шире — достаёт");
    let pushed = |ups: Vec<Up>| {
        let mut s = fighting(ups, [Action::Dash, Action::Area, Action::Throw]);
        let i = mouse_at(&mut s, 700, 0);
        let before = s.pests[i].x;
        peak_push(press(s, PRESS_ACT2), i, before)
    };
    // Пик, а не конец: за отбрасыванием вредитель идёт обратно.
    assert!(pushed(vec![Up::AreaKnock]) > pushed(vec![]) + 250);
}

#[test]
fn slowing_upgrades_change_the_slow() {
    let steps = |ups: Vec<Up>| {
        let mut s = fighting(ups, [Action::Dash, Action::Area, Action::Slow]);
        let i = mouse_at(&mut s, 300, 0);
        press(s, PRESS_ACT3).pests[i].slow_left
    };
    assert!(steps(vec![Up::SlowLong, Up::SlowLong]) > steps(vec![]));
}

#[test]
fn shot_upgrades_pierce_and_slow() {
    let shot = |ups: Vec<Up>| {
        let s = fighting(ups, [Action::Shot, Action::Area, Action::Throw]);
        let (x, y) = (s.squad[0].x, s.squad[0].y);
        let s = step(s, &Input { pressed: PRESS_ACT1, aim_x: x + 4000, aim_y: y, ..Default::default() }).0;
        (s.shots[0].pierce, s.shots[0].slow, s.shots[0].left)
    };
    let plain = shot(vec![]);
    assert!(shot(vec![Up::ShotPierce, Up::ShotPierce]).0 > plain.0);
    assert!(shot(vec![Up::ShotRange]).2 > plain.2);
    // Сочетание в состоянии, где карта его уже взяла.
    assert!(shot(vec![Up::SlowingShot]).1 > 0);
}

#[test]
fn sticky_combos_slow_what_they_touch() {
    let mut s = fighting(vec![Up::StickyWave], [Action::Dash, Action::Area, Action::Throw]);
    let i = mouse_at(&mut s, 500, 0);
    assert!(press(s, PRESS_ACT2).pests[i].slow_left > 0);
    let mut s = fighting(vec![Up::StickyTrail], [Action::Dash, Action::Area, Action::Throw]);
    let i = mouse_at(&mut s, 400, 0);
    assert!(press(s, PRESS_ACT1).pests[i].slow_left > 0);
}

#[test]
fn a_new_game_writes_no_empty_upgrade_fields() {
    let v = serde_json::to_value(new_game(&setup(1, 3, 1, false))).unwrap();
    assert!(v.get("freePoints").is_none());
    for f in v["squad"].as_array().unwrap() {
        assert!(f.get("ups").is_none() && f.get("menu").is_none());
    }
}

/// Бот играет партии с улучшениями версии 3 и доходит до конца.
#[test]
fn a_bot_plays_version_three_games() {
    for profile in bot::PROFILES {
        let r = bot::run_with(&setup_races(2, 3, 4, false), profile);
        assert!(r.cleared >= 1, "{profile:?}");
    }
}

/// Таблица профилей: `cargo test --release --test upgrades -- --ignored --nocapture`.
#[test]
#[ignore]
fn profiles_with_version_three() {
    for (level, size) in [(1u8, 3usize), (4, 3), (10, 3), (10, 2)] {
        println!("\nулучшения 3, уровень {level}, карт {size}");
        let mut rates = Vec::new();
        for profile in bot::PROFILES {
            let (mut won, mut waves) = (0u32, 0u32);
            for seed in 1..=60u64 {
                let r = bot::run_with(&setup_races(seed, size, level, false), profile);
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

#[test]
fn the_combo_threshold_reads_the_number() {
    let mut st = setup_races(3, 3, 4, false);
    let mut c = card(5, 6, 2, 1, "slow");
    c.race = "people".into();
    st.squad[0] = Member::new(c, 4);
    st.balance.upgrades.combo_need = 1;
    let mut s = new_game(&st);
    s.squad[0].ups = vec![Up::SlowWide, Up::AreaWide];
    assert!(upgrades_open(&s, 0).contains(&Up::StickyWave), "достаточно по одной ступени каждой темы");
}

/// Партия бота, который по возможности берёт именно `target` (из предложения и
/// свободными очками), а иначе — первый вариант. `None` — всегда первый.
fn play_target(setup: &Setup, target: Option<Up>) -> (bool, u8) {
    let mut s = new_game(setup);
    loop {
        match s.phase {
            Phase::Ready => {
                for slot in 0..s.squad.len() {
                    while s.squad[slot].points > 0 && !s.squad[slot].menu.is_empty() {
                        let menu = s.squad[slot].menu.clone();
                        let index = target.and_then(|t| menu.iter().position(|&u| u == t)).unwrap_or(0);
                        match command(s.clone(), &Command::Pick { slot: slot as u8, index: index as u8 }) {
                            Ok((next, _)) => s = next,
                            Err(_) => break,
                        }
                    }
                }
                while s.free_points > 0 {
                    let mut done = false;
                    if let Some(t) = target {
                        for slot in 0..s.squad.len() {
                            if let Ok((next, _)) = command(s.clone(), &Command::Free { slot: slot as u8, up: t }) {
                                s = next;
                                done = true;
                                break;
                            }
                        }
                    }
                    if !done {
                        let open = upgrades_open(&s, 0);
                        match open.first().and_then(|&u| command(s.clone(), &Command::Free { slot: 0, up: u }).ok()) {
                            Some((next, _)) => s = next,
                            None => break,
                        }
                    }
                }
                s = begin_wave(bot::between(s)).0;
            }
            Phase::Fighting => {
                let input = bot::input(&s);
                s = step(s, &input).0;
                if s.tick >= replay::MAX_WAVE_STEPS {
                    break;
                }
            }
            Phase::Won | Phase::Lost => break,
        }
    }
    (s.phase == Phase::Won, s.wave.min(s.waves))
}

/// Сила каждого улучшения: бот гонится за ним, остальное — первый вариант.
/// `cargo test --release --test upgrades -- --ignored --nocapture upgrade_power`.
#[test]
#[ignore]
fn upgrade_power() {
    const SEEDS: u64 = 60;
    for (level, size) in [(4u8, 3usize), (10, 3)] {
        let run = |t: Option<Up>| {
            let (mut won, mut waves) = (0u32, 0u32);
            for seed in 1..=SEEDS {
                let (w, c) = play_target(&setup_races(seed, size, level, false), t);
                won += u32::from(w);
                waves += u32::from(c);
            }
            (f64::from(won) * 100.0 / SEEDS as f64, f64::from(waves) / SEEDS as f64)
        };
        let (base, base_waves) = run(None);
        println!("\nуровень {level}, карт {size}: основа (всегда первый вариант) {base:.0} %, волн {base_waves:.1}");
        for u in upgrades::ALL {
            let (w, c) = run(Some(u));
            println!("  {u:?}: {w:.0} % ({:+.0}), волн {c:.1} ({:+.1})", w - base, c - base_waves);
        }
    }
}

/// Сила улучшения в чистом виде: карты начинают с рангом 3 (у сочетания 2)
/// этого улучшения, ничего другого не берут. Остальное у всех одинаково.
/// Считает только карты, у которых есть нужная способность; если таких нет — «нет».
#[test]
#[ignore]
fn upgrade_power_alone() {
    const SEEDS: u64 = 150;
    for (level, size) in [(10u8, 1usize), (10, 2)] {
        let run = |u: Option<Up>| -> Option<(f64, f64)> {
            let (mut won, mut waves, mut any) = (0u32, 0u32, false);
            for seed in 1..=SEEDS {
                let st = setup_races(seed, size, level, false);
                let mut s = new_game(&st);
                if let Some(u) = u {
                    let ranks = upgrades::max_rank(u, 3);
                    for i in 0..s.squad.len() {
                        let has = upgrades::ability(u).is_none_or(|a| s.squad[i].actions.contains(&a));
                        if has {
                            any = true;
                            s.squad[i].ups = vec![u; ranks as usize];
                            let (m, q, b) = (s.mods.clone(), s.quick, s.balance.clone());
                            refit(&mut s.squad[i], &m, q, &b);
                        }
                    }
                }
                loop {
                    match s.phase {
                        Phase::Ready => s = begin_wave(bot::between(s)).0,
                        Phase::Fighting => {
                            let input = bot::input(&s);
                            s = step(s, &input).0;
                            if s.tick >= replay::MAX_WAVE_STEPS {
                                break;
                            }
                        }
                        _ => break,
                    }
                }
                won += u32::from(s.phase == Phase::Won);
                waves += u32::from(s.wave.min(s.waves));
            }
            if u.is_some() && !any {
                return None;
            }
            Some((f64::from(won) * 100.0 / SEEDS as f64, f64::from(waves) / SEEDS as f64))
        };
        let (base, bw) = run(None).unwrap();
        println!("\nуровень {level}, карт {size}: без улучшений {base:.0} %, волн {bw:.1}");
        for u in upgrades::ALL {
            match run(Some(u)) {
                Some((w, c)) => println!("  {u:?}: {w:.0} % ({:+.0}), волн {c:.1} ({:+.1})", w - base, c - bw),
                None => println!("  {u:?}: нет"),
            }
        }
    }
}

#[test]
fn the_shield_upgrade_reads_its_number() {
    let amount = |pct: i32| {
        let mut s = fighting(vec![Up::ShieldStrong], [Action::Dash, Action::Area, Action::Shield]);
        s.balance = std::sync::Arc::new({
            let mut b = (*s.balance).clone();
            b.upgrades.shield_strong_percent = pct;
            b
        });
        press(s, PRESS_ACT3).squad[0].shield
    };
    assert!(amount(200) > amount(0));
}

#[test]
fn a_theme_opens_its_upgrades_in_order() {
    let mut st = setup_races(3, 3, 4, false);
    let mut c = card(5, 6, 2, 1, "slow");
    c.race = "people".into();
    st.squad[0] = Member::new(c, 4);
    let mut s = new_game(&st);
    let open = upgrades_open(&s, 0);
    assert!(open.contains(&Up::Reach) && open.contains(&Up::Speed));
    assert!(!open.contains(&Up::ShotPierce) && !open.contains(&Up::DashLong) && !open.contains(&Up::DashTwice));
    s.squad[0].ups = vec![Up::Speed];
    let open = upgrades_open(&s, 0);
    assert!(open.contains(&Up::DashLong) && !open.contains(&Up::DashTwice));
    s.squad[0].ups.push(Up::DashLong);
    assert!(upgrades_open(&s, 0).contains(&Up::DashTwice));
    // Число 0 снимает порядок: берётся любое.
    st.balance.upgrades.chain_order = 0;
    let s = new_game(&st);
    assert!(upgrades_open(&s, 0).contains(&Up::DashTwice));
}

#[test]
fn the_catalog_tells_the_page_what_comes_first() {
    let b = defence_core::balance::Balance::default();
    let info = upgrades::info(&b);
    let twice = info.iter().find(|i| i.id == Up::DashTwice).unwrap();
    assert_eq!(twice.requires, Some(Up::DashLong));
    assert_eq!(twice.ability, Some(Action::Dash));
    let hit = info.iter().find(|i| i.id == Up::Hit).unwrap();
    assert_eq!(hit.requires, None);
}

#[test]
fn the_catalog_gives_the_numbers_the_page_shows() {
    let mut b = defence_core::balance::Balance::default();
    b.upgrades.area_wide_percent = 45;
    let info = upgrades::info(&b);
    let wide = info.iter().find(|i| i.id == Up::AreaWide).unwrap();
    assert_eq!((wide.step, wide.unit), (45, "percent"));
    let wave = info.iter().find(|i| i.id == Up::StickyWave).unwrap();
    assert_eq!(wave.unit, "seconds");
    assert_eq!(wave.step, b.upgrades.sticky_wave_steps);
}

#[test]
fn a_point_takes_any_open_upgrade_without_the_offer() {
    let mut st = setup_races(3, 3, 4, false);
    let mut c = card(5, 6, 2, 1, "slow");
    c.race = "people".into();
    st.squad[0] = Member::new(c, 4);
    let mut s = new_game(&st);
    s.squad[0].points = 2;
    s.squad[0].menu.clear();
    assert!(upgrades_open(&s, 0).contains(&Up::Health));
    let s2 = run(s, Command::Take { slot: 0, up: Up::Health }).unwrap();
    assert_eq!(s2.squad[0].points, 1);
    assert_eq!(upgrades::rank_of(&s2.squad[0].ups, Up::Health), 1);
    // Закрытое по порядку не берётся.
    assert_eq!(run(s2.clone(), Command::Take { slot: 0, up: Up::DashTwice }).unwrap_err(), "upgradeClosed");
    // Без очка не берётся.
    let mut s3 = s2.clone();
    s3.squad[0].points = 0;
    assert_eq!(run(s3, Command::Take { slot: 0, up: Up::Hit }).unwrap_err(), "noPoints");
    // Число 0 возвращает выбор из предложения.
    st.balance.upgrades.pick_any = 0;
    let mut s4 = new_game(&st);
    s4.squad[0].points = 1;
    assert_eq!(run(s4, Command::Take { slot: 0, up: Up::Hit }).unwrap_err(), "pickFromOffer");
}

/// Бросок: куда летит, сколько урона, какого радиуса взрыв и сколько замедляет.
fn throw_shot(ups: Vec<Up>) -> Shot {
    let s = fighting(ups, [Action::Throw, Action::Area, Action::Dash]);
    let (x, y) = (s.squad[0].x, s.squad[0].y);
    let s = step(s, &Input { pressed: PRESS_ACT1, aim_x: 0, aim_y: 0, ..Default::default() }).0;
    let _ = (x, y);
    s.shots[0].clone()
}

#[test]
fn throw_upgrades_change_the_throw() {
    let plain = throw_shot(vec![]);
    assert!(throw_shot(vec![Up::ThrowWide, Up::ThrowWide]).area > plain.area);
    assert!(throw_shot(vec![Up::ThrowStrong, Up::ThrowStrong]).damage > plain.damage);
    assert!(throw_shot(vec![Up::ThrowSlow]).slow > plain.slow);
    assert!(throw_shot(vec![Up::ThrowFar, Up::ThrowFar]).left > plain.left, "дальше летит");
}

/// Через сколько шагов способность на клавише готова снова.
fn ready_after(ups: Vec<Up>, action: Action) -> u16 {
    let mut s = fighting(ups, [action, Action::Area, Action::Dash]);
    let (m, q, b) = (s.mods.clone(), s.quick, s.balance.clone());
    refit(&mut s.squad[0], &m, q, &b);
    press(s, PRESS_ACT1).squad[0].ready[0]
}

#[test]
fn quick_upgrades_shorten_only_their_ability() {
    assert!(ready_after(vec![Up::ThrowQuick, Up::ThrowQuick], Action::Throw) < ready_after(vec![], Action::Throw));
    assert!(ready_after(vec![Up::HealQuick, Up::HealQuick], Action::Heal) < ready_after(vec![], Action::Heal));
    assert_eq!(ready_after(vec![Up::HealQuick], Action::Throw), ready_after(vec![], Action::Throw), "чужая способность не ускоряется");
}

/// Лечение: карта 0 лечит себя и раненых рядом; возвращает, сколько получил каждый и работа.
fn heal_result(ups: Vec<Up>, wound: i32) -> (i32, i32, i32) {
    let mut s = fighting(ups, [Action::Heal, Action::Area, Action::Dash]);
    for f in &mut s.squad {
        f.hp = (f.max_hp - wound).max(1);
    }
    // Карта 1 стоит далеко от героя, на краю обычного круга лечения.
    let reach = s.balance.abilities.heal_radius;
    s.squad[1].x = s.squad[0].x + reach - 200;
    s.squad[1].y = s.squad[0].y;
    s.work.hp = s.work.max_hp - 40;
    let (hp0, hp1, work) = (s.squad[0].hp, s.squad[1].hp, s.work.hp);
    let s = press(s, PRESS_ACT1);
    (s.squad[0].hp - hp0, s.squad[1].hp - hp1, s.work.hp - work)
}

#[test]
fn heal_upgrades_heal_more_wider_the_weak_and_the_work() {
    let plain = heal_result(vec![], 10);
    // Ранен меньше чем наполовину: лечение ограничено только силой, не раной.
    let hurt = new(4).squad[0].max_hp * 2 / 5;
    assert!(heal_result(vec![Up::HealStrong, Up::HealStrong], hurt).0 > heal_result(vec![], hurt).0, "сильнее");
    // Раненый вдвое тяжелее: «Лечение слабых» работает только у карт ниже половины здоровья.
    let max = new(4).squad[0].max_hp;
    let weak = heal_result(vec![], max * 3 / 4);
    assert!(heal_result(vec![Up::HealLow, Up::HealLow], max * 3 / 4).0 > weak.0, "слабых лечит больше");
    assert_eq!(heal_result(vec![Up::HealLow], 10).0, plain.0, "здоровых это не касается");
    assert_eq!(plain.2, 0, "без улучшения работа не лечится");
    assert!(heal_result(vec![Up::HealWork], 10).2 > 0, "работа лечится");
    // Дальняя карта в круге лечения только у «Лечение шире».
    let far = |ups: Vec<Up>| {
        let mut s = fighting(ups, [Action::Heal, Action::Area, Action::Dash]);
        s.squad[1].x = s.squad[0].x + s.balance.abilities.heal_radius + 500;
        s.squad[1].y = s.squad[0].y;
        s.squad[1].hp = 1;
        press(s, PRESS_ACT1).squad[1].hp
    };
    assert_eq!(far(vec![]), 1);
    assert!(far(vec![Up::HealWide, Up::HealWide]) > 1);
}

#[test]
fn heal_and_throw_upgrades_need_their_ability_and_their_predecessor() {
    let s = new(4);
    let open = |actions: [Action; 3], ups: Vec<Up>| {
        let u = &s.balance.upgrades;
        upgrades::available(&actions, 4, &ups, u.combo_need as u8, u.rank_max as u8, true)
    };
    let with = open([Action::Heal, Action::Area, Action::Dash], vec![]);
    assert!(with.contains(&Up::HealStrong) && !with.contains(&Up::HealWide), "сначала «Лечение сильнее»");
    assert!(open([Action::Shot, Action::Area, Action::Dash], vec![]).iter().all(|u| !matches!(u, Up::HealStrong | Up::ThrowWide)));
    assert!(open([Action::Heal, Action::Area, Action::Dash], vec![Up::HealStrong]).contains(&Up::HealWide));
    assert!(open([Action::Throw, Action::Area, Action::Dash], vec![Up::ThrowWide]).contains(&Up::ThrowSlow));
}

#[test]
fn heal_and_throw_numbers_are_read() {
    let max = new(4).squad[0].max_hp;
    let hurt = max * 3 / 5;
    let heal = |path: &str, value: i32, ups: Vec<Up>, wound: i32| {
        let mut s = fighting(ups, [Action::Heal, Action::Area, Action::Dash]);
        assert!(std::sync::Arc::make_mut(&mut s.balance).set(path, value));
        for f in &mut s.squad {
            f.hp = (f.max_hp - wound).max(1);
        }
        let hp = s.squad[0].hp;
        press(s, PRESS_ACT1).squad[0].hp - hp
    };
    assert_eq!(heal("upgrades.healStrongPercent", 0, vec![Up::HealStrong], hurt), heal("upgrades.healStrongPercent", 0, vec![], hurt));
    assert!(heal("upgrades.healStrongPercent", 60, vec![Up::HealStrong], hurt) > heal("upgrades.healStrongPercent", 30, vec![Up::HealStrong], hurt));
    let weak = max * 3 / 4;
    assert!(heal("upgrades.healLowPercent", 150, vec![Up::HealLow], weak) > heal("upgrades.healLowPercent", 0, vec![Up::HealLow], weak));
    let far = |value: i32| {
        let mut s = fighting(vec![Up::ThrowFar], [Action::Throw, Action::Area, Action::Dash]);
        assert!(std::sync::Arc::make_mut(&mut s.balance).set("upgrades.throwFarPercent", value));
        let s = step(s, &Input { pressed: PRESS_ACT1, aim_x: 0, aim_y: 0, ..Default::default() }).0;
        s.shots[0].left
    };
    assert!(far(80) > far(0));
}

fn first_shot(ups: Vec<Up>) -> Vec<Shot> {
    let s = fighting(ups, [Action::Shot, Action::Area, Action::Dash]);
    let (x, y) = (s.squad[0].x, s.squad[0].y);
    step(s, &Input { pressed: PRESS_ACT1, aim_x: x + 4000, aim_y: y, ..Default::default() }).0.shots
}

#[test]
fn new_shot_upgrades() {
    let plain = first_shot(vec![]);
    assert_eq!(plain.len(), 1);
    assert!(first_shot(vec![Up::ShotStrong, Up::ShotStrong])[0].damage > plain[0].damage);
    let volley = first_shot(vec![Up::ShotVolley, Up::ShotVolley]);
    assert_eq!(volley.len(), 3, "по выстрелу за ранг");
    assert!(volley[1].damage < volley[0].damage && volley[1].vy != volley[0].vy, "добавочные слабее и расходятся");
    assert!(volley[1].vy * volley[2].vy < 0 || volley[1].vy != volley[2].vy, "в разные стороны");
    assert!(ready_after(vec![Up::ShotQuick, Up::ShotQuick], Action::Shot) < ready_after(vec![], Action::Shot));
}

/// Урон, который получил вредитель на расстоянии `dx` справа от героя после способности на клавише `key`.
fn hurt_at(ups: Vec<Up>, actions: [Action; 3], key: u8, dx: i32) -> i32 {
    let mut s = fighting(ups, actions);
    for f in &mut s.squad {
        f.cooldown = 10_000;
    }
    let i = mouse_at(&mut s, dx, 0);
    let (x, y) = (s.squad[0].x, s.squad[0].y);
    let s = step(s, &Input { pressed: key, aim_x: x + dx, aim_y: y, ..Default::default() }).0;
    100_000 - s.pests[i].hp
}

#[test]
fn new_area_upgrades() {
    let acts = [Action::Dash, Action::Area, Action::Throw];
    assert!(hurt_at(vec![Up::AreaStrong, Up::AreaStrong], acts, PRESS_ACT2, 300) > hurt_at(vec![], acts, PRESS_ACT2, 300));
    let pulled = |ups: Vec<Up>| {
        let mut s = fighting(ups, acts);
        let i = mouse_at(&mut s, 1200, 0);
        let before = s.pests[i].x - s.squad[0].x;
        let s = press(s, PRESS_ACT2);
        before - (s.pests[i].x - s.squad[0].x)
    };
    assert!(pulled(vec![Up::AreaPull]) > pulled(vec![]) + 300, "подтягивает ближе");
    assert!(ready_after(vec![Up::AreaQuick], Action::Area) < ready_after(vec![], Action::Area));
}

#[test]
fn new_dash_upgrades() {
    let acts = [Action::Dash, Action::Area, Action::Throw];
    assert!(hurt_at(vec![Up::DashStrong, Up::DashStrong], acts, PRESS_ACT1, 1500) > hurt_at(vec![], acts, PRESS_ACT1, 1500));
    // Дальше конца рывка, но в расширенном радиусе: достаёт только «Рывок шире».
    let edge = |ups: Vec<Up>| {
        let mut s = fighting(ups, acts);
        let r = s.balance.abilities.dash_radius;
        for f in &mut s.squad {
            f.cooldown = 10_000;
        }
        let reach = s.balance.abilities.dash_length;
        let i = mouse_at(&mut s, reach + r + 300, 0);
        let (x, y) = (s.squad[0].x, s.squad[0].y);
        let s = step(s, &Input { pressed: PRESS_ACT1, aim_x: x + 9000, aim_y: y, ..Default::default() }).0;
        100_000 - s.pests[i].hp
    };
    assert_eq!(edge(vec![]), 0);
    assert!(edge(vec![Up::DashWide, Up::DashWide, Up::DashWide]) > 0);
    assert!(ready_after(vec![Up::DashQuick], Action::Dash) < ready_after(vec![], Action::Dash));
}

#[test]
fn new_slow_upgrades() {
    let acts = [Action::Dash, Action::Area, Action::Slow];
    assert!(hurt_at(vec![Up::SlowHit, Up::SlowHit], acts, PRESS_ACT3, 300) > hurt_at(vec![], acts, PRESS_ACT3, 300));
    let deep = |ups: Vec<Up>| {
        let mut s = fighting(ups, acts);
        let i = mouse_at(&mut s, 300, 0);
        press(s, PRESS_ACT3).pests[i].deep
    };
    assert_eq!(deep(vec![]), 0);
    assert_eq!(deep(vec![Up::SlowDeep, Up::SlowDeep]), 2);
    // Глубже замедлённый проходит за то же время меньше.
    let walked = |ups: Vec<Up>| {
        let mut s = fighting(ups, acts);
        let i = mouse_at(&mut s, 1000, 0);
        s.pests[i].target = Target::Work;
        let x0 = s.pests[i].x;
        let mut s = press(s, PRESS_ACT3);
        let id = s.pests[i].id;
        for f in &mut s.squad {
            f.cooldown = 10_000;
        }
        for _ in 0..20 {
            s = step(s, &Input::default()).0;
        }
        (x0 - s.pests.iter().find(|p| p.id == id).unwrap().x).abs()
    };
    assert!(walked(vec![Up::SlowDeep, Up::SlowDeep]) < walked(vec![]));
    assert!(ready_after(vec![Up::SlowQuick], Action::Slow) < ready_after(vec![], Action::Slow));
}

#[test]
fn new_shield_upgrades() {
    let acts = [Action::Shield, Action::Area, Action::Dash];
    let cast = |ups: Vec<Up>, far: i32| {
        let mut s = fighting(ups, acts);
        s.squad[1].x = s.squad[0].x + far;
        s.squad[1].y = s.squad[0].y;
        let s = press(s, PRESS_ACT1);
        (s.squad[1].shield, s.squad[0].shield_left)
    };
    let r = new(4).balance.abilities.shield_radius;
    assert_eq!(cast(vec![], r + 400).0, 0, "без улучшения вне круга");
    assert!(cast(vec![Up::ShieldWide, Up::ShieldWide], r + 400).0 > 0, "шире — в круге");
    assert!(cast(vec![Up::ShieldLong, Up::ShieldLong], 100).1 > cast(vec![], 100).1, "дольше держится");
    assert!(ready_after(vec![Up::ShieldQuick], Action::Shield) < ready_after(vec![], Action::Shield));
    // Отражение: вредитель, бивший карту со щитом, теряет здоровье.
    let thorns = |ups: Vec<Up>| {
        let mut s = fighting(ups, acts);
        s.squad[0].shield = 1000;
        s.squad[0].shield_left = 600;
        let i = mouse_at(&mut s, 200, 0);
        s.pests[i].cooldown = 0;
        s.pests[i].windup = 1; // замах уже кончается: удар на ближайшем шаге
        for f in &mut s.squad {
            f.cooldown = 10_000;
        }
        let s = step(s, &Input::default()).0;
        100_000 - s.pests[i].hp
    };
    assert_eq!(thorns(vec![]), 0);
    assert!(thorns(vec![Up::ShieldReflect, Up::ShieldReflect]) > 0);
}

#[test]
fn the_new_chains_follow_their_predecessors() {
    let s = new(4);
    let u = &s.balance.upgrades;
    let open = |actions: [Action; 3], ups: Vec<Up>| upgrades::available(&actions, 4, &ups, u.combo_need as u8, u.rank_max as u8, true);
    let acts = [Action::Shield, Action::Shot, Action::Slow];
    assert!(!open(acts, vec![]).contains(&Up::ShotVolley), "залп закрыт без цепочки");
    assert!(open(acts, vec![Up::Reach, Up::ShotPierce, Up::ShotStrong]).contains(&Up::ShotVolley));
    assert!(open(acts, vec![Up::Stand, Up::ShieldStrong, Up::ShieldWide]).contains(&Up::ShieldReflect));
    assert!(open(acts, vec![Up::SlowWide, Up::SlowHit]).contains(&Up::SlowDeep));
}

fn set(s: &mut State, path: &str, v: i32) {
    assert!(std::sync::Arc::make_mut(&mut s.balance).set(path, v), "нет числа {path}");
}

#[test]
fn quick_and_wide_numbers_are_read() {
    let ready = |path: &str, v: i32, ups: Vec<Up>, action: Action| {
        let mut s = fighting(ups, [action, Action::Area, Action::Dash]);
        set(&mut s, path, v);
        let (m, q, b) = (s.mods.clone(), s.quick, s.balance.clone());
        refit(&mut s.squad[0], &m, q, &b);
        press(s, PRESS_ACT1).squad[0].ready[0]
    };
    assert!(ready("upgrades.slowQuickCut", 25, vec![Up::SlowQuick], Action::Slow) < ready("upgrades.slowQuickCut", 0, vec![Up::SlowQuick], Action::Slow));
    assert!(ready("upgrades.dashQuickCut", 25, vec![Up::DashQuick], Action::Dash) < ready("upgrades.dashQuickCut", 0, vec![Up::DashQuick], Action::Dash));
    assert!(ready("upgrades.shieldQuickCut", 25, vec![Up::ShieldQuick], Action::Shield) < ready("upgrades.shieldQuickCut", 0, vec![Up::ShieldQuick], Action::Shield));
    assert!(ready("upgrades.healQuickCut", 25, vec![Up::HealQuick], Action::Heal) < ready("upgrades.healQuickCut", 0, vec![Up::HealQuick], Action::Heal));
    let healed_far = |v: i32| {
        let mut s = fighting(vec![Up::HealWide], [Action::Heal, Action::Area, Action::Dash]);
        set(&mut s, "upgrades.healWidePercent", v);
        s.squad[1].x = s.squad[0].x + s.balance.abilities.heal_radius + 500;
        s.squad[1].y = s.squad[0].y;
        s.squad[1].hp = 1;
        press(s, PRESS_ACT1).squad[1].hp
    };
    assert_eq!(healed_far(0), 1);
    assert!(healed_far(80) > 1);
}

#[test]
fn slow_depth_and_reflect_numbers_are_read() {
    let acts = [Action::Dash, Action::Area, Action::Slow];
    let walked = |v: i32| {
        let mut s = fighting(vec![Up::SlowDeep, Up::SlowDeep], acts);
        set(&mut s, "upgrades.slowDeepPercent", v);
        let i = mouse_at(&mut s, 1000, 0);
        s.pests[i].target = Target::Work;
        let (id, x0) = (s.pests[i].id, s.pests[i].x);
        let mut s = press(s, PRESS_ACT3);
        for f in &mut s.squad {
            f.cooldown = 10_000;
        }
        for _ in 0..20 {
            s = step(s, &Input::default()).0;
        }
        (x0 - s.pests.iter().find(|p| p.id == id).unwrap().x).abs()
    };
    assert!(walked(60) < walked(0));
    let thorns = |v: i32| {
        let mut s = fighting(vec![Up::ShieldReflect], [Action::Shield, Action::Area, Action::Dash]);
        set(&mut s, "upgrades.shieldReflectPercent", v);
        s.squad[0].shield = 1000;
        s.squad[0].shield_left = 600;
        let i = mouse_at(&mut s, 200, 0);
        s.pests[i].cooldown = 0;
        s.pests[i].windup = 1; // замах уже кончается: удар на ближайшем шаге
        for f in &mut s.squad {
            f.cooldown = 10_000;
        }
        100_000 - step(s, &Input::default()).0.pests[i].hp
    };
    assert_eq!(thorns(0), 0);
    assert!(thorns(80) > 0);
}

fn quiet_fighters(s: &mut State) {
    for f in &mut s.squad {
        f.cooldown = 10_000;
    }
}

#[test]
fn area_far_strikes_where_the_mouse_is() {
    let acts = [Action::Dash, Action::Area, Action::Throw];
    let hurt = |ups: Vec<Up>| {
        let mut s = fighting(ups, acts);
        quiet_fighters(&mut s);
        let i = mouse_at(&mut s, 3500, 0);
        let (x, y) = (s.squad[0].x, s.squad[0].y);
        let s = step(s, &Input { pressed: PRESS_ACT2, aim_x: x + 3500, aim_y: y, ..Default::default() }).0;
        100_000 - s.pests[i].hp
    };
    assert_eq!(hurt(vec![]), 0);
    assert!(hurt(vec![Up::AreaFar, Up::AreaFar]) > 0);
}

#[test]
fn dash_combos_hit_shield_and_heal_along_the_way() {
    let acts = [Action::Dash, Action::Area, Action::Throw];
    let len = new(4).balance.abilities.dash_length;
    let go = |ups: Vec<Up>| {
        let mut s = fighting(ups, acts);
        quiet_fighters(&mut s);
        let mid = mouse_at(&mut s, len / 2, 0);
        let (x, y) = (s.squad[0].x, s.squad[0].y);
        // Карта 1 у места приземления, ранена, без щита.
        s.squad[1].x = x + len;
        s.squad[1].y = y;
        s.squad[1].hp = 1;
        let s = step(s, &Input { pressed: PRESS_ACT1, aim_x: x + len, aim_y: y, ..Default::default() }).0;
        (100_000 - s.pests[mid].hp, s.squad[1].shield, s.squad[1].hp)
    };
    let plain = go(vec![]);
    assert_eq!(plain.0, 0);
    assert!(go(vec![Up::DashSweep, Up::DashSweep]).0 > 0, "бьёт по пути");
    assert!(go(vec![Up::DashShield]).1 > plain.1, "щит у места приземления");
    assert!(go(vec![Up::DashHeals]).2 > plain.2, "лечит тех, мимо кого прошёл");
}

#[test]
fn shield_combos_heal_the_card_and_push_pests() {
    let acts = [Action::Shield, Action::Area, Action::Dash];
    let after_hit = |ups: Vec<Up>| {
        let mut s = fighting(ups, acts);
        s.squad[0].shield = 1000;
        s.squad[0].shield_left = 600;
        s.squad[0].hp = s.squad[0].max_hp - 40;
        let hp = s.squad[0].hp;
        let i = mouse_at(&mut s, 200, 0);
        s.pests[i].cooldown = 0;
        s.pests[i].windup = 1; // замах уже кончается: удар на ближайшем шаге
        quiet_fighters(&mut s);
        step(s, &Input::default()).0.squad[0].hp - hp
    };
    assert!(after_hit(vec![Up::ShieldHeals, Up::ShieldHeals]) > after_hit(vec![]), "щит лечит");
    let pushed = |ups: Vec<Up>| {
        let mut s = fighting(ups, acts);
        quiet_fighters(&mut s);
        let i = mouse_at(&mut s, 900, 0);
        let before = s.pests[i].x;
        peak_push(press(s, PRESS_ACT1), i, before)
    };
    assert!(pushed(vec![Up::ShieldKnock]) > pushed(vec![]) + 300, "отбрасывает");
}

#[test]
fn the_combos_need_their_two_themes() {
    let s = new(4);
    let u = &s.balance.upgrades;
    let acts = [Action::Shield, Action::Dash, Action::Heal];
    let open = |ups: Vec<Up>| upgrades::available(&acts, 4, &ups, u.combo_need as u8, u.rank_max as u8, true);
    assert!(!open(vec![]).contains(&Up::ShieldHeals));
    // Защита ×2 (стойка и крепкий щит) и Лечение ×2: открывается «Щит лечит».
    let ups = vec![Up::Stand, Up::ShieldStrong, Up::HealStrong, Up::HealWide];
    assert!(open(ups).contains(&Up::ShieldHeals));
    assert!(!open(vec![Up::Stand, Up::ShieldStrong, Up::HealStrong]).contains(&Up::ShieldHeals), "лечения мало");
    assert_eq!(upgrades::ALL.iter().filter(|&&u| upgrades::is_combo(u)).count(), 9);
    assert_eq!(upgrades::ALL.len(), 50);
}

#[test]
fn removing_an_upgrade_option_is_limited_and_the_option_does_not_return() {
    let mut s = after_wave(4, 1);
    let limit = s.balance.effects.remove_max;
    for n in 0..limit {
        let gone = s.squad[0].menu[0];
        s = run(s, Command::RemoveUpgrade { slot: 0, index: 0 }).unwrap();
        assert_eq!(s.squad[0].menu.len(), 3, "место занял другой вариант");
        assert!(!s.squad[0].menu.contains(&gone));
        assert!(s.squad[0].banned.contains(&gone), "{n}");
    }
    assert_eq!(banned_total(&s) as i32, limit);
    assert_eq!(run(s.clone(), Command::RemoveUpgrade { slot: 0, index: 0 }).unwrap_err(), "removeMax");
    // Наградой и предметом предел общий.
    assert_eq!(run(s.clone(), Command::Remove { of: OfferKind::Rewards, index: 0 }).unwrap_err(), "removeMax");
    // Убранное по-прежнему можно взять очком (очко любое открытое).
    let gone = s.squad[0].banned[0];
    assert!(upgrades_open(&s, 0).contains(&gone));
    // Новые предложения после волны убранное не показывают.
    for _ in 0..5 {
        if let Ok(next) = run(s.clone(), Command::MoreUpgrades { slot: 0 }) {
            s = next;
        }
    }
    assert!(s.squad[0].banned.iter().all(|b| !s.squad[0].menu.contains(b)));
}

#[test]
fn combo_and_dash_numbers_are_read() {
    let acts = [Action::Dash, Action::Area, Action::Throw];
    let len = new(4).balance.abilities.dash_length;
    let healed = |v: i32| {
        let mut s = fighting(vec![Up::DashHeals], acts);
        set(&mut s, "upgrades.dashHealsPercent", v);
        quiet_fighters(&mut s);
        let (x, y) = (s.squad[0].x, s.squad[0].y);
        s.squad[1].x = x + len;
        s.squad[1].y = y;
        s.squad[1].hp = 1;
        step(s, &Input { pressed: PRESS_ACT1, aim_x: x + len, aim_y: y, ..Default::default() }).0.squad[1].hp
    };
    assert!(healed(100) > healed(0));
    let twice = |v: i32| {
        let mut s = fighting(vec![Up::DashTwice], acts);
        set(&mut s, "upgrades.dashTwicePercent", v);
        quiet_fighters(&mut s);
        let i = mouse_at(&mut s, 300, 0);
        let (x, y) = (s.squad[0].x, s.squad[0].y);
        let s = step(s, &Input { pressed: PRESS_ACT1, aim_x: x + len, aim_y: y, ..Default::default() }).0;
        100_000 - s.pests[i].hp
    };
    assert!(twice(150) > twice(0));
    let shield = [Action::Shield, Action::Area, Action::Dash];
    let hp_after = |v: i32| {
        let mut s = fighting(vec![Up::ShieldHeals], shield);
        set(&mut s, "upgrades.shieldHealsPercent", v);
        s.squad[0].shield = 1000;
        s.squad[0].shield_left = 600;
        s.squad[0].hp = s.squad[0].max_hp - 40;
        let i = mouse_at(&mut s, 200, 0);
        s.pests[i].cooldown = 0;
        s.pests[i].windup = 1; // замах уже кончается: удар на ближайшем шаге
        quiet_fighters(&mut s);
        step(s, &Input::default()).0.squad[0].hp
    };
    assert!(hp_after(100) > hp_after(0));
    let pushed = |v: i32| {
        let mut s = fighting(vec![Up::ShieldKnock], shield);
        set(&mut s, "upgrades.shieldKnock", v);
        quiet_fighters(&mut s);
        let i = mouse_at(&mut s, 900, 0);
        let before = s.pests[i].x;
        peak_push(press(s, PRESS_ACT1), i, before)
    };
    assert!(pushed(3000) > pushed(0));
}

#[test]
fn dash_shape_numbers_are_read() {
    let acts = [Action::Dash, Action::Area, Action::Throw];
    let len = new(4).balance.abilities.dash_length;
    let hurt_beside = |path: &str, v: i32, up: Up, dx: i32, dy: i32| {
        let mut s = fighting(vec![up], acts);
        set(&mut s, path, v);
        quiet_fighters(&mut s);
        let (x, y) = (s.squad[0].x, s.squad[0].y);
        let i = mouse_at(&mut s, dx, dy);
        let s = step(s, &Input { pressed: PRESS_ACT1, aim_x: x + len, aim_y: y, ..Default::default() }).0;
        100_000 - s.pests[i].hp
    };
    // Рядом с концом рывка, но вне обычного радиуса.
    let r = new(4).balance.abilities.dash_radius;
    assert!(hurt_beside("upgrades.dashWidePercent", 80, Up::DashWide, len, r + 300) > hurt_beside("upgrades.dashWidePercent", 0, Up::DashWide, len, r + 300));
    assert!(hurt_beside("upgrades.dashSweepPercent", 150, Up::DashSweep, len / 2, 0) > hurt_beside("upgrades.dashSweepPercent", 0, Up::DashSweep, len / 2, 0));
    let shield = |v: i32| {
        let mut s = fighting(vec![Up::DashShield], acts);
        set(&mut s, "upgrades.dashShieldPercent", v);
        quiet_fighters(&mut s);
        let (x, y) = (s.squad[0].x, s.squad[0].y);
        s.squad[1].x = x + len;
        s.squad[1].y = y;
        step(s, &Input { pressed: PRESS_ACT1, aim_x: x + len, aim_y: y, ..Default::default() }).0.squad[1].shield
    };
    assert!(shield(150) > shield(0));
}


/// Выстрел идёт строго на курсор; вредитель у курсора помечается для более широкого попадания.
#[test]
fn shot_flies_straight_at_the_cursor_and_marks_the_pest_near_it() {
    let mut s = fighting(vec![], [Action::Shot, Action::Area, Action::Dash]);
    let (x, y) = (s.squad[0].x, s.squad[0].y);
    let near = mouse_at(&mut s, 2000, 500);
    let near_id = s.pests[near].id;
    let s = step(s, &Input { pressed: PRESS_ACT1, aim_x: x + 2000, aim_y: y, ..Default::default() }).0;
    let shot = &s.shots[0];
    assert_eq!(shot.vy, 0, "направление не отклоняется к вредителю");
    assert!(shot.vx > 0);
    assert_eq!(shot.assist, near_id, "вредитель в пределах 1200 от курсора");

    let mut s = fighting(vec![], [Action::Shot, Action::Area, Action::Dash]);
    let (x, y) = (s.squad[0].x, s.squad[0].y);
    mouse_at(&mut s, 2000, 5000);
    let s = step(s, &Input { pressed: PRESS_ACT1, aim_x: x + 2000, aim_y: y, ..Default::default() }).0;
    assert_eq!(s.shots[0].assist, 0, "далеко от курсора помощи нет");
}

/// Быстрый выстрел задевает вредителя, мимо которого проходит между двумя шагами.
#[test]
fn shot_does_not_skip_a_pest_between_steps() {
    let mut s = fighting(vec![], [Action::Shot, Action::Area, Action::Dash]);
    let (x, y) = (s.squad[0].x, s.squad[0].y);
    let reach = s.balance.abilities.shot_hit_radius;
    let speed = s.balance.abilities.shot_speed;
    // Между шагами 0 и 1 (на x = speed и 2·speed) расстояние до точек больше радиуса, до отрезка — меньше.
    let dy = reach - 30;
    let i = mouse_at(&mut s, speed * 3 / 2, dy);
    s.pests[i].speed = 0;
    let before = s.pests[i].hp;
    let mut s = step(s, &Input { pressed: PRESS_ACT1, aim_x: x + 4000, aim_y: y, ..Default::default() }).0;
    for _ in 0..4 {
        s = step(s, &Input { aim_x: x + 4000, aim_y: y, ..Default::default() }).0;
    }
    assert!(s.pests[i].hp < before, "выстрел задел вредителя на отрезке");
}
