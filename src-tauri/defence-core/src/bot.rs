//! Бот для пробы волн без человека (TASKS-WORK-DEFENCE.md § 3.4): админка
//! гоняет его по зёрнам и видит, на какой волне и от кого падает работа.
//! Играет как человек, который держит мышь на вредителе (автоудар): ведёт
//! героя к вредителю, ближайшему к работе, а луч солнца перекрывает собой.
//! Луч босса, на линии которого никто не стоит, отражает (встаёт на его линию
//! недалеко от работы); горящую работу тушит: подходит к ней и наводит на неё
//! мышь, пока рядом нет вредителей, которых надо бить.

use serde::{Deserialize, Serialize};

use crate::ground::LandKind;
use crate::*;

/// Ближе этого вредитель мешает тушить: бот сначала бьёт его.
const QUENCH_BUSY: i32 = 2500;
/// Где бот встаёт на линию луча босса: расстояние от центра работы.
const BEAM_STAND: i32 = 2200;

/// Ввод бота на этот шаг.
pub fn input(s: &State) -> Input {
    input_for(s, s.control as usize)
}

/// Ввод бота для карты `c` (в совместной партии — по одному на место).
pub fn input_for(s: &State, c: usize) -> Input {
    let Some(f) = s.squad.get(c) else { return Input::default() };
    let beam = s.pests.iter().find(|p| p.kind == PestKind::Sunbeam);
    // Луч босса, которого пока никто не отражает; ближайший к работе первым.
    let fire_beam = s
        .pests
        .iter()
        .filter(|p| p.kind == PestKind::FireBeam && p.hp > 0 && boss::covering(s, p.wx, p.wy).is_none())
        .min_by_key(|p| dist2(p.x, p.y, s.room.cx(), s.room.cy()));
    let nearest = s
        .pests
        .iter()
        .filter(|p| p.kind.targetable())
        .min_by_key(|p| dist2(p.x, p.y, s.room.cx(), s.room.cy()));
    let burning = s.work.fire > 0;
    if !s.boost_offer.is_empty() {
        // Усиление на выбор: берёт то, что выше в списке предпочтений.
        const LIKES: [Boost; 8] = [Boost::Damage, Boost::Armor, Boost::Mending, Boost::Quicker, Boost::Charge, Boost::Speed, Boost::Reach, Boost::Greed];
        let pick = LIKES.iter().find_map(|l| s.boost_offer.iter().position(|b| b == l)).unwrap_or(0);
        return Input { pressed: PRESS_BOOST[pick], aim_x: f.x, aim_y: f.y, ..Input::default() };
    }
    if nearest.is_none() && beam.is_none() && fire_beam.is_none() && !burning {
        return Input::default();
    }
    // Тушит, когда рядом нет вредителя, которого надо бить, или огонь сильный.
    let busy = nearest.is_some_and(|p| p.kind != PestKind::SunBoss && dist(p.x, p.y, f.x, f.y) < QUENCH_BUSY);
    let quench = burning && (!busy || s.work.fire >= 2);
    let (ax, ay) = if quench {
        (s.room.cx(), s.room.cy())
    } else {
        nearest.map_or((s.room.cx(), s.room.cy()), |p| (p.x, p.y))
    };
    // Оружие на полу, которое пригодится герою: бот сходит за ним, если ближе 4,5 клетки и не горит.
    let loot = if quench || fire_beam.is_some() || beam.is_some() { None } else { weapon_plan(s, f) };
    let (gx, gy) = if let Some(b) = fire_beam {
        // Точка на линии луча в `BEAM_STAND` от работы: там и отражает, и
        // достаёт до тушения.
        let (dx, dy) = toward(s.room.cx(), s.room.cy(), b.wx, b.wy, BEAM_STAND);
        (s.room.cx() + dx, s.room.cy() + dy)
    } else if quench {
        home(s.room, 0)
    } else if let Some(l) = &loot {
        (l.x, l.y)
    } else {
        beam.map_or((ax, ay), |b| ((b.x + s.room.cx()) / 2, (b.y + s.room.cy()) / 2))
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
    // Особая способность — когда заряд полон и вокруг не меньше трёх вредителей.
    let around = s.pests.iter().filter(|p| p.hp > 0 && p.kind.targetable() && dist(p.x, p.y, f.x, f.y) <= SPECIAL_RADIUS).count();
    let pressed = if s.charge >= CHARGE_MAX && around >= 3 { PRESS_SPECIAL } else { 0 };
    // Слабое оружие выбрасывается, только когда рядом никого и лежит лучшее.
    let drop = loot.as_ref().map_or(0, |l| l.drop);
    Input { held, pressed, aim_x: ax, aim_y: ay, auto: true, drop }
}

/// Что ждёт в следующей волне: от этого зависит, какое оружие брать.
struct Ahead {
    /// Мелких (мыши и моль) в волне.
    swarm: u32,
    damp: bool,
    /// Вор, вожак, матка, кот или босс.
    big: bool,
}

fn ahead(s: &State) -> Ahead {
    let mut a = Ahead { swarm: 0, damp: false, big: false };
    for g in s.plan.get(s.wave as usize).into_iter().flatten() {
        match g.kind {
            PestKind::Mouse | PestKind::Moth => a.swarm += u32::from(g.count),
            PestKind::Damp => a.damp = true,
            PestKind::Thief | PestKind::Alpha | PestKind::Queen | PestKind::Cat | PestKind::SunBoss => a.big = true,
            _ => {}
        }
    }
    a
}

/// Насколько оружие подходит к тому, что ждёт: стаям — молния, горшки, мины, магнит; сырости — огонь;
/// крупным и боссу — лазер, таран, дробовик, посох.
fn fit(kind: weapons::WeaponKind, a: &Ahead) -> i32 {
    use weapons::WeaponKind as K;
    let mut v = 0;
    if matches!(kind, K::ChainLightning | K::FirePots | K::Mines | K::Magnet) && a.swarm >= 10 {
        v += 2;
    }
    if matches!(kind, K::FirePots | K::Flamethrower) && a.damp {
        v += 2;
    }
    if matches!(kind, K::Laser | K::Ram | K::Shotgun | K::IceStaff) && a.big {
        v += 2;
    }
    v
}

/// Ценность вида для бота: ступень, уместность и поправка на цену.
fn worth(kind: weapons::WeaponKind, a: &Ahead, price: i32) -> i32 {
    weapons::tier(kind) as i32 * 6 + fit(kind, a) * 5 - price / 5
}

/// Что бот хочет от оружия на полу: куда идти и нужно ли сперва выбросить слабое из слота (код `Input::drop`).
struct LootPlan {
    x: i32,
    y: i32,
    drop: u8,
}

/// Лучшее оружие на полу ближе 4,5 клетки. Ценность: ступень, уместность, рост уровня; при занятых слотах
/// слабое (низшей ступени, найденное) выбрасывается ради более сильного. В опасности бот идёт только за тем, что рядом.
fn weapon_plan(s: &State, f: &Fighter) -> Option<LootPlan> {
    if s.weapon_drops.is_empty() || s.balance.weapons.on == 0 {
        return None;
    }
    let a = ahead(s);
    let free = f.weapons.len() < weapons::slots(s, s.control as usize);
    let threat = s.pests.iter().any(|p| p.hp > 0 && p.kind.targetable() && dist(p.x, p.y, f.x, f.y) < 1800);
    let weak = f.hp * 3 < f.max_hp || s.work.hp * 3 < s.work.max_hp;
    let reach = if threat || weak { 1200 } else { 4500 };
    // Самое слабое найденное оружие в руках: его можно сменить.
    let weakest = f
        .weapons
        .iter()
        .enumerate()
        .filter(|(_, h)| !h.bought)
        .min_by_key(|(_, h)| (weapons::tier(h.kind), h.level))
        .map(|(i, h)| (i, weapons::tier(h.kind)));
    s.weapon_drops
        .iter()
        .filter(|d| d.hold == 0 && dist(d.x, d.y, f.x, f.y) <= reach)
        .filter_map(|d| {
            let own = f.weapons.iter().find(|h| h.kind == d.kind);
            let (value, drop) = match own {
                Some(h) if h.bought && h.level + h.lent < weapons::LEVEL_MAX => (6, 0),
                Some(h) if !h.bought && h.level < weapons::LEVEL_MAX => (8 + weapons::tier(d.kind) as i32 * 3, 0),
                Some(_) => return None,
                None if free => (weapons::tier(d.kind) as i32 * 6 + fit(d.kind, &a) * 5 + 4, 0),
                None => match weakest {
                    Some((i, t)) if weapons::tier(d.kind) > t => ((weapons::tier(d.kind) as i32 - t as i32) * 6 + fit(d.kind, &a) * 5, i as u8 + 2),
                    _ => return None,
                },
            };
            Some((value * 1500 - dist(d.x, d.y, f.x, f.y), d, drop))
        })
        .max_by_key(|(score, d, _)| (*score, std::cmp::Reverse(d.id)))
        .map(|(_, d, drop)| LootPlan { x: d.x, y: d.y, drop })
}

/// Как бот выбирает улучшения. Нужен, чтобы видеть разброс между сборками:
/// ни одна не должна выигрывать заметно чаще остальных (план роста, этап 0).
/// `Rotate` — первое из предложенных, на нём стоит золотой снимок.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Profile {
    /// Первое из предложенных.
    #[default]
    Rotate,
    /// Развивать уже взятое и сочетания.
    Focus,
    /// Здоровье, броня, стойка и крепкий щит первыми.
    Health,
    /// Улучшения способностей и сочетания первыми.
    Abilities,
    /// Случайное из предложенных (от зерна партии, поэтому повторяется).
    Random,
}

