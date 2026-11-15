//! Партии целиком: повторяемость, переигровка записи и грубый замер сложности
//! ботами. Поменяли числа — смотреть вывод `cargo test -- --nocapture`.

use defence_core::card::CardStats;
use defence_core::ground::LandKind;
use defence_core::replay::{play_wave, Recorder, WaveLog};
use defence_core::*;

fn card(power: i32, health: i32, armor: i32, reach: i32, verb: &str) -> CardStats {
    CardStats { power, health, armor, ward: 0, reach, step: 1, verbs: vec![verb.into()], race: String::new() }
}

/// Отряд средней силы с полки: рубака, лучник, лекарь.
fn setup(seed: u64) -> Setup {
    setup_at(seed, 1)
}

/// Тот же отряд с уровнем обороны `level` у каждой карты.
fn setup_at(seed: u64, level: u8) -> Setup {
    let squad = [card(5, 6, 2, 1, ""), card(4, 5, 0, 3, "damage"), card(3, 7, 0, 2, "heal")]
        .into_iter()
        .map(|stats| Member { stats, level, ..Default::default() })
        .collect();
    // Игрок этого файла не покупает и не подбирает оружие: его калитки считаны для игры без него.
    let mut balance = balance::Balance::default();
    balance.weapons.on = 0;
    Setup { seed, work: WorkSpec { health: 100, armor: 0, material: Material::Cloth }, squad, balance, ..Default::default() }
}

/// Никто ничего не нажимает: карты стоят на местах и бьют сами.
fn idle(_: &State) -> Input {
    Input::default()
}

/// Идти к (gx, gy), мышь — на (ax, ay).
fn walk(f: &Fighter, gx: i32, gy: i32, ax: i32, ay: i32) -> Input {
    let mut held = 0;
    let gap = 600;
    if gx > f.x + gap {
        held |= HELD_RIGHT;
    }
    if gx < f.x - gap {
        held |= HELD_LEFT;
    }
    if gy > f.y + gap {
        held |= HELD_DOWN;
    }
    if gy < f.y - gap {
        held |= HELD_UP;
    }
    Input { held, pressed: 0, aim_x: ax, aim_y: ay, auto: false, drop: 0 }
}

/// Простой игрок: ведёт героя к вредителю, который ближе всех к работе, и
/// жмёт способности, как только они готовы. Луч солнца перекрывает собой:
/// встаёт на линию между лучом и работой.
fn player(s: &State) -> Input {
    let f = &s.squad[s.control as usize];
    let beam = s.pests.iter().find(|p| p.kind.is_beam());
    let nearest = s.pests.iter().filter(|p| p.kind.targetable()).min_by_key(|p| {
        let dx = (p.x - CENTER_X) as i64;
        let dy = (p.y - CENTER_Y) as i64;
        dx * dx + dy * dy
    });
    let (ax, ay) = nearest.map_or((CENTER_X, CENTER_Y), |p| (p.x, p.y));
    let (gx, gy) = match beam {
        Some(b) => ((b.x + CENTER_X) / 2, (b.y + CENTER_Y) / 2),
        None => (ax, ay),
    };
    if nearest.is_none() && beam.is_none() {
        return Input::default();
    }
    let mut i = walk(f, gx, gy, ax, ay);
    if s.tick.is_multiple_of(2) {
        i.pressed = PRESS_ACT1 | PRESS_ACT2 | PRESS_ACT3;
    }
    i
}

/// Тот же игрок, но медленнее человека не бывает: способность — раз в две
/// секунды, и только одна за раз.
fn slow_player(s: &State) -> Input {
    let mut i = player(s);
    i.pressed = match s.tick % 60 {
        0 => PRESS_ACT1,
        20 => PRESS_ACT2,
        40 => PRESS_ACT3,
        _ => 0,
    };
    i
}

/// Только водит героя и держит мышь на вредителе: способности срабатывают сами.
fn auto_player(s: &State) -> Input {
    Input { pressed: 0, auto: true, ..player(s) }
}

/// Между волнами: первая награда, очки дерева по веткам по кругу, земли —
/// соль, лента и лампа у работы, покупки — что по карману, починка и лечение,
/// если плохо. `shop` ложно — только награда.
fn between(mut s: State, shop: bool) -> State {
    let run = |s: State, cmd: Command| command(s.clone(), &cmd).map_or(s, |r| r.0);
    if !s.offer.is_empty() {
        s = run(s, Command::Reward { index: 0 });
    }
    if !shop {
        return s;
    }
    for slot in 0..s.squad.len() as u8 {
        while s.squad[slot as usize].points > 0 && !s.squad[slot as usize].menu.is_empty() {
            let before = s.squad[slot as usize].points;
            s = run(s, Command::Pick { slot, index: 0 });
            if s.squad[slot as usize].points == before {
                break;
            }
        }
    }
    let spots = [(LandKind::Salt, 6u8, 4u8), (LandKind::Tape, 9, 5), (LandKind::Lamp, 7, 2), (LandKind::Tape, 6, 6)];
    for (land, cx, cy) in spots {
        s = run(s, Command::Place { land, cx, cy });
    }
    if s.work.hp * 2 < s.work.max_hp {
        s = run(s, Command::Repair);
    }
    if s.squad.iter().any(|f| f.fallen || f.hp * 2 < f.max_hp) {
        s = run(s, Command::Heal);
    }
    for _ in 0..4 {
        s = run(s, Command::Buy { index: 0 });
    }
    s
}

struct Outcome {
    phase: Phase,
    /// Сколько волн пройдено.
    cleared: u8,
    work_hp: i32,
    seconds: Vec<u32>,
    dust: i32,
    logs: Vec<WaveLog>,
    /// Урон работе: от кого (вид вредителя или пятна) и сколько.
    harm: std::collections::BTreeMap<String, i32>,
    end: State,
}

fn play_with(setup: &Setup, bot: fn(&State) -> Input, shop: bool) -> Outcome {
    let mut s = new_game(setup);
    let mut seconds = Vec::new();
    let mut logs = Vec::new();
    let mut rec = Recorder::default();
    let mut harm = std::collections::BTreeMap::new();
    loop {
        match s.phase {
            Phase::Ready => {
                s = between(s, shop);
                s = begin_wave(s).0;
                rec = Recorder::default();
            }
            Phase::Fighting => {
                let input = bot(&s);
                rec.note(s.tick + 1, &input);
                let (next, ev) = step(s, &input);
                for e in &ev {
                    if let Event::Hit { by, to: Who::Work, amount, .. } = e {
                        let who = match by {
                            Who::Pest(id) => next
                                .pests
                                .iter()
                                .find(|p| p.id == *id)
                                .map_or("?".to_string(), |p| format!("{:?}", p.kind)),
                            Who::Puddle => "пятна".to_string(),
                            _ => "другое".to_string(),
                        };
                        *harm.entry(who).or_insert(0) += amount;
                    }
                }
                if ev.iter().any(|e| matches!(e, Event::WaveCleared { .. } | Event::Lost)) {
                    seconds.push(next.tick / STEPS_PER_SECOND);
                    logs.push(std::mem::take(&mut rec.log));
                }
                s = next;
                if s.tick >= replay::MAX_WAVE_STEPS {
                    let left: Vec<_> = s.pests.iter().map(|p| (p.kind, p.x, p.y, p.hp, p.target)).collect();
                    panic!("волна {} не кончается: {left:?}, выходить {}", s.wave + 1, s.spawns.len());
                }
            }
            Phase::Won | Phase::Lost => break,
        }
    }
    let cleared = s.wave.min(s.waves);
    Outcome { phase: s.phase, cleared, work_hp: s.work.hp, seconds, dust: s.dust_earned, logs, harm, end: s }
}

