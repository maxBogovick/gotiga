//! Улучшения карт версии 3: предложение, выбор, ранги, сочетания, свободные очки,
//! действие улучшений (план `TASKS-DEFENCE-TREE-V3.md`).

mod common;

use common::{card, setup, setup_v3};
use defence_core::upgrades::{self, Theme, Up};
use defence_core::*;

fn new(level: u8) -> State {
    new_game(&setup_v3(3, 3, level, false))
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
    let mut st = setup_v3(3, 3, 4, false);
    // Карта с рывком, площадью и замедлением: все три способности есть.
    let mut c = card(5, 6, 2, 1, "slow");
    c.race = "people".into();
    st.squad[0] = Member::v3(c, 4);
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
    s = run(s, Command::Retake { slot: 0, branch: 0 }).unwrap();
    assert_eq!(s.squad[0].ups.len(), 1);
    assert_eq!(s.squad[0].points, 1);
    assert_eq!(s.dust, dust - balance::Balance::default().effects.retake_price);
    assert_eq!(run(s, Command::Retake { slot: 0, branch: 0 }).unwrap_err(), "retakenAlready");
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
    s = run(s, Command::Retake { slot: 0, branch: 0 }).unwrap();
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
        press(s, PRESS_ACT2).pests[i].x - before
    };
    assert!(pushed(vec![Up::AreaKnock]) > pushed(vec![]) + 400);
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
fn old_games_do_not_write_the_new_fields() {
    let v = serde_json::to_value(new_game(&setup(1, 3, 1, false))).unwrap();
    assert!(v.get("freePoints").is_none());
    for f in v["squad"].as_array().unwrap() {
        assert!(f.get("ups").is_none() && f.get("menu").is_none());
        assert!(f["card"].get("pool").is_none());
    }
}

/// Бот играет партии с улучшениями версии 3 и доходит до конца.
#[test]
fn a_bot_plays_version_three_games() {
    for profile in bot::PROFILES {
        let r = bot::run_with(&setup_v3(2, 3, 4, false), profile);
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
                let r = bot::run_with(&setup_v3(seed, size, level, false), profile);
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
    let mut st = setup_v3(3, 3, 4, false);
    let mut c = card(5, 6, 2, 1, "slow");
    c.race = "people".into();
    st.squad[0] = Member::v3(c, 4);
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
                let (w, c) = play_target(&setup_v3(seed, size, level, false), t);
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
                let mut st = setup_v3(seed, size, level, false);
                for m in st.squad.iter_mut() {
                    m.pool = false;
                }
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
    let mut st = setup_v3(3, 3, 4, false);
    let mut c = card(5, 6, 2, 1, "slow");
    c.race = "people".into();
    st.squad[0] = Member::v3(c, 4);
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
    let mut st = setup_v3(3, 3, 4, false);
    let mut c = card(5, 6, 2, 1, "slow");
    c.race = "people".into();
    st.squad[0] = Member::v3(c, 4);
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