pub const PROFILES: [Profile; 5] =
    [Profile::Rotate, Profile::Focus, Profile::Health, Profile::Abilities, Profile::Random];

/// Насколько улучшение нравится профилю.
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

/// Пыль на руках: у одиночной партии общая, у совместной — сумма мест.
fn total_dust(s: &State) -> i32 {
    if s.players.is_empty() { s.dust } else { s.players.iter().map(|e| e.dust).sum() }
}

fn total_earned(s: &State) -> i32 {
    if s.players.is_empty() { s.dust_earned } else { s.players.iter().map(|e| e.dust_earned).sum() }
}

/// Карта `slot` своя для бота? Вне совместной партии все карты свои; в ней — только карта места,
/// чья экономика подставлена.
fn own(s: &State, slot: usize) -> bool {
    s.seat.is_none_or(|k| usize::from(k) == slot)
}

/// Улучшения: выбрать из предложения каждой карты, потом свободные очки.
fn spend_menu(mut s: State, profile: Profile, rec: &mut Option<&mut protocol::Recorder>) -> State {
    let mut pick = s.seed ^ 0x3C3C_C3C3_u64;
    let seat = s.seat;
    let mine = |k: u8| seat.is_none_or(|q| q == k);
    for slot in (0..s.squad.len() as u8).filter(|&k| mine(k)) {
        while s.squad[slot as usize].points > 0 && !s.squad[slot as usize].menu.is_empty() {
            let f = &s.squad[slot as usize];
            let index = match profile {
                Profile::Rotate => 0,
                Profile::Random => (rng::next(&mut pick) % f.menu.len() as u64) as usize,
                _ => (0..f.menu.len()).max_by_key(|&i| (up_liking(profile, f.menu[i], &f.ups), -(i as i32))).unwrap_or(0),
            };
            match recorded(&s, Command::Pick { slot, index: index as u8 }, rec) {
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
        for slot in (0..s.squad.len() as u8).filter(|&k| mine(k)) {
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
        match recorded(&s, Command::Free { slot, up }, rec) {
            Ok((next, _)) => s = next,
            Err(_) => break,
        }
    }
    s
}

/// Между волнами: первая награда, очки улучшений по предложению, соль, лента
/// и лампа у работы, починка и лечение, когда плохо, затем покупки по порядку.
pub fn between(s: State) -> State {
    between_with(s, Profile::Rotate)
}

/// Между волнами совместной партии: каждое место играет бота на своей экономике и со своей картой.
/// Вне совместной партии — то же, что `between_with`.
pub fn between_coop(mut s: State, profile: Profile) -> State {
    if s.players.is_empty() {
        return between_with(s, profile);
    }
    for k in 0..s.players.len() {
        s = coop::run_seat(s, k, |s| between_inner(s, profile, &mut None));
    }
    s
}

/// То же, что `between_coop`, но каждая команда пишется в протокол.
pub fn between_coop_recorded(mut s: State, profile: Profile, rec: &mut protocol::Recorder) -> State {
    if s.players.is_empty() {
        return between_recorded(s, profile, rec);
    }
    for k in 0..s.players.len() {
        s = coop::run_seat(s, k, |s| between_inner(s, profile, &mut Some(&mut *rec)));
    }
    s
}

/// То же с выбором, как тратить очки улучшений.
pub fn between_with(s: State, profile: Profile) -> State {
    between_inner(s, profile, &mut None)
}

/// То же, но каждая команда пишется в протокол.
pub fn between_recorded(s: State, profile: Profile, rec: &mut protocol::Recorder) -> State {
    between_inner(s, profile, &mut Some(rec))
}

/// Выполнить команду и, если идёт запись, записать её.
fn recorded(s: &State, cmd: Command, rec: &mut Option<&mut protocol::Recorder>) -> Result<(State, Vec<Event>), Refusal> {
    let res = command(s.clone(), &cmd);
    if let Some(r) = rec.as_deref_mut() {
        match &res {
            Ok((after, ev)) => r.command(s, &cmd, Ok((after, ev))),
            Err(why) => r.command(s, &cmd, Err(why)),
        }
    }
    res
}

/// Необычные команды между волнами: чтобы протокол видел и их. Не часть обычной игры бота
/// (`between` и `run` их не делают, числа баланса не меняются): только пакетный прогон.
/// `before` — до выбора награды и трат, `after` — после. Решает номер волны и зерно партии.
pub fn exercise_before(mut s: State, rec: &mut protocol::Recorder) -> State {
    let k = s.seed.wrapping_add(u64::from(s.wave));
    let rec = &mut Some(rec);
    if k % 3 == 0 && !s.offer.is_empty() {
        s = recorded(&s, Command::MoreOptions { of: crate::OfferKind::Rewards }, rec).map_or(s, |r| r.0);
        // Второе нажатие в той же паузе дороже первого: без него цена со ступенью не проверялась.
        s = recorded(&s, Command::MoreOptions { of: crate::OfferKind::Shop }, rec).map_or(s, |r| r.0);
    }
    if k % 4 == 1 && !s.offer.is_empty() {
        s = recorded(&s, Command::Remove { of: crate::OfferKind::Rewards, index: 1 }, rec).map_or(s, |r| r.0);
    }
    if k % 3 == 1 {
        s = recorded(&s, Command::MoreOptions { of: crate::OfferKind::Shop }, rec).map_or(s, |r| r.0);
    }
    if k % 4 == 2 {
        s = recorded(&s, Command::Remove { of: crate::OfferKind::Shop, index: 0 }, rec).map_or(s, |r| r.0);
    }
    for slot in 0..s.squad.len() as u8 {
        if (k + u64::from(slot)) % 5 == 0 {
            s = recorded(&s, Command::MoreUpgrades { slot }, rec).map_or(s, |r| r.0);
        }
        if (k + u64::from(slot)) % 5 == 2 {
            s = recorded(&s, Command::RemoveUpgrade { slot, index: 0 }, rec).map_or(s, |r| r.0);
        }
    }
    s
}

pub fn exercise_after(mut s: State, rec: &mut protocol::Recorder) -> State {
    let k = s.seed.wrapping_add(u64::from(s.wave));
    let rec = &mut Some(rec);
    for (land, cx, cy) in [(LandKind::Screen, 8u8, 4u8), (LandKind::Mousetrap, 5, 5), (LandKind::Rug, 10, 6)] {
        s = recorded(&s, Command::Place { land, cx, cy }, rec).map_or(s, |r| r.0);
    }
    if k % 2 == 0 {
        let slot = (k % 3) as u8;
        if let Ok((next, _)) = recorded(&s, Command::Retake { slot }, rec) {
            s = next;
            s = recorded(&s, Command::Pick { slot, index: 0 }, rec).map_or(s, |r| r.0);
        }
    }
    if k % 3 == 2 && !s.bought.is_empty() {
        s = recorded(&s, Command::Sell { index: 0 }, rec).map_or(s, |r| r.0);
    }
    if k % 4 == 3 && s.squad.len() > 2 {
        let card = s.squad[2].card.clone();
        s = recorded(&s, Command::Replace { slot: 2, card }, rec).map_or(s, |r| r.0);
    }
    s
}

fn between_inner(mut s: State, profile: Profile, rec: &mut Option<&mut protocol::Recorder>) -> State {
    if !s.offer.is_empty() {
        s = recorded(&s, Command::Reward { index: 0 }, rec).map_or(s, |r| r.0);
    }
    s = spend_menu(s, profile, rec);
    // Соль первой волны бот не ставит: новичок не знает про огонь босса и
    // тушит сам; соль нужна дальше, против сырости.
    let spots = [(LandKind::Salt, 6u8, 4u8), (LandKind::Tape, 9, 5), (LandKind::Lamp, 7, 2), (LandKind::Tape, 6, 6)];
    for (land, cx, cy) in spots {
        if land == LandKind::Salt && s.wave == 0 {
            continue;
        }
        s = recorded(&s, Command::Place { land, cx, cy }, rec).map_or(s, |r| r.0);
    }
    if s.work.hp * 2 < s.work.max_hp || s.work.fire > 0 {
        s = recorded(&s, Command::Repair, rec).map_or(s, |r| r.0);
    }
    if s.squad.iter().enumerate().any(|(i, f)| own(&s, i) && (f.fallen || f.hp * 2 < f.max_hp)) {
        s = recorded(&s, Command::Heal, rec).map_or(s, |r| r.0);
    }
    // Оружие: только герою (бот не переключает карты), по ситуации следующей волны, ступени и цене.
    // Не хватает слота — слабое купленное продаётся ради заметно лучшего.
    if s.balance.weapons.on != 0 {
        s = buy_weapons(s, rec);
    }
    for _ in 0..s.balance.economy.offer_size.max(1) {
        s = recorded(&s, Command::Buy { index: 0 }, rec).map_or(s, |r| r.0);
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
                let before = total_dust(&s);
                s = between_coop(s, profile);
                spent = (before - total_dust(&s)).max(0);
                earned_at = total_earned(&s);
                s = begin_wave(s).0;
            }
            Phase::Fighting => {
                let (next, ev) = if s.players.is_empty() {
                    let i = input(&s);
                    step(s, &i)
                } else {
                    let inputs: Vec<Input> = (0..s.squad.len()).map(|k| input_for(&s, k)).collect();
                    step_coop(s, &inputs)
                };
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
                                dust_earned: total_earned(&next) - earned_at,
                                dust_spent: spent,
                                dust_left: total_dust(&next),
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

/// Купить герою лучшее оружие из доступного: по ценности (`worth`); слот занят — продать худшее купленное,
/// если новое заметно лучше.
fn buy_weapons(mut s: State, rec: &mut Option<&mut protocol::Recorder>) -> State {
    let a = ahead(&s);
    for _ in 0..3 {
        let held: Vec<weapons::WeaponKind> = s.squad[0].weapons.iter().map(|h| h.kind).collect();
        let best = weapons::KINDS
            .iter()
            .copied()
            .filter(|k| !held.contains(k) && weapons::on_sale(&s, *k) && weapons::price(&s.balance, *k) <= s.dust)
            .max_by_key(|k| worth(*k, &a, weapons::price(&s.balance, *k)));
        let Some(kind) = best else { break };
        let want = worth(kind, &a, weapons::price(&s.balance, kind));
        if s.squad[0].weapons.len() >= weapons::slots(&s, 0) {
            // Слотов нет: худшее купленное уходит, если новое лучше хотя бы на ступень.
            let worst = s.squad[0]
                .weapons
                .iter()
                .enumerate()
                .filter(|(_, h)| h.bought)
                .min_by_key(|(_, h)| worth(h.kind, &a, i32::from(h.paid)))
                .map(|(i, h)| (i, worth(h.kind, &a, i32::from(h.paid))));
            match worst {
                Some((i, v)) if want >= v + 6 => {
                    s = recorded(&s, Command::SellWeapon { slot: 0, index: i as u8 }, rec).map_or(s, |r| r.0);
                }
                _ => break,
            }
        }
        match recorded(&s, Command::BuyWeapon { kind, slot: 0, replace: None }, rec) {
            Ok((next, _)) => s = next,
            Err(_) => break,
        }
    }
    s
}