fn play(setup: &Setup, bot: fn(&State) -> Input) -> Outcome {
    play_with(setup, bot, true)
}

/// Переиграть партию по записям волн тем же путём, что сервер: состояние
/// между волнами, затем `play_wave`.
fn replay_all(setup: &Setup, logs: &[WaveLog], shop: bool) -> State {
    let mut s = new_game(setup);
    for log in logs {
        s = between(s, shop);
        s = play_wave(s, log).expect("запись переигрывается").0;
    }
    s
}

#[test]
fn same_log_same_game() {
    for seed in [1, 2, 99] {
        let a = play(&setup(seed), player);
        let b = replay_all(&setup(seed), &a.logs, true);
        assert_eq!(a.end, b, "зерно {seed}");
    }
}

#[test]
fn replay_with_auto_and_slow_players() {
    for bot in [auto_player as fn(&State) -> Input, slow_player] {
        let a = play(&setup(7), bot);
        assert_eq!(a.end, replay_all(&setup(7), &a.logs, true));
    }
}

#[test]
fn replay_refuses_an_unfinished_wave() {
    let a = play(&setup(3), player);
    let mut log = a.logs[0].clone();
    log.steps /= 2;
    log.changes.retain(|c| c.at <= log.steps);
    let s = between(new_game(&setup(3)), true);
    assert_eq!(play_wave(s, &log).unwrap_err(), "unfinished");
}

#[test]
fn replay_refuses_a_bad_log() {
    let s = new_game(&setup(3));
    let log = WaveLog { changes: vec![Default::default()], steps: 10 };
    assert_eq!(play_wave(s, &log).unwrap_err(), "badLog");
}

#[test]
fn log_is_small() {
    let a = play(&setup(1), auto_player);
    for log in &a.logs {
        let bytes = serde_json::to_string(log).unwrap().len();
        assert!(bytes < 120_000, "запись волны {bytes} байт");
    }
}

#[test]
fn state_survives_serde_midway() {
    let mut s = begin_wave(new_game(&setup(5))).0;
    for _ in 0..400 {
        s = step(s.clone(), &player(&s)).0;
    }
    let text = serde_json::to_string(&s).unwrap();
    let back: State = serde_json::from_str(&text).unwrap();
    assert_eq!(back, s);
    let a = step(s.clone(), &player(&s));
    let b = step(back.clone(), &player(&back));
    assert_eq!(a, b);
}

#[test]
fn different_seeds_differ() {
    let a = play(&setup(1), idle);
    let b = play(&setup(2), idle);
    assert_ne!(a.end, b.end);
}

#[test]
fn standing_still_loses() {
    let mut lost = 0;
    for seed in 1..=10 {
        let o = play_with(&setup(seed), idle, false);
        println!("стоят: зерно {seed} — {:?}, волн {}, работа {}", o.phase, o.cleared, o.work_hp);
        if o.phase == Phase::Lost {
            lost += 1;
        }
    }
    assert!(lost >= 9, "без игрока работа устояла слишком часто: проиграно {lost} из 10");
}

fn report(name: &str, setup: impl Fn(u64) -> Setup, bot: fn(&State) -> Input) -> (u32, u32) {
    let mut won = 0;
    let mut waves = 0;
    for seed in 1..=10 {
        let o = play(&setup(seed), bot);
        println!(
            "{name}: зерно {seed} — {:?}, волн {}, работа {}, пыль {}, секунд {:?}, урон {:?}",
            o.phase, o.cleared, o.work_hp, o.dust, o.seconds, o.harm
        );
        won += u32::from(o.phase == Phase::Won);
        waves += u32::from(o.cleared);
    }
    (won, waves)
}

#[test]
fn simple_player_level_one_goes_far_but_not_always_through() {
    let (won, waves) = report("игрок, уровень 1", setup, player);
    // Калитка плана: новичок с уровнем 1 проходит 3–5 волн из 10. Бот играет
    // ровнее человека, поэтому ему можно больше, но не всё подряд.
    assert!(waves >= 10 * 4, "бот прошёл всего {waves} волн за 10 партий");
    assert!(won <= 7, "уровень 1 выигрывает почти всегда: {won} из 10");
}

#[test]
fn auto_player_reaches_the_cat() {
    let (_, waves) = report("автоудар, уровень 1", setup, auto_player);
    assert!(waves >= 10 * 4, "с автоударом пройдено всего {waves} волн");
}

#[test]
fn top_level_squad_wins_often_but_not_always() {
    let (won, _) = report("игрок, уровень 10", |seed| setup_at(seed, level::LEVEL_MAX), player);
    assert!(won >= 5, "отряд с потолком уровня выиграл только {won} из 10");
    // Калитка плана «не чаще 80 %» на десяти зёрнах не различает 80 и 90 %; точнее ловит
    // таблица бота (`tests/difficulty.rs`): здесь только «не все десять».
    assert!(won <= 9, "отряд с потолком уровня выиграл {won} из 10");
}

#[test]
fn hard_is_harder() {
    let hard = |seed| Setup { hard: true, ..setup_at(seed, level::LEVEL_MAX) };
    let (won_hard, waves_hard) = report("тяжёлый, уровень 10", hard, player);
    let (won, waves) = report("обычный, уровень 10", |seed| setup_at(seed, level::LEVEL_MAX), player);
    assert!(waves_hard < waves || won_hard < won, "«Тяжёлый» не тяжелее");
}

#[test]
fn trial_stops_after_three_waves() {
    let s = new_game(&Setup { wave_limit: Some(3), ..setup(1) });
    assert_eq!(s.waves, 3);
}

fn pest(id: u32, kind: PestKind, x: i32, y: i32) -> Pest {
    let hp = kind.numbers().hp;
    Pest {
        id,
        kind,
        x,
        y,
        hp,
        max_hp: hp,
        cooldown: 0,
        target: Target::Work,
        slow_left: 0,
        deep: 0,
        // У луча точка пути — окно, из которого он светит.
        wx: if kind == PestKind::Sunbeam { x } else { 0 },
        wy: if kind == PestKind::Sunbeam { y } else { 0 },
        blocked: 0,
        drip: 90,
        life: balance::Balance::default().pests.sunbeam_life as u16,
        speed: 100,
        variant: 0,
        windup: 0,
        loot: 0,
        kx: 0,
        ky: 0,
    }
}

#[test]
fn auto_fires_only_with_a_pest_at_the_mouse() {
    let mut s = begin_wave(new_game(&setup(4))).0;
    s.spawns.clear();
    s.pests.clear();
    let f = s.squad[0].clone();
    assert_eq!(auto_presses(&s, f.x, f.y - 2000), 0);
    s.pests.push(pest(99, PestKind::Mouse, f.x, f.y - 2000));
    // Рывок у ближней карты: вредитель в 2000, рывок достаёт.
    assert_ne!(auto_presses(&s, f.x, f.y - 2000) & PRESS_ACT1, 0);
    // Мышь в стороне от вредителя — ничего.
    assert_eq!(auto_presses(&s, f.x + 5000, f.y) & PRESS_ACT1, 0);
    // Луч солнца способностям не цель.
    s.pests[0].kind = PestKind::Sunbeam;
    assert_eq!(auto_presses(&s, f.x, f.y - 2000), 0);
}

/// Волна без вредителей: следующий шаг её закончит.
fn emptied(seed: u64) -> State {
    let mut s = begin_wave(new_game(&setup(seed))).0;
    s.pests.clear();
    s.spawns.clear();
    // Про босса — свои тесты ниже.
    s.boss_called = true;
    s
}

/// Волна, которая сама не кончится: один вредитель выйдет очень нескоро.
fn held_open(mut s: State) -> State {
    s.pests.clear();
    s.spawns = vec![Spawn::edge(99_999, PestKind::Mouse, Side::Top, 100)];
    s
}

