//! Бот для пробы волн без человека (TASKS-WORK-DEFENCE.md § 3.4): админка
//! гоняет его по зёрнам и видит, на какой волне и от кого падает работа.
//! Играет как человек, который держит мышь на вредителе (автоудар): ведёт
//! героя к вредителю, ближайшему к работе, а луч солнца перекрывает собой.
//! Луч босса, на линии которого никто не стоит, отражает (встаёт на его линию
//! недалеко от работы); горящую работу тушит: подходит к ней и наводит на неё
//! мышь, пока рядом нет вредителей, которых надо бить.

use serde::Serialize;

use crate::ground::LandKind;
use crate::*;

/// Ближе этого вредитель мешает тушить: бот сначала бьёт его.
const QUENCH_BUSY: i32 = 2500;
/// Где бот встаёт на линию луча босса: расстояние от центра работы.
const BEAM_STAND: i32 = 2200;

/// Ввод бота на этот шаг.
pub fn input(s: &State) -> Input {
    let Some(f) = s.squad.get(s.control as usize) else { return Input::default() };
    let beam = s.pests.iter().find(|p| p.kind == PestKind::Sunbeam);
    // Луч босса, которого пока никто не отражает; ближайший к работе первым.
    let fire_beam = s
        .pests
        .iter()
        .filter(|p| p.kind == PestKind::FireBeam && p.hp > 0 && boss::covering(s, p.wx, p.wy).is_none())
        .min_by_key(|p| dist2(p.x, p.y, CENTER_X, CENTER_Y));
    let nearest = s
        .pests
        .iter()
        .filter(|p| p.kind.targetable())
        .min_by_key(|p| dist2(p.x, p.y, CENTER_X, CENTER_Y));
    let burning = s.work.fire > 0;
    if nearest.is_none() && beam.is_none() && fire_beam.is_none() && !burning {
        return Input::default();
    }
    // Тушит, когда рядом нет вредителя, которого надо бить, или огонь сильный.
    let busy = nearest.is_some_and(|p| p.kind != PestKind::SunBoss && dist(p.x, p.y, f.x, f.y) < QUENCH_BUSY);
    let quench = burning && (!busy || s.work.fire >= 2);
    let (ax, ay) = if quench {
        (CENTER_X, CENTER_Y)
    } else {
        nearest.map_or((CENTER_X, CENTER_Y), |p| (p.x, p.y))
    };
    let (gx, gy) = if let Some(b) = fire_beam {
        // Точка на линии луча в `BEAM_STAND` от работы: там и отражает, и
        // достаёт до тушения.
        let (dx, dy) = toward(CENTER_X, CENTER_Y, b.wx, b.wy, BEAM_STAND);
        (CENTER_X + dx, CENTER_Y + dy)
    } else if quench {
        home(0)
    } else {
        beam.map_or((ax, ay), |b| ((b.x + CENTER_X) / 2, (b.y + CENTER_Y) / 2))
    };
    let gap = 600;
    let mut held = 0;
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
    Input { held, pressed: 0, aim_x: ax, aim_y: ay, auto: true }
}

/// Как бот тратит очки дерева. Нужен, чтобы видеть разброс между сборками:
/// ни одна не должна выигрывать заметно чаще остальных (план роста, этап 0).
/// `Rotate` — прежнее поведение, на нём стоит золотой снимок.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Profile {
    /// Ветки по кругу.
    #[default]
    Rotate,
    /// Сначала до конца первая ветка, потом вторая, потом третья.
    Focus,
    /// Ступени здоровья, брони и стойки первыми.
    Health,
    /// Ступени способностей (сильнее, быстрее) первыми.
    Abilities,
    /// Случайная ветка (от зерна партии, поэтому повторяется).
    Random,
}

pub const PROFILES: [Profile; 5] =
    [Profile::Rotate, Profile::Focus, Profile::Health, Profile::Abilities, Profile::Random];