#[test]
fn reward_after_wave_then_next_wave() {
    let mut s = emptied(3);
    s.work.hp = 50;
    let (s, _) = step(s, &Input::default());
    assert_eq!(s.offer.len(), 3);
    let mut seen = s.offer.clone();
    seen.dedup();
    assert_eq!(seen.len(), 3, "награды повторяются");
    // Пока награда не взята, волна не начинается.
    let (same, ev) = begin_wave(s.clone());
    assert_eq!(same, s);
    assert!(ev.is_empty());
    let first = s.offer[0];
    let (s, ev) = choose_reward(s, 0);
    assert_eq!(ev, vec![Event::RewardTaken { reward: first }]);
    assert!(s.offer.is_empty());
    let (s, _) = begin_wave(s);
    assert_eq!(s.phase, Phase::Fighting);
}

#[test]
fn repair_not_offered_to_a_whole_work() {
    for seed in 1..=30 {
        let (s, _) = step(emptied(seed), &Input::default());
        assert!(!s.offer.contains(&Reward::Repair));
    }
}

#[test]
fn repair_heals_the_work_and_its_marks() {
    let mut s = new_game(&setup(3));
    s.work.hp = 40;
    s.work.marks = 2;
    s.offer = vec![Reward::Repair];
    let (s, _) = choose_reward(s, 0);
    assert_eq!(s.work.hp, 65);
    assert_eq!(s.work.marks, 1);
}

#[test]
fn wave_gives_dust_points_and_a_shop() {
    let (s, ev) = step(emptied(3), &Input::default());
    assert!(ev.contains(&Event::WaveCleared { wave: 0, dust: shop::wave_dust(0) }));
    assert_eq!(s.dust, shop::wave_dust(0));
    assert_eq!(s.shop.len(), s.balance.economy.offer_size as usize);
    assert!(s.shop.iter().all(|i| !i.locked()), "закрытый предмет в «Магазине»");
    assert!(s.squad.iter().all(|f| f.points == 1));
}

#[test]
fn shop_takes_dust_and_refuses_without_it() {
    let (mut s, _) = step(emptied(3), &Input::default());
    s.dust = 0;
    assert_eq!(command(s.clone(), &Command::Buy { index: 0 }).unwrap_err(), "noDust");
    s.dust = 100;
    let item = s.shop[0];
    let (s, ev) = command(s, &Command::Buy { index: 0 }).unwrap();
    assert_eq!(s.dust, 100 - item.price());
    assert_eq!(ev, vec![Event::Bought { item, price: item.price() }]);
    assert_eq!(s.shop.len(), s.balance.economy.offer_size as usize - 1);
    assert_eq!(owned(&s, item), 1);
}

#[test]
fn bought_armour_reaches_a_replaced_helper() {
    let (mut s, _) = step(emptied(3), &Input::default());
    s.dust = 100;
    s.shop = vec![shop::Item::ArmorAll];
    let before = s.squad[1].armor;
    let (s, _) = command(s, &Command::Buy { index: 0 }).unwrap();
    assert_eq!(s.squad[1].armor, before + 2);
    let fresh = Member::from(card(4, 5, 0, 3, "damage"));
    let (s, _) = command(s, &Command::Replace { slot: 1, card: fresh }).unwrap();
    assert_eq!(s.squad[1].armor, before + 2, "купленное действует и на новую карту");
    assert_eq!(s.dust, 100 - shop::Item::ArmorAll.price() - shop::REPLACE_PRICE);
    let hero = Member::from(card(1, 1, 0, 1, ""));
    assert_eq!(command(s, &Command::Replace { slot: 0, card: hero }).unwrap_err(), "onlyHelpers");
}

#[test]
fn level_up_mid_run_adds_health() {
    let (mut s, _) = step(emptied(3), &Input::default());
    let hp = s.squad[0].max_hp;
    defence_core::level_up(&mut s, 0, 2);
    assert_eq!(s.squad[0].card.level, 2);
    assert!(s.squad[0].max_hp > hp, "уровень прибавляет здоровье сразу");
    defence_core::level_up(&mut s, 0, 1);
    assert_eq!(s.squad[0].card.level, 2, "уровень не падает");
}

#[test]
fn level_makes_cards_sturdier() {
    let low = new_game(&setup_at(1, 1));
    let high = new_game(&setup_at(1, 10));
    assert!(high.squad[0].max_hp > low.squad[0].max_hp);
    assert!(high.squad_level == 10 && low.squad_level == 1);
}

#[test]
fn lands_only_on_free_cells_and_by_picks() {
    let s = new_game(&setup(1));
    assert_eq!(s.land_picks, 1);
    let (s, _) = command(s, &Command::Place { land: LandKind::Tape, cx: 2, cy: 2 }).unwrap();
    assert_eq!(
        command(s.clone(), &Command::Place { land: LandKind::Salt, cx: 3, cy: 3 }).unwrap_err(),
        "noLandPicks"
    );
    let mut s = s;
    s.land_picks = 3;
    assert_eq!(command(s.clone(), &Command::Place { land: LandKind::Salt, cx: 2, cy: 2 }).unwrap_err(), "cellTaken");
    assert_eq!(command(s.clone(), &Command::Place { land: LandKind::Salt, cx: 7, cy: 4 }).unwrap_err(), "cellTaken");
    assert_eq!(command(s, &Command::Place { land: LandKind::Rug, cx: 3, cy: 3 }).unwrap_err(), "landClosed");
}

#[test]
fn unlocked_land_can_be_placed() {
    let s = new_game(&Setup { unlocked_lands: vec![LandKind::Rug], ..setup(1) });
    assert!(command(s, &Command::Place { land: LandKind::Rug, cx: 3, cy: 3 }).is_ok());
}

#[test]
fn sunbeam_cannot_be_hit_and_goes_out_behind_a_card() {
    let mut s = held_open(begin_wave(new_game(&setup(3))).0);
    s.pests.push(pest(50, PestKind::Sunbeam, 2000, CENTER_Y));
    let mut gone = false;
    for _ in 0..80 {
        // Карта стоит на линии между лучом и работой.
        s.squad[1].x = 5000;
        s.squad[1].y = CENTER_Y;
        let (n, ev) = step(s, &Input::default());
        s = n;
        assert!(!ev.iter().any(|e| matches!(e, Event::Hit { to: Who::Pest(50), .. })), "по лучу попали");
        if s.pests.iter().all(|p| p.id != 50) {
            gone = true;
            break;
        }
    }
    assert!(gone, "луч не погас за картой");
}

#[test]
fn sunbeam_burns_the_work_when_nobody_stands_in_the_way() {
    let mut s = held_open(begin_wave(new_game(&setup(3))).0);
    s.pests.push(pest(50, PestKind::Sunbeam, CENTER_X, 1500));
    let before = s.work.hp;
    for _ in 0..600 {
        for f in &mut s.squad {
            f.x = 1000;
            f.y = 9000;
        }
        s = step(s, &Input::default()).0;
    }
    assert!(s.work.hp < before, "луч не жжёт работу");
}

#[test]
fn screen_puts_a_sunbeam_out() {
    let s = new_game(&setup(3));
    // Ширма на клетке (4, 4): на прямой от (1500, 4800) к центру.
    let s = command(s, &Command::Place { land: LandKind::Screen, cx: 4, cy: 4 }).unwrap().0;
    let mut s = held_open(begin_wave(s).0);
    s.pests.push(pest(50, PestKind::Sunbeam, 1500, 4800));
    let (s, _) = step(s, &Input::default());
    assert!(s.pests.iter().all(|p| p.id != 50));
}

#[test]
fn mice_walk_round_a_screen() {
    let mut s = new_game(&setup(3));
    s.land_picks = 3;
    for cy in [3u8, 4, 5] {
        s = command(s, &Command::Place { land: LandKind::Screen, cx: 4, cy }).unwrap().0;
    }
    let mut s = held_open(begin_wave(s).0);
    // Две карты пали, третья далеко в углу: отряд жив, и мышь идёт к работе.
    for f in s.squad.iter_mut().take(2) {
        f.fallen = true;
    }
    s.squad[2].x = 15_000;
    s.squad[2].y = 9_000;
    s.squad[2].hp = 10_000;
    s.squad[2].max_hp = 10_000;
    s.squad[2].hit = 0;
    s.pests.push(pest(80, PestKind::Mouse, 1500, 4500));
    s.pests[0].hp = 100_000; // мышь живёт, пока идёт: ловушка и шипы её не берут
    for _ in 0..600 {
        s = step(s, &Input::default()).0;
        let p = &s.pests[0];
        let (cx, _) = ground::cell_of(defence_core::Room::default(), p.x, p.y);
        let (_, cy) = ground::cell_of(defence_core::Room::default(), p.x, p.y);
        assert!(!(cx == 4 && (3..=5).contains(&cy)), "мышь прошла сквозь ширму");
    }
    let (cx, _) = ground::cell_of(defence_core::Room::default(), s.pests[0].x, s.pests[0].y);
    assert!(cx > 4, "мышь не обошла ширму");
}

#[test]
fn damp_leaves_puddles_unless_salt_is_near() {
    let mut s = held_open(begin_wave(new_game(&setup(3))).0);
    s.pests.push(pest(60, PestKind::Damp, 1500, 1500));
    for _ in 0..200 {
        for f in &mut s.squad {
            f.x = 15000;
            f.y = 9500;
        }
        s = step(s, &Input::default()).0;
    }
    assert!(!s.puddles.is_empty(), "сырость не оставила пятен");

    let s = new_game(&setup(3));
    let s = command(s, &Command::Place { land: LandKind::Salt, cx: 1, cy: 1 }).unwrap().0;
    let mut s = held_open(begin_wave(s).0);
    let mut d = pest(60, PestKind::Damp, 1500, 1500);
    d.hp = 1000;
    s.pests.push(d);
    for _ in 0..200 {
        // Сырость держится у соли.
        (s.pests[0].x, s.pests[0].y) = (2500, 1500);
        s = step(s, &Input::default()).0;
    }
    assert!(s.puddles.is_empty(), "у соли появились пятна");
}

#[test]
fn moth_goes_to_a_lamp() {
    let s = new_game(&setup(3));
    let s = command(s, &Command::Place { land: LandKind::Lamp, cx: 2, cy: 2 }).unwrap().0;
    let mut s = held_open(begin_wave(s).0);
    s.pests.push(pest(70, PestKind::Moth, 1000, 1000));
    for _ in 0..10 {
        s = step(s, &Input::default()).0;
    }
    assert!(matches!(s.pests[0].target, Target::Land(_)));
}

#[test]
fn fallen_stand_up_with_half_health() {
    let mut s = emptied(3);
    s.squad[1].fallen = true;
    s.squad[1].hp = 0;
    let (s, ev) = step(s, &Input::default());
    assert!(ev.iter().any(|e| matches!(e, Event::WaveCleared { wave: 0, .. })));
    let (s, _) = begin_wave(choose_reward(s, 0).0);
    assert!(!s.squad[1].fallen);
    assert_eq!(s.squad[1].hp, s.squad[1].max_hp / 2);
}

#[test]
fn heal_brings_the_squad_back() {
    let (s, _) = step(emptied(3), &Input::default());
    let mut s = choose_reward(s, 0).0;
    s.squad[2].fallen = true;
    s.squad[2].hp = 0;
    s.dust = shop::HEAL_PRICE;
    let (s, _) = command(s, &Command::Heal).unwrap();
    assert!(s.squad.iter().all(|f| !f.fallen && f.hp == f.max_hp));
    assert_eq!(s.dust, 0);
}

#[test]
fn tab_skips_fallen() {
    let mut s = begin_wave(new_game(&setup(3))).0;
    s.squad[1].fallen = true;
    let (s, ev) = step(s, &Input { pressed: PRESS_SWITCH, ..Default::default() });
    assert_eq!(s.control, 2);
    assert!(ev.contains(&Event::Switched { slot: 2 }));
}

#[test]
fn pests_hurt_their_material_more() {
    assert_eq!(PestKind::Moth.against(Material::Cloth), 150);
    assert_eq!(PestKind::Moth.against(Material::Ceramic), 100);
    assert_eq!(PestKind::Damp.against(Material::Wood), 150);
    assert_eq!(PestKind::Sunbeam.against(Material::Resin), 150);
}

#[test]
fn marks_grow_as_work_is_hurt() {
    let mut s = begin_wave(new_game(&setup(3))).0;
    s.work.hp = s.work.max_hp / 2;
    let (s, ev) = step(s, &Input::default());
    assert_eq!(s.work.marks, 2);
    assert!(ev.contains(&Event::WorkMarked { marks: 2 }));
}

#[test]
fn nothing_moves_outside_fighting() {
    let s = new_game(&setup(3));
    let (next, ev) = step(s.clone(), &Input { held: HELD_UP, ..Default::default() });
    assert_eq!(next, s);
    assert!(ev.is_empty());
}

#[test]
fn commands_only_between_waves() {
    let s = begin_wave(new_game(&setup(3))).0;
    assert_eq!(command(s, &Command::Heal).unwrap_err(), "notBetweenWaves");
}

/// Состояние уходит на страницу JSON-ом и возвращается обратно: зерно не
/// должно пройти через число с плавающей точкой (`JSON.parse`).
#[test]
fn seed_travels_as_text() {
    let s = new_game(&Setup { seed: u64::MAX - 12_345, ..setup(1) });
    let v = serde_json::to_value(&s).unwrap();
    assert!(v["seed"].is_string(), "зерно числом: {}", v["seed"]);
    let back: State = serde_json::from_value(v).unwrap();
    assert_eq!(back.seed, s.seed);
    // Партия, сохранённая до перехода на строку, тоже читается.
    let mut old = serde_json::to_value(&s).unwrap();
    old["seed"] = serde_json::json!(42u64);
    assert_eq!(serde_json::from_value::<State>(old).unwrap().seed, 42);
}

#[test]
fn taken_rewards_are_remembered() {
    let (s, _) = step(emptied(3), &Input::default());
    let first = s.offer[0];
    let (s, _) = choose_reward(s, 0);
    assert_eq!(s.rewards, vec![first]);
}

// ── Босс первой волны ───────────────────────────────────────────────────

/// Первая волна без вредителей и без боссового расписания: босс выйдет на
/// первом же шаге.
fn boss_room(seed: u64) -> State {
    let mut s = begin_wave(new_game(&setup(seed))).0;
    s.pests.clear();
    s.spawns.clear();
    s
}

fn boss_of(s: &State) -> Option<&Pest> {
    s.pests.iter().find(|p| p.kind == PestKind::SunBoss)
}

/// Убрать из партии все лучи, кроме одного, и поставить его на сторону
/// `side` (точка окна — как у выхода).
fn lone_beam(s: &mut State, x: i32, y: i32) -> u32 {
    s.pests.retain(|p| !p.kind.is_beam());
    if let Some(b) = s.boss.as_mut() {
        b.next_beam = u16::MAX;
        b.next_summon = u16::MAX;
    }
    let mut b = pest(900, PestKind::FireBeam, x, y);
    b.wx = x;
    b.wy = y;
    b.life = 300;
    s.pests.push(b);
    900
}