/// Насколько ступень нравится профилю: больше — раньше.
fn liking(profile: Profile, up: tree::Upgrade) -> i32 {
    use tree::Upgrade::*;
    match (profile, up) {
        (Profile::Health, Health | Armor | StillGuard) => 2,
        (Profile::Abilities, Faster(_) | Stronger(_) | Fx(_)) => 2,
        _ => 0,
    }
}

/// Взять следующую ступень ветки; на финале дерева версии 2 выбор из двух
/// делает случай от `pick` (повторяется от зерна партии).
fn take_step(s: &State, slot: u8, branch: u8, pick: &mut u64) -> Option<State> {
    match command(s.clone(), &Command::Upgrade { slot, branch }) {
        Ok((next, _)) => Some(next),
        Err("chooseFinish") => {
            let choice = (rng::next(pick) % 2) as u8;
            command(s.clone(), &Command::Finish { slot, branch, pick: choice }).ok().map(|r| r.0)
        }
        Err(_) => None,
    }
}

/// Насколько улучшение версии 3 нравится профилю.
fn up_liking(profile: Profile, u: crate::upgrades::Up, ups: &[crate::upgrades::Up]) -> i32 {
    use crate::upgrades::{self as up, Up};
    let owned = i32::from(up::rank_of(ups, u));
    let general = matches!(u, Up::Hit | Up::Health | Up::Armor | Up::Reach | Up::Speed | Up::Stand);
    let sturdy = matches!(u, Up::Health | Up::Armor | Up::Stand | Up::ShieldStrong);
    match profile {
        Profile::Focus => owned * 5 + i32::from(up::is_combo(u)) * 8,
        Profile::Health => i32::from(sturdy) * 6 + owned,
        Profile::Abilities => i32::from(!general) * 6 + i32::from(up::is_combo(u)) * 4 + owned,
        _ => 0,
    }
}

/// Улучшения версии 3: выбрать из предложения каждой карты, потом свободные очки.
fn spend_menu(mut s: State, profile: Profile) -> State {
    let mut pick = s.seed ^ 0x3C3C_C3C3_u64;
    for slot in 0..s.squad.len() as u8 {
        while s.squad[slot as usize].card.is_v3() && s.squad[slot as usize].points > 0 && !s.squad[slot as usize].menu.is_empty() {
            let f = &s.squad[slot as usize];
            let index = match profile {
                Profile::Rotate => 0,
                Profile::Random => (rng::next(&mut pick) % f.menu.len() as u64) as usize,
                _ => (0..f.menu.len()).max_by_key(|&i| (up_liking(profile, f.menu[i], &f.ups), -(i as i32))).unwrap_or(0),
            };
            match command(s.clone(), &Command::Pick { slot, index: index as u8 }) {
                Ok((next, _)) => s = next,
                Err(_) => break,
            }
        }
    }
    // Свободные очки: сочетания и уже развитое в первую очередь.
    let mut guard = 0;
    while s.free_points > 0 && guard < 9 {
        guard += 1;
        let mut best: Option<(i32, u8, crate::upgrades::Up)> = None;
        for slot in 0..s.squad.len() as u8 {
            if !s.squad[slot as usize].card.is_v3() {
                continue;
            }
            for u in crate::upgrades_open(&s, slot as usize) {
                let score = match profile {
                    Profile::Random => (rng::next(&mut pick) % 100) as i32,
                    _ => up_liking(profile, u, &s.squad[slot as usize].ups) + i32::from(crate::upgrades::is_combo(u)) * 3,
                };
                if best.is_none_or(|b| score > b.0) {
                    best = Some((score, slot, u));
                }
            }
        }
        let Some((_, slot, up)) = best else { break };
        match command(s.clone(), &Command::Free { slot, up }) {
            Ok((next, _)) => s = next,
            Err(_) => break,
        }
    }
    s
}