#[test]
fn boss_comes_only_after_the_pests_and_holds_the_wave() {
    let mut s = boss_room(3);
    s.pests.push(pest(70, PestKind::Mouse, 3000, 3000));
    let (n, _) = step(s, &Input::default());
    assert!(boss_of(&n).is_none(), "босс вышел при живом вредителе");
    let mut s = n;
    s.pests.retain(|p| p.id != 70);
    let (s, ev) = step(s, &Input::default());
    assert!(boss_of(&s).is_some());
    assert!(ev.iter().any(|e| matches!(e, Event::BossAppears { .. })));
    assert_eq!(s.phase, Phase::Fighting, "волна кончилась при живом боссе");
    assert_eq!(s.boss.as_ref().unwrap().queue.len(), 3, "порядок лучей не виден заранее");
}

#[test]
fn killing_the_boss_clears_the_wave_and_puts_its_beams_out() {
    let (mut s, _) = step(boss_room(3), &Input::default());
    lone_beam(&mut s, 1500, 3000);
    for p in &mut s.pests {
        if p.kind == PestKind::SunBoss {
            p.hp = 0;
        }
    }
    let (s, ev) = step(s, &Input::default());
    let (s, ev2) = step(s, &Input::default());
    let all: Vec<_> = ev.iter().chain(ev2.iter()).collect();
    assert!(all.iter().any(|e| matches!(e, Event::WaveCleared { wave: 0, .. })), "волна не кончилась");
    assert!(s.pests.is_empty());
    assert!(s.boss.is_none());
}

#[test]
fn a_card_on_the_beam_reflects_it_into_the_boss_and_the_beam_holds() {
    let (mut s, _) = step(boss_room(3), &Input::default());
    lone_beam(&mut s, 1500, CENTER_Y);
    let boss_hp = boss_of(&s).unwrap().hp;
    let work_hp = s.work.hp;
    let mut reflected = false;
    for _ in 0..90 {
        // Карта стоит на линии между окном и работой.
        s.squad[1].x = 4000;
        s.squad[1].y = CENTER_Y;
        let (n, ev) = step(s, &Input::default());
        s = n;
        reflected |= ev.iter().any(|e| matches!(e, Event::Reflected { slot: 1, .. }));
    }
    assert!(reflected, "отражения не было");
    assert!(boss_of(&s).unwrap().hp < boss_hp, "босс не получил урона");
    assert_eq!(s.work.hp, work_hp, "работа пострадала, хотя луч отражён");
    assert_eq!(s.work.fire, 0);
    assert!(s.pests.iter().any(|p| p.id == 900), "луч пропал, пока его отражали");
}

#[test]
fn an_unblocked_beam_burns_the_work_and_the_fire_keeps_burning() {
    let (mut s, _) = step(boss_room(3), &Input::default());
    lone_beam(&mut s, CENTER_X, 1500);
    let mut lit = false;
    for _ in 0..400 {
        for f in &mut s.squad {
            f.x = 1000;
            f.y = 9000;
        }
        let (n, ev) = step(s, &Input::default());
        s = n;
        lit |= ev.iter().any(|e| matches!(e, Event::WorkBurning));
    }
    assert!(lit && s.work.fire == 1, "работа не загорелась");
    // Луч уже погас, а огонь горит и жжёт.
    assert!(s.pests.iter().all(|p| p.id != 900));
    let before = s.work.hp;
    for _ in 0..60 {
        for f in &mut s.squad {
            f.x = 1000;
            f.y = 9000;
        }
        s = step(s, &Input::default()).0;
    }
    assert!(s.work.hp < before, "огонь не жжёт");
}

#[test]
fn dry_salt_beside_the_work_puts_the_fire_out() {
    let s = new_game(&setup(3));
    let s = command(s, &Command::Place { land: LandKind::Salt, cx: 6, cy: 3 }).unwrap().0;
    let mut s = held_open(begin_wave(s).0);
    s.work.fire = 2;
    let (s, ev) = step(s, &Input::default());
    assert_eq!(s.work.fire, 0);
    assert!(ev.iter().any(|e| matches!(e, Event::WorkExtinguished)));
}

#[test]
fn repair_puts_the_fire_out_even_when_the_work_is_whole() {
    let (s, _) = step(emptied(3), &Input::default());
    let mut s = choose_reward(s, 0).0;
    s.work.fire = 2;
    s.dust = 1000;
    let (s, _) = command(s, &Command::Repair).unwrap();
    assert_eq!(s.work.fire, 0);
}

#[test]
fn boss_summons_pests_after_the_first_phase() {
    let (mut s, _) = step(boss_room(3), &Input::default());
    let id = boss_of(&s).unwrap().id;
    s.boss.as_mut().unwrap().next_beam = u16::MAX;
    s.boss.as_mut().unwrap().next_summon = 1;
    for p in &mut s.pests {
        if p.id == id {
            p.hp = p.max_hp / 2;
        }
    }
    let (s, ev) = step(s, &Input::default());
    assert!(ev.iter().any(|e| matches!(e, Event::BossPhase { phase: 1 })));
    assert!(!s.spawns.is_empty(), "босс не вызвал вредителей");
}

/// Первая волна с боссом, сыгранная ботом из `bot.rs` (то же, что проба в
/// админке): `cargo test probe_first_wave -- --ignored --nocapture`.
#[test]
#[ignore]
fn probe_first_wave() {
    for level in [1, level::LEVEL_MAX] {
        let (mut lost, mut hp, mut boss_s, mut refl, mut peak) = (0, 0, 0, 0, 0);
        for seed in 1..=30 {
            let r = bot::run(&Setup { wave_limit: Some(1), ..setup_at(seed, level) });
            let w = &r.waves[0];
            lost += u32::from(w.lost);
            hp += w.work_hp;
            boss_s += w.boss_seconds;
            refl += w.reflections;
            peak += u32::from(w.fire_peak);
        }
        println!(
            "уровень {level}: проиграно {lost}/30, работа в среднем {}, бой с боссом {} с, отражений {}, огонь в среднем {:.1}",
            hp / 30,
            boss_s / 30,
            refl / 30,
            f64::from(peak) / 30.0
        );
    }
}

#[test]
fn bot_gets_through_the_boss_wave_most_of_the_time_and_puts_fire_out() {
    let (mut lost, mut refl, mut fire) = (0, 0, 0);
    for seed in 1..=20 {
        let r = bot::run(&Setup { wave_limit: Some(1), ..setup(seed) });
        let w = &r.waves[0];
        lost += u32::from(w.lost);
        refl += w.reflections;
        fire = fire.max(w.fire_peak);
        assert!(w.boss_seconds > 0 || w.lost, "босс не выходил");
    }
    assert!(lost <= 6, "бот проиграл первую волну {lost} раз из 20");
    assert!(refl > 0, "бот не отражал лучей");
    assert!(fire > 0, "в пробе ни разу не было огня");
}

fn aimed_at_work() -> Input {
    Input { aim_x: CENTER_X, aim_y: CENTER_Y, ..Default::default() }
}

#[test]
fn the_controlled_card_near_the_work_with_the_mouse_on_it_puts_fire_out_step_by_step() {
    let mut s = held_open(begin_wave(new_game(&setup(3))).0);
    s.work.fire = 2;
    let mut levels = Vec::new();
    for _ in 0..(s.balance.boss.quench_steps as usize * 2 + 5) {
        let (n, ev) = step(s, &aimed_at_work());
        s = n;
        levels.extend(ev.iter().filter_map(|e| if let Event::FireLevel { level } = e { Some(*level) } else { None }));
    }
    assert_eq!(levels, vec![1, 0], "огонь гаснет не по ступеням");
    assert_eq!(s.work.fire, 0);
}

#[test]
fn fire_is_not_put_out_without_the_mouse_on_the_work_or_by_a_card_that_is_not_controlled() {
    let mut s = held_open(begin_wave(new_game(&setup(3))).0);
    s.work.fire = 1;
    // Мышь в стороне.
    for _ in 0..200 {
        s = step(s, &Input { aim_x: 1000, aim_y: 1000, ..Default::default() }).0;
    }
    assert_eq!(s.work.fire, 1);
    // Мышь на работе, но управляемая карта далеко; стоящие рядом не тушат.
    s.squad[0].x = 1000;
    s.squad[0].y = 9000;
    for _ in 0..200 {
        s = step(s, &aimed_at_work()).0;
    }
    assert_eq!(s.work.fire, 1);
}

#[test]
fn every_beam_lights_once_and_fire_stops_at_three() {
    let (mut s, _) = step(boss_room(3), &Input::default());
    s.pests.retain(|p| !p.kind.is_beam());
    s.boss.as_mut().unwrap().next_beam = u16::MAX;
    s.boss.as_mut().unwrap().next_summon = u16::MAX;
    for i in 0..5 {
        let mut b = pest(900 + i, PestKind::FireBeam, CENTER_X, 2200);
        b.life = 300;
        s.pests.push(b);
    }
    for _ in 0..120 {
        for f in &mut s.squad {
            f.x = 1000;
            f.y = 9000;
        }
        s = step(s, &Input { aim_x: 1000, aim_y: 1000, ..Default::default() }).0;
    }
    assert_eq!(s.work.fire, s.balance.boss.fire_max as u8);
}

/// Тот же отряд, но из первых `n` карт.
fn setup_squad(seed: u64, level: u8, n: usize) -> Setup {
    let mut s = setup_at(seed, level);
    s.squad.truncate(n);
    s
}

#[test]
fn smaller_squads_finish_and_are_harder() {
    let mut cleared = Vec::new();
    for n in [1usize, 2, 3] {
        let (mut won, mut waves) = (0u32, 0u32);
        for seed in 1..=10 {
            let r = defence_core::bot::run(&setup_squad(seed, 1, n));
            won += u32::from(r.won);
            waves += u32::from(r.cleared);
        }
        println!("отряд из {n}: побед {won} из 10, волн в среднем {:.1}", waves as f32 / 10.0);
        cleared.push(waves);
    }
    assert!(cleared[0] <= cleared[2], "одна карта прошла больше волн, чем три: {cleared:?}");
}

#[test]
fn replay_works_for_one_card() {
    let setup = setup_squad(3, 1, 1);
    let first = play(&setup, auto_player);
    let again = play(&setup, auto_player);
    assert_eq!((first.phase, first.cleared, first.work_hp), (again.phase, again.cleared, again.work_hp));
}

#[test]
fn wave_is_lost_when_the_whole_squad_has_fallen() {
    for n in [1usize, 2, 3] {
        let mut s = held_open(begin_wave(new_game(&setup_squad(1, 1, n))).0);
        for f in &mut s.squad {
            f.fallen = true;
        }
        let s = step(s, &Input::default()).0;
        assert_eq!(s.phase, Phase::Lost, "отряд из {n} пал, а волна не проиграна");
    }
}

#[test]
fn wave_goes_on_while_one_card_stands() {
    let mut s = held_open(begin_wave(new_game(&setup_squad(1, 1, 2))).0);
    s.squad[0].fallen = true;
    assert_eq!(step(s, &Input::default()).0.phase, Phase::Fighting);
}

#[test]
fn boss_is_softer_for_a_smaller_squad() {
    let boss_hp = |n: usize| {
        let mut s = boss_room(3);
        s.squad.truncate(n);
        let (s, _) = step(s, &Input::default());
        (boss_of(&s).unwrap().hp, s.boss.as_ref().unwrap().next_beam)
    };
    let (hp1, beam1) = boss_hp(1);
    let (hp2, beam2) = boss_hp(2);
    let (hp3, beam3) = boss_hp(3);
    assert!(hp1 < hp2 && hp2 < hp3, "здоровье босса: {hp1} {hp2} {hp3}");
    assert!(beam1 > beam2 && beam2 > beam3, "первый луч: {beam1} {beam2} {beam3}");
}

/// Скорость группы: быстрые вредители за то же время уходят дальше от места выхода.
#[test]
fn group_speed_moves_pests_faster() {
    let run = |speed: u16| {
        let mut st = setup(1);
        st.waves = Some(vec![vec![waves::Group { at: 0, kind: PestKind::Mouse, count: 1, side: Side::Left, speed }]]);
        let (mut s, _) = begin_wave(new_game(&st));
        s = step(s, &Input::default()).0;
        s.pests[0].hp = 100_000;
        let (x0, y0) = (s.pests[0].x, s.pests[0].y);
        for _ in 0..30 {
            s = step(s, &Input::default()).0;
        }
        let p = &s.pests[0];
        (i64::from(p.x - x0).pow(2) + i64::from(p.y - y0).pow(2)) as f64
    };
    let (slow, normal, fast) = (run(50), run(100), run(200));
    assert!(slow < normal && normal < fast, "{slow} {normal} {fast}");
}

/// Побитый вредитель: на его месте уже нет здоровья, шаг его уберёт.
fn killed_at(x: i32, y: i32) -> State {
    let mut s = held_open(begin_wave(new_game(&setup(7))).0);
    let mut p = pest(500, PestKind::Mouse, x, y);
    p.hp = 0;
    s.pests.push(p);
    for f in &mut s.squad {
        f.cooldown = 10_000;
    }
    s
}

#[test]
fn dust_falls_on_the_floor_and_waits_for_a_card() {
    let (hx, hy) = (CENTER_X + 6000, CENTER_Y + 3000);
    let s = killed_at(hx, hy);
    let before = s.dust;
    let (mut s, ev) = step(s, &Input::default());
    assert!(ev.iter().any(|e| matches!(e, Event::Dropped { .. })), "пыль не упала");
    assert_eq!(s.dust, before, "пыль в запасе до подбора");
    assert_eq!(s.drops.len(), 1);
    // Карта подошла: пыль подобрана.
    s.squad[0].x = hx;
    s.squad[0].y = hy;
    let (s, ev) = step(s, &Input::default());
    assert!(ev.iter().any(|e| matches!(e, Event::Collected { .. })));
    assert!(s.dust > before);
    assert!(s.drops.is_empty());
}

#[test]
fn dust_nobody_picks_up_goes_away() {
    let s = killed_at(CENTER_X + 6000, CENTER_Y + 3000);
    let before = s.dust;
    let (mut s, _) = step(s, &Input::default());
    for _ in 0..DROP_LIFE {
        s = step(s, &Input::default()).0;
    }
    assert!(s.drops.is_empty(), "пыль лежит дольше срока");
    assert_eq!(s.dust, before, "ничья пыль пропала, а не ушла в запас");
}

#[test]
fn the_end_of_the_wave_takes_the_dust_off_the_floor() {
    let mut s = killed_at(CENTER_X + 6000, CENTER_Y + 3000);
    s.spawns.clear();
    s.boss_called = true;
    let before = s.dust;
    let (s, _) = step(s, &Input::default());
    assert!(s.drops.is_empty(), "после конца волны пыль осталась на полу");
    assert!(s.dust > before);
}

#[test]
fn kills_charge_the_special_ability() {
    let s = killed_at(CENTER_X + 6000, CENTER_Y + 3000);
    assert_eq!(s.charge, 0);
    let (s, _) = step(s, &Input::default());
    assert_eq!(s.charge, CHARGE_PER_KILL);
}