/// Потратить очки дерева карты `slot` по профилю. Возвращает новое состояние.
fn spend_points(mut s: State, slot: u8, profile: Profile) -> State {
    let mut pick = s.seed ^ 0xA5A5_5A5A_u64.wrapping_mul(u64::from(slot) + 1) ^ u64::from(s.wave);
    while s.squad[slot as usize].points > 0 {
        let f = &s.squad[slot as usize];
        let t = f.card.tree();
        let mut order: Vec<(i32, u8)> = (0..tree::BRANCHES as u8)
            .filter(|&b| f.taken[b as usize] < tree::STEPS as u8)
            .map(|b| {
                let next = t[b as usize][f.taken[b as usize] as usize];
                let score = match profile {
                    // Меньше взято в первой ветке — выше номер: первая ветка идёт до конца.
                    Profile::Focus => 100 - i32::from(b) * 10,
                    Profile::Random => (rng::next(&mut pick) % 1000) as i32,
                    _ => liking(profile, next) * 10 - i32::from(f.taken[b as usize]),
                };
                (score, b)
            })
            .collect();
        order.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        let mut taken = false;
        for (_, branch) in order {
            if let Some(next) = take_step(&s, slot, branch, &mut pick) {
                s = next;
                taken = true;
                break;
            }
        }
        if !taken {
            break;
        }
    }
    s
}

/// Между волнами: первая награда, очки дерева по веткам по кругу, соль, лента
/// и лампа у работы, починка и лечение, когда плохо, затем покупки по порядку.
pub fn between(s: State) -> State {
    between_with(s, Profile::Rotate)
}

/// То же с выбором, как тратить очки дерева.
pub fn between_with(mut s: State, profile: Profile) -> State {
    let run = |s: State, cmd: Command| command(s.clone(), &cmd).map_or(s, |r| r.0);
    if !s.offer.is_empty() {
        s = run(s, Command::Reward { index: 0 });
    }
    if s.squad.iter().any(|f| f.card.is_v3()) {
        s = spend_menu(s, profile);
    }
    for slot in 0..s.squad.len() as u8 {
        if s.squad[slot as usize].card.is_v3() {
            continue;
        }
        if profile == Profile::Rotate {
            let mut pick = s.seed ^ u64::from(slot);
            for branch in [0u8, 1, 2, 0, 1, 2] {
                if let Some(next) = take_step(&s, slot, branch, &mut pick) {
                    s = next;
                }
            }
        } else {
            s = spend_points(s, slot, profile);
        }
        while s.squad[slot as usize].points > 0 && s.squad[slot as usize].boosts < crate::tree::BOOST_MAX {
            s = run(s, Command::Boost { slot });
        }
    }
    // Соль первой волны бот не ставит: новичок не знает про огонь босса и
    // тушит сам; соль нужна дальше, против сырости.
    let spots = [(LandKind::Salt, 6u8, 4u8), (LandKind::Tape, 9, 5), (LandKind::Lamp, 7, 2), (LandKind::Tape, 6, 6)];
    for (land, cx, cy) in spots {
        if land == LandKind::Salt && s.wave == 0 {
            continue;
        }
        s = run(s, Command::Place { land, cx, cy });
    }
    if s.work.hp * 2 < s.work.max_hp || s.work.fire > 0 {
        s = run(s, Command::Repair);
    }
    if s.squad.iter().any(|f| f.fallen || f.hp * 2 < f.max_hp) {
        s = run(s, Command::Heal);
    }
    for _ in 0..s.balance.economy.offer_size.max(1) {
        s = run(s, Command::Buy { index: 0 });
    }
    s
}

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WaveReport {
    pub wave: u8,
    pub seconds: u32,
    /// Здоровье работы после волны.
    pub work_hp: i32,
    pub lost: bool,
    /// Сколько секунд длился бой с боссом (0 — босса не было).
    #[serde(default)]
    pub boss_seconds: u32,
    /// Сколько раз карты отразили луч босса.
    #[serde(default)]
    pub reflections: u32,
    /// Самый высокий уровень огня за волну.
    #[serde(default)]
    pub fire_peak: u8,
    /// Пыль, набранная за волну (убитые и награда за волну).
    #[serde(default)]
    pub dust_earned: i32,
    /// Пыль, потраченная между предыдущей волной и этой.
    #[serde(default)]
    pub dust_spent: i32,
    /// Пыль на руках в конце волны, до трат.
    #[serde(default)]
    pub dust_left: i32,
}

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    pub profile: Profile,
    pub seed: u64,
    pub won: bool,
    pub cleared: u8,
    pub waves: Vec<WaveReport>,
    /// Урон работе по виду вредителя; пятна сырости — `puddles`.
    pub harm: Vec<(String, i32)>,
}