#[test]
fn special_ability_needs_a_full_charge_and_hits_everyone_around() {
    let mut s = held_open(begin_wave(new_game(&setup(7))).0);
    for f in &mut s.squad {
        f.cooldown = 10_000;
    }
    let (x, y) = (s.squad[0].x, s.squad[0].y);
    s.pests.push(pest(600, PestKind::Mouse, x + 1500, y));
    s.pests.push(pest(601, PestKind::Moth, x - 1500, y));
    s.pests.push(pest(602, PestKind::Mouse, x, y + SPECIAL_RADIUS + 1500));
    let hp: Vec<i32> = s.pests.iter().map(|p| p.hp).collect();
    let press = Input { pressed: PRESS_SPECIAL, ..Default::default() };
    // Без заряда ничего не происходит.
    let (same, ev) = step(s.clone(), &press);
    assert!(!ev.iter().any(|e| matches!(e, Event::Special { .. })));
    assert!(same.pests.iter().zip(&hp).all(|(p, h)| p.hp == *h));
    // С полным зарядом: двое рядом ранены, дальний цел, заряд обнулён.
    s.charge = CHARGE_MAX;
    let (after, ev) = step(s, &press);
    assert!(ev.iter().any(|e| matches!(e, Event::Special { slot: 0, .. })));
    // Заряд обнулён; те, кого ударом добило, успели зарядить шкалу заново.
    assert!(after.charge < CHARGE_MAX && after.charge % CHARGE_PER_KILL == 0);
    let struck = |id: u32| ev.iter().any(|e| matches!(e, Event::Hit { to: Who::Pest(p), ability: true, .. } if *p == id));
    assert!(struck(600) && struck(601), "рядом не ранены");
    assert!(!struck(602), "далёкий ранен");
    // Побитые ударом ушли из списка, дальний цел.
    assert_eq!(after.pests.iter().find(|p| p.id == 602).map(|p| p.hp), Some(hp[2]));
}

/// Волна, где вредителей бьют по одному: набирает опыт на первый выбор.
fn with_xp_for_offer() -> State {
    let mut s = held_open(begin_wave(new_game(&setup(7))).0);
    for f in &mut s.squad {
        f.cooldown = 10_000;
    }
    s.xp = s.xp_need - XP_PER_KILL;
    let mut p = pest(700, PestKind::Mouse, CENTER_X + 6000, CENTER_Y + 3000);
    p.hp = 0;
    s.pests.push(p);
    s
}

#[test]
fn enough_xp_offers_three_boosts_and_a_press_takes_one() {
    let s = with_xp_for_offer();
    let (s, ev) = step(s, &Input::default());
    let offered = ev.iter().find_map(|e| if let Event::BoostOffered { options } = e { Some(options.clone()) } else { None });
    let options = offered.expect("усиления не предложены");
    assert_eq!(options.len(), 3);
    assert!(options[0] != options[1] && options[1] != options[2] && options[0] != options[2], "варианты повторяются");
    assert_eq!(s.boost_offer, options);
    // Пока не выбрано, новое предложение не приходит.
    assert!(s.xp_need > XP_FIRST, "следующее предложение требует больше опыта");
    let (s, ev) = step(s, &Input { pressed: PRESS_BOOST[1], ..Default::default() });
    assert!(ev.iter().any(|e| matches!(e, Event::BoostTaken { boost } if *boost == options[1])));
    assert!(s.boost_offer.is_empty());
}

#[test]
fn a_boost_lasts_to_the_end_of_the_wave_only() {
    let mut s = with_xp_for_offer();
    s.boost_offer = vec![Boost::Damage, Boost::Armor, Boost::Speed];
    let hit = s.squad[0].hit;
    let (mut s, _) = step(s, &Input { pressed: PRESS_BOOST[0], ..Default::default() });
    assert!(s.squad[0].hit > hit, "урон не вырос");
    // Волна кончилась: усиление снято, урон прежний.
    s.pests.clear();
    s.spawns.clear();
    s.boss_called = true;
    let (s, _) = step(s, &Input::default());
    assert_eq!(s.squad[0].hit, hit);
    assert!(s.boosts.is_empty());
}

#[test]
fn pressing_a_boost_without_an_offer_does_nothing() {
    let s = held_open(begin_wave(new_game(&setup(7))).0);
    let (after, ev) = step(s.clone(), &Input { pressed: PRESS_BOOST[0], ..Default::default() });
    assert!(!ev.iter().any(|e| matches!(e, Event::BoostTaken { .. })));
    assert_eq!(after.mods, s.mods);
}

#[test]
fn a_thief_takes_dust_from_the_floor_and_drops_it_when_beaten() {
    let (px, py) = (CENTER_X + 6000, CENTER_Y + 3000);
    let mut s = held_open(begin_wave(new_game(&setup(7))).0);
    for f in &mut s.squad {
        f.cooldown = 10_000;
    }
    s.drops.push(DustPile { id: 9_000, x: px, y: py, amount: 5, left: DROP_LIFE });
    let mut thief = pest(800, PestKind::Thief, px + 300, py);
    thief.target = Target::Dust(9_000);
    s.pests.push(thief);
    let mut stolen = false;
    for _ in 0..60 {
        let (n, ev) = step(s, &Input::default());
        s = n;
        stolen |= ev.iter().any(|e| matches!(e, Event::Stolen { amount: 5, .. }));
        if stolen {
            break;
        }
    }
    assert!(stolen, "вор не взял пыль");
    assert!(s.drops.iter().all(|d| d.id != 9_000), "кучка осталась на полу");
    assert_eq!(s.pests.iter().find(|p| p.id == 800).map(|p| p.loot), Some(5));
    // Побитый вор роняет унесённое.
    s.pests.iter_mut().find(|p| p.id == 800).unwrap().hp = 0;
    let (s, ev) = step(s, &Input::default());
    assert!(ev.iter().any(|e| matches!(e, Event::Dropped { amount: 5, .. })), "унесённое не выпало");
    assert!(s.drops.iter().any(|d| d.amount == 5));
}

#[test]
fn a_queen_lets_out_moths_up_to_the_limit() {
    let mut s = held_open(begin_wave(new_game(&setup(7))).0);
    for f in &mut s.squad {
        f.cooldown = 10_000;
    }
    let queen = pest(810, PestKind::Queen, CENTER_X + 7000, CENTER_Y - 3000);
    s.pests.push(queen);
    for _ in 0..(QUEEN_EVERY * 12) {
        s = step(s, &Input::default()).0;
        s.work.hp = s.work.max_hp;
    }
    let moths = s.pests.iter().filter(|p| p.kind == PestKind::Moth).count();
    assert!(moths > 0, "матка не выпустила моль");
    assert!(moths <= QUEEN_MOTHS_MAX, "молей больше предела: {moths}");
}

#[test]
fn mice_run_faster_near_an_alpha() {
    let run = |with_alpha: bool| {
        let mut s = held_open(begin_wave(new_game(&setup(7))).0);
        for f in &mut s.squad {
            f.cooldown = 10_000;
        }
        let (x, y) = (CENTER_X + 7000, CENTER_Y - 3000);
        s.pests.push(pest(820, PestKind::Mouse, x, y));
        if with_alpha {
            let mut a = pest(821, PestKind::Alpha, x + 500, y);
            a.speed = 1;
            s.pests.push(a);
        }
        let before = s.pests[0].x;
        for _ in 0..20 {
            s = step(s, &Input::default()).0;
        }
        (before - s.pests.iter().find(|p| p.id == 820).unwrap().x).abs()
    };
    assert!(run(true) > run(false), "вожак не ускорил мышь");
}

fn wave_number(n: u8) -> State {
    let mut s = new_game(&setup(7));
    s.wave = n;
    begin_wave(s).0
}

#[test]
fn the_first_wave_has_no_event_and_the_next_ones_go_in_turn() {
    assert!(wave_number(0).wave_event.is_none());
    let kinds: Vec<_> = (1..=3).map(|n| wave_number(n).wave_event.map(|e| e.kind)).collect();
    assert_eq!(kinds, vec![Some(WaveEventKind::Swarm), Some(WaveEventKind::Draft), Some(WaveEventKind::Rush)]);
}

#[test]
fn a_swarm_is_announced_three_seconds_ahead_and_brings_its_mice() {
    let mut s = wave_number(1);
    for f in &mut s.squad {
        f.cooldown = 10_000;
    }
    s.work.hp = s.work.max_hp * 100;
    s.work.max_hp *= 100;
    let before = s.spawns.len();
    let mut warned_at = None;
    let mut begun_at = None;
    for _ in 0..1500 {
        let (n, ev) = step(s, &Input::default());
        s = n;
        s.work.hp = s.work.max_hp;
        for f in &mut s.squad {
            f.hp = f.max_hp;
        }
        for e in ev {
            match e {
                Event::WaveEventWarned { kind: WaveEventKind::Swarm, steps, .. } => {
                    assert_eq!(steps, EVENT_WARN);
                    warned_at = Some(s.tick);
                }
                Event::WaveEventBegun { kind: WaveEventKind::Swarm, .. } => begun_at = Some(s.tick),
                _ => {}
            }
        }
        if begun_at.is_some() {
            break;
        }
    }
    let (w, b) = (warned_at.expect("нет предупреждения"), begun_at.expect("событие не началось"));
    assert_eq!(b - w, EVENT_WARN, "предупреждение не за три секунды");
    assert!(before < s.spawns.len() + s.pests.len() + 100, "расписание не пополнилось");
}

#[test]
fn a_draft_pushes_the_cards_away_from_its_side() {
    let mut s = wave_number(2);
    s.wave_event = Some(WaveEvent { kind: WaveEventKind::Draft, at: s.tick + 1, side: Side::Left, stage: 1 });
    for f in &mut s.squad {
        f.cooldown = 10_000;
    }
    let x = s.squad[0].x;
    let (mut s, ev) = step(s, &Input::default());
    assert!(ev.iter().any(|e| matches!(e, Event::WaveEventBegun { kind: WaveEventKind::Draft, .. })));
    for _ in 0..10 {
        s = step(s, &Input::default()).0;
    }
    assert!(s.squad[0].x > x + 1500, "сквозняк слева не сдвинул карту вправо");
}

#[test]
fn the_last_rush_waits_until_few_pests_remain() {
    let mut s = wave_number(3);
    for f in &mut s.squad {
        f.cooldown = 10_000;
    }
    s.tick = 400;
    s.pests.clear();
    s.spawns.clear();
    let (s, ev) = step(s, &Input::default());
    assert!(ev.iter().any(|e| matches!(e, Event::WaveEventWarned { kind: WaveEventKind::Rush, .. })));
    assert!(s.spawns.len() >= 20, "свежая стая не встала в расписание");
    assert_eq!(s.phase, Phase::Fighting, "волна кончилась, не дав событию сработать");
}

#[test]
fn a_cleared_wave_is_rated_by_three_conditions() {
    let rated = |hurt_work: bool, streak: u16, fell: u8| {
        let mut s = emptied(3);
        s.stat_streak = streak;
        s.stat_falls = fell;
        if hurt_work {
            s.work.hp -= 5;
        }
        let (s, ev) = step(s, &Input::default());
        let found = ev.iter().find_map(|e| if let Event::WaveRated { stars, flags, .. } = e { Some((*stars, *flags)) } else { None });
        (found.expect("нет оценки"), s.ratings)
    };
    let ((stars, flags), ratings) = rated(false, RATING_STREAK, 0);
    assert_eq!((stars, flags), (3, [true, true, true]));
    assert_eq!(ratings, vec![3]);
    assert_eq!(rated(true, RATING_STREAK, 0).0, (2, [false, true, true]));
    assert_eq!(rated(false, RATING_STREAK - 1, 0).0, (2, [true, false, true]));
    assert_eq!(rated(false, RATING_STREAK, 1).0, (2, [true, true, false]));
    assert_eq!(rated(true, 0, 2).0 .0, 0);
}

#[test]
fn the_streak_of_a_wave_is_counted_from_the_kills() {
    let mut s = held_open(begin_wave(new_game(&setup(7))).0);
    for f in &mut s.squad {
        f.cooldown = 10_000;
    }
    for i in 0..3 {
        let mut p = pest(900 + i, PestKind::Mouse, CENTER_X + 6000, CENTER_Y + 3000);
        p.hp = 0;
        s.pests.push(p);
    }
    let (s, _) = step(s, &Input::default());
    assert_eq!(s.stat_streak, 3);
}

#[test]
fn a_second_offer_waits_in_the_queue_and_opens_after_the_first_is_taken() {
    let mut s = with_xp_for_offer();
    s.boost_offer = vec![Boost::Damage, Boost::Armor, Boost::Speed];
    let (s, _) = step(s, &Input::default());
    assert_eq!(s.boost_queued, 1, "второе предложение не встало в очередь");
    assert_eq!(s.boost_offer, vec![Boost::Damage, Boost::Armor, Boost::Speed], "открытое предложение изменилось");
    let (s, ev) = step(s, &Input { pressed: PRESS_BOOST[0], ..Default::default() });
    assert_eq!(s.boost_queued, 0);
    assert_eq!(s.boost_offer.len(), 3, "следующее предложение не открылось");
    assert!(ev.iter().any(|e| matches!(e, Event::BoostOffered { .. })));
}

#[test]
fn unchosen_boosts_turn_into_dust_when_the_wave_ends() {
    let mut s = with_xp_for_offer();
    s.boost_offer = vec![Boost::Damage, Boost::Armor, Boost::Speed];
    s.boost_queued = 2;
    s.pests.clear();
    s.spawns.clear();
    s.boss_called = true;
    let dust = s.dust;
    let (s, ev) = step(s, &Input::default());
    assert!(ev.iter().any(|e| matches!(e, Event::BoostLapsed { count: 3, .. })));
    assert!(s.dust >= dust + 3 * BOOST_LAPSE_DUST);
    assert!(s.boost_offer.is_empty() && s.boost_queued == 0);
}

/// Среди мышей бывают шустрые и крупные: свой здоровье и скорость; у кота и остальных видов — нет.
#[test]
fn mice_come_in_quick_and_big_kinds() {
    let mut st = setup(1);
    st.waves = Some(vec![vec![waves::Group { at: 0, kind: PestKind::Mouse, count: 60, side: Side::Left, speed: 100 }, waves::Group { at: 0, kind: PestKind::Cat, count: 3, side: Side::Top, speed: 100 }]]);
    let (mut s, _) = begin_wave(new_game(&st));
    for _ in 0..60 * waves::GAP {
        s = step(s, &Input::default()).0;
    }
    let of = |v: u8| s.pests.iter().filter(|p| p.kind == PestKind::Mouse && p.variant == v).collect::<Vec<_>>();
    let (quick, big, plain) = (of(defence_core::VARIANT_QUICK), of(defence_core::VARIANT_BIG), of(0));
    assert!(!quick.is_empty() && !big.is_empty() && !plain.is_empty(), "{} {} {}", quick.len(), big.len(), plain.len());
    assert!(quick.iter().all(|p| p.speed > 100) && big.iter().all(|p| p.speed < 100));
    assert!(quick.iter().all(|p| p.max_hp < big[0].max_hp));
    assert!(s.pests.iter().filter(|p| p.kind == PestKind::Cat).all(|p| p.variant == 0));
}