/// Сыграть партию ботом.
pub fn run(setup: &Setup) -> Report {
    run_with(setup, Profile::Rotate)
}

/// Сыграть партию ботом с выбранным профилем трат очков дерева.
pub fn run_with(setup: &Setup, profile: Profile) -> Report {
    let mut s = new_game(setup);
    let mut report = Report { seed: setup.seed, profile, ..Default::default() };
    let (mut earned_at, mut spent) = (0i32, 0i32);
    let mut harm: Vec<(String, i32)> = Vec::new();
    let (mut boss_at, mut reflections, mut fire_peak) = (None::<u32>, 0u32, 0u8);
    loop {
        match s.phase {
            Phase::Ready => {
                let before = s.dust;
                s = between_with(s, profile);
                spent = (before - s.dust).max(0);
                earned_at = s.dust_earned;
                s = begin_wave(s).0;
            }
            Phase::Fighting => {
                let i = input(&s);
                let (next, ev) = step(s, &i);
                for e in &ev {
                    match e {
                        Event::Hit { by, to: Who::Work, amount, .. } => {
                            let who = match by {
                                Who::Pest(id) => next
                                    .pests
                                    .iter()
                                    .find(|p| p.id == *id)
                                    .map_or_else(|| "pest".to_string(), |p| format!("{:?}", p.kind).to_lowercase()),
                                Who::Puddle => "puddles".to_string(),
                                Who::Work => "fire".to_string(),
                                _ => "other".to_string(),
                            };
                            match harm.iter_mut().find(|(k, _)| *k == who) {
                                Some(h) => h.1 += amount,
                                None => harm.push((who, *amount)),
                            }
                        }
                        Event::BossAppears { .. } => boss_at = Some(next.tick),
                        Event::Reflected { .. } => reflections += 1,
                        Event::FireLevel { level } => fire_peak = fire_peak.max(*level),
                        Event::WaveCleared { .. } | Event::Lost => {
                            let lost = matches!(e, Event::Lost);
                            report.waves.push(WaveReport {
                                wave: if let Event::WaveCleared { wave, .. } = e { *wave } else { next.wave },
                                seconds: next.tick / STEPS_PER_SECOND,
                                work_hp: if lost { 0 } else { next.work.hp },
                                lost,
                                boss_seconds: boss_at.map_or(0, |t| (next.tick - t) / STEPS_PER_SECOND),
                                reflections,
                                fire_peak,
                                dust_earned: next.dust_earned - earned_at,
                                dust_spent: spent,
                                dust_left: next.dust,
                            });
                            (boss_at, reflections, fire_peak) = (None, 0, 0);
                        }
                        _ => {}
                    }
                }
                s = next;
                if s.tick >= replay::MAX_WAVE_STEPS {
                    report.waves.push(WaveReport {
                        wave: s.wave,
                        seconds: s.tick / STEPS_PER_SECOND,
                        work_hp: s.work.hp,
                        lost: true,
                        ..Default::default()
                    });
                    break;
                }
            }
            Phase::Won | Phase::Lost => break,
        }
    }
    report.won = s.phase == Phase::Won;
    report.cleared = s.wave.min(s.waves);
    report.harm = harm;
    report
}
