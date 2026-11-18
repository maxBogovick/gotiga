//! Совместная партия, этап B плана `TASKS-DEFENCE-MULTIPLAYER.md`: места, раздельная
//! экономика, ввод по местам. Главная защита — одно место играет бит в бит как одиночная
//! партия (без временных усилений и оружия, которых в совместной нет).

mod common;

use defence_core::card::CardStats;
use defence_core::*;

fn card(power: i32, health: i32, reach: i32, step: i32) -> CardStats {
    CardStats { power, health, armor: 1, ward: 1, reach, step, verbs: vec![], race: String::new() }
}

fn members(n: usize) -> Vec<Member> {
    [card(16, 40, 2, 3), card(14, 36, 3, 4), card(12, 44, 1, 5)]
        .into_iter()
        .take(n)
        .map(|stats| Member { stats, level: 3, ..Default::default() })
        .collect()
}

/// Совместная партия на `seats` мест; `seats == 0` — одиночная партия одной карты
/// без оружия (чтобы её можно было сравнить с совместной на одно место).
fn setup(seed: u64, seats: u8, hard: bool) -> Setup {
    let n = if seats == 0 { 1 } else { usize::from(seats) };
    let mut balance = balance::Balance::default();
    assert!(balance.set("weapons.on", 0));
    Setup {
        seed,
        work: WorkSpec { health: 120, armor: 1, material: Material::Cloth },
        squad: members(n),
        seats,
        hard,
        balance,
        ..Default::default()
    }
}

/// Следующий ввод из счётчика: движение и способности без Tab.
fn pseudo(x: &mut u64, k: u64) -> Input {
    *x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407 ^ k);
    let r = *x >> 33;
    Input {
        held: (r & 15) as u8,
        pressed: if r % 11 == 0 { PRESS_ACT1 } else if r % 13 == 0 { PRESS_ACT2 } else if r % 17 == 0 { PRESS_SPECIAL } else { 0 },
        aim_x: ((r >> 4) % 16_000) as i32,
        aim_y: ((r >> 12) % 10_000) as i32,
        auto: r % 3 == 0,
        drop: 0,
    }
}

fn hash(text: &str) -> u64 {
    common::fnv(text)
}

/// Участники: одиночная партия или совместная; одни и те же действия между волнами.
struct Game {
    s: State,
    coop: bool,
}

impl Game {
    fn new(setup: &Setup) -> Game {
        Game { s: new_game(setup), coop: setup.seats > 0 }
    }
    fn offer_len(&self, seat: usize) -> usize {
        if self.coop { self.s.players[seat].offer.len() } else { self.s.offer.len() }
    }
    fn shop_len(&self, seat: usize) -> usize {
        if self.coop { self.s.players[seat].shop.len() } else { self.s.shop.len() }
    }
    fn dust(&self, seat: usize) -> i32 {
        if self.coop { self.s.players[seat].dust } else { self.s.dust }
    }
    fn cmd(&mut self, seat: usize, c: &Command) -> Result<Vec<Event>, &'static str> {
        let s = self.s.clone();
        let (next, ev) = if self.coop { coop::command_seat(s, seat, c)? } else { command(s, c)? };
        self.s = next;
        Ok(ev)
    }
    /// Между волнами: первая награда, первый предмет «Магазина», какой по карману, очко в улучшение.
    fn between(&mut self) {
        for seat in 0..self.s.squad.len() {
            if self.offer_len(seat) > 0 {
                self.cmd(seat, &Command::Reward { index: 0 }).unwrap();
            }
            if self.shop_len(seat) > 0 {
                let _ = self.cmd(seat, &Command::Buy { index: 0 });
            }
            if self.s.squad[seat].points > 0 && !self.s.squad[seat].menu.is_empty() {
                let _ = self.cmd(seat, &Command::Pick { slot: seat as u8, index: 0 });
            }
        }
    }
    fn begin(&mut self) {
        let (s, _) = begin_wave(self.s.clone());
        self.s = s;
        assert_eq!(self.s.phase, Phase::Fighting, "волна не началась");
        if !self.coop {
            // В совместной партии временных усилений нет; у одиночной выключаем для сравнения.
            self.s.xp_need = 0;
        }
    }
    /// Волна по вводу: `inputs(шаг)` для каждого места. Возвращает сводку каждого шага.
    fn fight(&mut self, x: &mut u64, max: u32) -> Vec<String> {
        let mut out = Vec::new();
        let seats = self.s.squad.len();
        for _ in 0..max {
            if self.s.phase != Phase::Fighting {
                break;
            }
            let inputs: Vec<Input> = (0..seats).map(|k| pseudo(x, k as u64)).collect();
            let (next, _) = if self.coop { step_coop(self.s.clone(), &inputs) } else { step(self.s.clone(), &inputs[0]) };
            self.s = next;
            let line = serde_json::to_string(&(self.s.tick, &self.s.work, &self.s.squad, &self.s.pests, &self.s.drops, &self.s.shots, &self.s.lands)).unwrap();
            out.push(line);
        }
        out
    }
}

/// Одно место совместной партии играет так же, как одиночная партия: карты, вредители,
/// работа, выстрелы и пыль совпадают на каждом шаге каждой волны.
#[test]
fn one_seat_plays_like_solo() {
    for seed in [1u64, 7, 42, 99, 2026] {
        for hard in [false, true] {
            let (mut solo, mut coop) = (Game::new(&setup(seed, 0, hard)), Game::new(&setup(seed, 1, hard)));
            let (mut xs, mut xc) = (seed, seed);
            for wave in 0..4 {
                solo.between();
                coop.between();
                assert_eq!(solo.dust(0), coop.dust(0), "пыль до волны {wave}, зерно {seed}, хард {hard}");
                assert_eq!(solo.offer_len(0), coop.offer_len(0));
                solo.begin();
                coop.begin();
                let a = solo.fight(&mut xs, 30 * 90);
                let b = coop.fight(&mut xc, 30 * 90);
                if a != b {
                    let at = a.iter().zip(&b).position(|(p, q)| p != q).unwrap_or(a.len().min(b.len()));
                    let (pa, pb): (serde_json::Value, serde_json::Value) = (
                        serde_json::from_str(a.get(at).map_or("null", |s| s)).unwrap(),
                        serde_json::from_str(b.get(at).map_or("null", |s| s)).unwrap(),
                    );
                    let names = ["tick", "work", "squad", "pests", "drops", "shots", "lands"];
                    for (i, n) in names.iter().enumerate() {
                        if pa.get(i) != pb.get(i) {
                            panic!("волна {wave}, шаг {at} (длины {} и {}), зерно {seed}, хард {hard}: разошлось {n}\nодиночная: {}\nсовместная: {}", a.len(), b.len(), pa.get(i).map_or(String::new(), |v| v.to_string()), pb.get(i).map_or(String::new(), |v| v.to_string()));
                        }
                    }
                    panic!("длины разные: {} и {}", a.len(), b.len());
                }
                assert_eq!(solo.s.phase, coop.s.phase);
                println!("зерно {seed} хард {hard} волна {wave}: шагов {} фаза {:?}", a.len(), solo.s.phase);
                if solo.s.phase != Phase::Ready {
                    break;
                }
                assert_eq!(solo.dust(0), coop.dust(0), "пыль после волны {wave}, зерно {seed}");
            }
        }
    }
}

/// Тот же ввод — та же партия, на двух и трёх местах; другое зерно — другая.
#[test]
fn coop_is_deterministic() {
    for seats in [2u8, 3] {
        let run = |seed: u64| {
            let mut g = Game::new(&setup(seed, seats, false));
            let mut x = seed;
            let mut all: Vec<u64> = Vec::new();
            for _ in 0..3 {
                g.between();
                g.begin();
                all.extend(g.fight(&mut x, 30 * 60).iter().map(|l| hash(l)));
                if g.s.phase != Phase::Ready {
                    break;
                }
            }
            (all, serde_json::to_string(&g.s).unwrap())
        };
        let (a, sa) = run(5);
        let (b, sb) = run(5);
        assert_eq!(a, b);
        assert_eq!(hash(&sa), hash(&sb));
        let (c, _) = run(6);
        assert_ne!(a, c, "другое зерно дало ту же партию");
    }
}

/// Покупка одного места не трогает пыль, «Магазин» и награды другого; чужая карта закрыта.
#[test]
fn economies_are_separate() {
    // Числа coop по умолчанию делают партию трудной: для проверки экономики отряд должен пережить волну.
    let mut st = setup(3, 3, false);
    for k in ["coop.countTrio", "coop.hpTrio"] {
        assert!(st.balance.set(k, 100));
    }
    let mut g = Game::new(&st);
    for e in &mut g.s.players {
        e.dust = 100;
    }
    assert!(g.s.players.iter().all(|e| !e.offer.is_empty() || e.shop.is_empty()));
    // Первая волна прошла: у каждого места своё предложение и свой «Магазин».
    g.begin();
    let mut x = 1;
    g.fight(&mut x, 30 * 120);
    println!("экономика: фаза после волны {:?}", g.s.phase);
    assert_eq!(g.s.phase, Phase::Ready, "отряд не прошёл первую волну: сценарий проверки экономики не состоялся");
    for seat in 0..3 {
        assert!(g.offer_len(seat) > 0, "у места {seat} нет награды");
        assert!(g.shop_len(seat) > 0, "у места {seat} нет «Магазина»");
    }
    let before: Vec<i32> = (0..3).map(|k| g.dust(k)).collect();
    let bought_before = g.s.players[1].bought.len();
    g.cmd(0, &Command::Reward { index: 0 }).unwrap();
    g.cmd(0, &Command::Buy { index: 0 }).unwrap();
    assert!(g.dust(0) < before[0], "место 0 ничего не потратило");
    assert_eq!(g.dust(1), before[1]);
    assert_eq!(g.dust(2), before[2]);
    assert_eq!(g.s.players[1].bought.len(), bought_before);
    assert!(g.offer_len(1) > 0, "награда места 1 исчезла");
    // Пока места 1 и 2 не взяли награду, волна не начинается.
    let (blocked, ev) = begin_wave(g.s.clone());
    assert_eq!(blocked.phase, Phase::Ready);
    assert!(ev.is_empty());
}

/// Чужую карту трогать нельзя, замена помощника закрыта, чужое место не существует.
#[test]
fn seats_cannot_touch_each_other() {
    let g = Game::new(&setup(4, 2, false));
    let s = g.s;
    let r = coop::command_seat(s.clone(), 0, &Command::Take { slot: 1, up: upgrades::Up::ShotRange });
    assert_eq!(r.err(), Some("notYourCard"));
    let r = coop::command_seat(s.clone(), 1, &Command::Retake { slot: 0 });
    assert_eq!(r.err(), Some("notYourCard"));
    let r = coop::command_seat(s.clone(), 0, &Command::Replace { slot: 1, card: members(1).remove(0) });
    assert_eq!(r.err(), Some("coopNoReplace"));
    let r = coop::command_seat(s.clone(), 5, &Command::Heal);
    assert_eq!(r.err(), Some("noSuchSeat"));
    // Одиночную партию команда места не берёт.
    let solo = new_game(&setup(4, 0, false));
    assert_eq!(coop::command_seat(solo, 0, &Command::Heal).err(), Some("notCoop"));
}

/// Лечение и награда «Возвращение» действуют на карту своего места, а не всего отряда.
#[test]
fn heal_touches_only_own_card() {
    let mut g = Game::new(&setup(8, 2, false));
    g.s.squad[0].hp = 1;
    g.s.squad[1].hp = 1;
    g.s.players[0].dust = 50;
    g.cmd(0, &Command::Heal).unwrap();
    assert_eq!(g.s.squad[0].hp, g.s.squad[0].max_hp);
    assert_eq!(g.s.squad[1].hp, 1, "карта места 1 вылечилась чужими деньгами");
    assert_eq!(g.s.players[1].dust, 0);
}

/// Каждое место двигает только свою карту.
#[test]
fn input_moves_own_card() {
    let mut g = Game::new(&setup(9, 3, false));
    g.begin();
    let start: Vec<(i32, i32)> = g.s.squad.iter().map(|f| (f.x, f.y)).collect();
    let mut inputs = vec![Input::default(); 3];
    inputs[1].held = HELD_UP;
    for _ in 0..20 {
        let (next, _) = step_coop(g.s.clone(), &inputs);
        g.s = next;
    }
    assert_eq!((g.s.squad[0].x, g.s.squad[0].y), start[0]);
    assert_eq!((g.s.squad[2].x, g.s.squad[2].y), start[2]);
    assert!(g.s.squad[1].y < start[1].1, "карта места 1 не сдвинулась вверх");
}

/// Кучку пыли подбирает ближайшая карта, и пыль попадает в её место.
#[test]
fn dust_goes_to_the_card_that_picks_it() {
    let mut g = Game::new(&setup(11, 3, false));
    g.begin();
    let (x, y) = (g.s.squad[2].x, g.s.squad[2].y);
    g.s.drops.push(DustPile { id: 9_999_999, x, y, amount: 7, left: 100 });
    let before: Vec<i32> = g.s.players.iter().map(|e| e.dust).collect();
    let (next, _) = step_coop(g.s.clone(), &[Input::default(); 3]);
    g.s = next;
    assert_eq!(g.s.players[2].dust, before[2] + 7);
    assert_eq!(g.s.players[0].dust, before[0]);
    assert_eq!(g.s.players[1].dust, before[1]);
}

/// Совместная партия сохраняется и читается обратно; одиночная поля `players` не пишет.
#[test]
fn state_roundtrip_and_solo_has_no_players_field() {
    let mut g = Game::new(&setup(12, 2, false));
    g.s.players[1].dust = 33;
    g.begin();
    let text = serde_json::to_string(&g.s).unwrap();
    let back: State = serde_json::from_str(&text).unwrap();
    assert_eq!(back.players.len(), 2);
    assert_eq!(back.players[1].dust, 33);
    assert_eq!(back.seat, None);
    let solo = serde_json::to_value(new_game(&setup(12, 0, false))).unwrap();
    assert!(solo.get("players").is_none(), "в одиночной партии появилось поле players");
}

/// В совместной партии нет окна выбора временного усиления.
#[test]
fn no_boosts_in_coop() {
    let mut g = Game::new(&setup(13, 2, false));
    g.begin();
    assert_eq!(g.s.xp_need, 0);
    let mut x = 13;
    g.fight(&mut x, 30 * 60);
    assert!(g.s.boost_offer.is_empty());
}

// ── Оружие по местам ────────────────────────────────────────────────────

/// Совместная партия с включённым оружием; `slots` — слотов у карты.
fn armed(seed: u64, seats: u8, slots: i32) -> Setup {
    let mut s = setup(seed, seats, false);
    assert!(s.balance.set("weapons.on", 1));
    assert!(s.balance.set("weapons.slots", slots));
    s
}

fn crossbow() -> weapons::Held {
    weapons::Held { kind: weapons::WeaponKind::Crossbow, level: 1, charges: 9, full: 9, bought: false, wait: 0, heat: 0, aim: 0, paid: 0, lent: 0 }
}

fn drop_at(x: i32, y: i32) -> weapons::WeaponDrop {
    weapons::WeaponDrop { id: 1, x, y, kind: weapons::WeaponKind::Shotgun, level: 1, charges: 5, left: 600, hold: 0 }
}

fn fighting(setup: &Setup) -> State {
    let mut g = Game::new(setup);
    g.begin();
    g.s.spawns.clear();
    g.s.pests.clear();
    g.s
}

/// Оружие с пола берёт то место, чья карта ближе, и только оно.
#[test]
fn the_nearest_seat_takes_a_dropped_weapon() {
    let mut s = fighting(&armed(31, 2, 2));
    (s.squad[0].x, s.squad[0].y) = (3000, 3000);
    (s.squad[1].x, s.squad[1].y) = (10_000, 5000);
    s.weapon_drops.push(drop_at(10_200, 5000));
    let (s, ev) = step_coop(s, &[Input::default(), Input::default()]);
    assert!(s.weapon_drops.is_empty());
    assert!(s.squad[0].weapons.is_empty());
    assert_eq!(s.squad[1].weapons.len(), 1);
    assert!(ev.iter().any(|e| matches!(e, Event::WeaponTaken { slot: 1, .. })));
}

/// Ближнему некуда класть — оружие берёт следующее место.
#[test]
fn a_full_seat_leaves_the_weapon_to_the_next() {
    let mut s = fighting(&armed(32, 2, 1));
    (s.squad[0].x, s.squad[0].y) = (10_000, 5000);
    (s.squad[1].x, s.squad[1].y) = (10_100, 5000);
    s.squad[1].weapons.push(crossbow());
    s.weapon_drops.push(drop_at(10_080, 5000));
    let (s, _) = step_coop(s, &[Input::default(), Input::default()]);
    assert_eq!(s.squad[0].weapons.len(), 1, "оружие должно достаться месту 0");
    assert_eq!(s.squad[1].weapons.len(), 1);
}

/// Покупка идёт за пыль своего места, в слот своей карты.
#[test]
fn a_seat_buys_a_weapon_with_its_own_dust() {
    let mut g = Game::new(&armed(33, 2, 2));
    g.s.players[1].dust = 500;
    g.s.players[0].dust = 500;
    let kind = weapons::WeaponKind::Crossbow;
    assert_eq!(g.cmd(0, &Command::BuyWeapon { kind, slot: 1, replace: None }), Err("notYourCard"));
    let ev = g.cmd(1, &Command::BuyWeapon { kind, slot: 1, replace: None }).unwrap();
    assert!(ev.iter().any(|e| matches!(e, Event::WeaponBought { slot: 1, .. })));
    assert!(g.s.players[1].dust < 500);
    assert_eq!(g.s.players[0].dust, 500);
    assert_eq!(g.s.squad[1].weapons.len(), 1);
    assert!(g.s.squad[0].weapons.is_empty());
}

/// Оружие стреляет у каждого места, а не только у первого.
#[test]
fn every_seat_fires_its_weapons() {
    let mut g = Game::new(&armed(34, 2, 2));
    g.s.squad[1].weapons.push(weapons::Held { bought: true, ..crossbow() });
    g.begin();
    let mut fired = false;
    let mut x = 5;
    for _ in 0..30 * 40 {
        if g.s.phase != Phase::Fighting {
            break;
        }
        let inputs = [pseudo(&mut x, 0), pseudo(&mut x, 1)];
        let (s, ev) = step_coop(g.s.clone(), &inputs);
        g.s = s;
        fired |= ev.iter().any(|e| matches!(e, Event::WeaponFired { slot: 1, .. }));
    }
    assert!(fired, "оружие места 1 ни разу не выстрелило");
}

/// Клавиша сброса работает у любого места.
#[test]
fn any_seat_can_drop_its_weapon() {
    let mut s = fighting(&armed(35, 2, 2));
    s.squad[1].weapons.push(crossbow());
    let second = Input { drop: 1, ..Default::default() };
    let (s, ev) = step_coop(s, &[Input::default(), second]);
    assert!(s.squad[1].weapons.is_empty());
    assert_eq!(s.weapon_drops.len(), 1);
    assert!(ev.iter().any(|e| matches!(e, Event::WeaponDropped { .. })));
}

// ── Этап C: возрождение, передача пыли, отвал, масштаб, бот ─────────────

/// Павшую карту возрождает союзник, стоящий рядом достаточно долго; без союзника ход убывает.
#[test]
fn an_ally_revives_a_fallen_card() {
    let mut g = Game::new(&setup(21, 2, false));
    g.begin();
    let steps = g.s.balance.coop.revive_steps;
    g.s.squad[1].fallen = true;
    g.s.squad[1].hp = 0;
    // Союзник у павшей карты.
    (g.s.squad[0].x, g.s.squad[0].y) = (g.s.squad[1].x + 500, g.s.squad[1].y);
    g.s.pests.clear();
    g.s.spawns.clear();
    let mut revived = false;
    for n in 0..steps + 5 {
        let (next, ev) = step_coop(g.s.clone(), &[Input::default(); 2]);
        g.s = next;
        if ev.iter().any(|e| matches!(e, Event::Revived { slot: 1, by: 0, .. })) {
            assert!(n + 1 >= steps, "возродилась раньше срока: шаг {n}");
            revived = true;
            break;
        }
    }
    assert!(revived, "союзник у карты не возродил её за {steps} шагов");
    let f = &g.s.squad[1];
    assert!(!f.fallen);
    assert_eq!(f.hp, (f.max_hp * g.s.balance.coop.revive_percent / 100).max(1));
}

/// Ход возрождения убывает, когда союзник отошёл, и не доходит до конца, если рядом никого.
#[test]
fn revive_progress_decays_without_an_ally() {
    let mut g = Game::new(&setup(22, 2, false));
    g.begin();
    g.s.pests.clear();
    g.s.spawns.clear();
    g.s.squad[1].fallen = true;
    g.s.squad[1].hp = 0;
    (g.s.squad[0].x, g.s.squad[0].y) = (g.s.squad[1].x + 500, g.s.squad[1].y);
    for _ in 0..30 {
        g.s = step_coop(g.s.clone(), &[Input::default(); 2]).0;
    }
    let progress = g.s.squad[1].revive;
    assert!(progress >= 25, "ход возрождения не растёт: {progress}");
    // Союзник ушёл далеко.
    (g.s.squad[0].x, g.s.squad[0].y) = (g.s.squad[1].x + 6000, g.s.squad[1].y);
    for _ in 0..10 {
        g.s = step_coop(g.s.clone(), &[Input::default(); 2]).0;
    }
    assert!(g.s.squad[1].revive < progress, "ход возрождения не убывает");
    assert!(g.s.squad[1].fallen);
}

/// Передача пыли: сумма сохраняется, пределы работают, себе и вне паузы нельзя.
#[test]
fn gifts_move_dust_within_limits() {
    let mut g = Game::new(&setup(23, 3, false));
    g.s.players[0].dust = 500;
    let total = |g: &Game| -> i32 { g.s.players.iter().map(|e| e.dust).sum() };
    let before = total(&g);
    let (wave, game) = (g.s.balance.coop.gift_wave, g.s.balance.coop.gift_game);
    g.cmd(0, &Command::Gift { to: 2, amount: 20 }).unwrap();
    assert_eq!(g.s.players[0].dust, 480);
    assert_eq!(g.s.players[2].dust, 20);
    assert_eq!(total(&g), before, "пыль появилась или исчезла при передаче");
    assert_eq!(g.cmd(0, &Command::Gift { to: 0, amount: 5 }).err(), Some("noSuchSeat"));
    assert_eq!(g.cmd(0, &Command::Gift { to: 9, amount: 5 }).err(), Some("noSuchSeat"));
    assert_eq!(g.cmd(0, &Command::Gift { to: 1, amount: 0 }).err(), Some("badAmount"));
    assert_eq!(g.cmd(1, &Command::Gift { to: 0, amount: 99 }).err(), Some("noDust"));
    assert_eq!(g.cmd(0, &Command::Gift { to: 1, amount: wave }).err(), Some("giftLimit"));
    g.cmd(0, &Command::Gift { to: 1, amount: wave - 20 }).unwrap();
    assert_eq!(g.cmd(0, &Command::Gift { to: 1, amount: 1 }).err(), Some("giftLimit"), "предел за паузу не держит");
    // Новая пауза: предел за паузу сбрасывается, предел за партию остаётся.
    g.s.players[0].gifted_wave = 0;
    g.s.players[0].gifted_total = game - 5;
    assert_eq!(g.cmd(0, &Command::Gift { to: 1, amount: 10 }).err(), Some("giftLimit"), "предел за партию не держит");
    g.cmd(0, &Command::Gift { to: 1, amount: 5 }).unwrap();
    // Одиночная партия передач не знает; в бою передавать нельзя.
    let solo = new_game(&setup(23, 0, false));
    assert_eq!(command(solo, &Command::Gift { to: 0, amount: 1 }).err(), Some("coopOnly"));
    g.begin();
    assert_eq!(g.cmd(0, &Command::Gift { to: 1, amount: 1 }).err(), Some("notBetweenWaves"));
}

/// Место без связи ведёт помощник-ИИ: карта бьёт сама; ввод с места, которого нет на связи, не берётся.
#[test]
fn a_seat_without_connection_is_led_by_the_ai() {
    let mut g = Game::new(&setup(24, 2, false));
    g.begin();
    coop::set_connected(&mut g.s, 1, false);
    // Игрок без связи «жмёт» вправо, но его ввод не берётся: карта стоит.
    let held = Input { held: HELD_RIGHT, ..Default::default() };
    let at = (g.s.squad[1].x, g.s.squad[1].y);
    for _ in 0..30 {
        g.s = step_coop(g.s.clone(), &[Input::default(), held]).0;
    }
    assert_eq!((g.s.squad[1].x, g.s.squad[1].y), at, "карта места без связи пошла по чужому вводу");
    // Помощник бьёт: за волну карта без связи наносит урон.
    let mut hits = 0;
    for _ in 0..30 * 40 {
        if g.s.phase != Phase::Fighting {
            break;
        }
        let (next, ev) = step_coop(g.s.clone(), &[Input::default(), Input::default()]);
        g.s = next;
        hits += ev.iter().filter(|e| matches!(e, Event::Hit { by: Who::Fighter(1), to: Who::Pest(_), .. })).count();
    }
    assert!(hits > 0, "карта места без связи ничего не ударила");
    coop::set_connected(&mut g.s, 1, true);
    assert!(g.s.players[1].connected);
}

/// На двоих и троих вредителей больше и они крепче, работа крепче; одно место — как одиночная.
#[test]
fn more_players_mean_more_and_tougher_pests() {
    let pests = |seats: u8| -> (usize, i32, i32) {
        let mut g = Game::new(&setup(25, seats, false));
        g.begin();
        let n = g.s.spawns.len();
        let hp = scaled_hp_probe(&g.s);
        (n, hp, g.s.work.max_hp)
    };
    let (n0, hp0, w0) = pests(0);
    let (n1, hp1, w1) = pests(1);
    let (n2, hp2, w2) = pests(2);
    let (n3, hp3, w3) = pests(3);
    assert_eq!((n0, hp0, w0), (n1, hp1, w1), "одно место не должно менять числа");
    assert!(n2 > n1 && n3 > n2, "вредителей не больше: {n1} {n2} {n3}");
    assert!(hp2 > hp1 && hp3 > hp2, "вредители не крепче: {hp1} {hp2} {hp3}");
    assert!(w2 > w1 && w3 >= w2, "работа не крепче: {w1} {w2} {w3}");
}

/// Крепость мыши первой волны (через публичный путь: вредитель выходит с этим здоровьем).
fn scaled_hp_probe(s: &State) -> i32 {
    let mut s = s.clone();
    let inputs = vec![Input::default(); s.players.len().max(1)];
    s.pests.clear();
    for _ in 0..30 * 20 {
        s = step_coop(s, &inputs).0;
        if let Some(p) = s.pests.first() {
            return p.max_hp;
        }
    }
    panic!("за 20 секунд ни один вредитель не вышел");
}

/// Бот играет совместную партию целиком на 2 и 3 места и доходит до конца (не падает, не зацикливается).
#[test]
fn the_bot_plays_a_coop_game() {
    for seats in [2u8, 3] {
        for seed in 1..=3u64 {
            let r = bot::run(&setup(seed, seats, false));
            assert!(!r.waves.is_empty(), "бот не сыграл ни одной волны ({seats} места, зерно {seed})");
        }
    }
}

/// Победы бота по числу мест (для подбора чисел `coop`): `--ignored --nocapture`.
/// Те же карты, что в `difficulty.rs`: одиночная партия на 1–3 карты против совместной на 2–3 места.
#[test]
#[ignore]
fn coop_sweep() {
    for hard in [false, true] {
        for level in [1u8, 4] {
            let mut line = format!("{:<10} ур.{level}:", if hard { "хард" } else { "спокойный" });
            for (name, size, seats) in [("1 карта", 1usize, 0u8), ("3 карты", 3, 0), ("2 места", 2, 2), ("3 места", 3, 3)] {
                let (mut won, mut waves, mut n) = (0u32, 0f64, 0u32);
                for &p in bot::PROFILES.iter() {
                    for seed in 1..=20u64 {
                        let mut st = common::setup(seed, size, level, hard);
                        st.seats = seats;
                        let r = bot::run_with(&st, p);
                        won += u32::from(r.won);
                        waves += f64::from(r.cleared);
                        n += 1;
                    }
                }
                line += &format!(" · {name}: {:.0}% / {:.1}", f64::from(won) * 100.0 / f64::from(n), waves / f64::from(n));
            }
            println!("{line}");
        }
    }
}

/// Подбор чисел `coop`: решётка значений на трёх местах (и двух), победы бота. `--ignored --nocapture`.
#[test]
#[ignore]
fn coop_tune() {
    let grid: Vec<(i32, i32, i32)> = vec![(0, 100, 0)];
    for seats in [3u8, 2] {
        for &(count, hp, work) in &grid {
            let mut line = format!("{seats} места, count {count} hp {hp} work {work}:");
            for hard in [false, true] {
                let (mut won, mut waves, mut n) = (0u32, 0f64, 0u32);
                for &p in bot::PROFILES.iter() {
                    for seed in 1..=12u64 {
                        let mut st = common::setup(seed, usize::from(seats), 3, hard);
                        st.seats = seats;
                        let key = if seats == 3 { "trio" } else { "pair" };
                        assert!(st.balance.set(&format!("coop.count{}", if seats == 3 { "Trio" } else { "Pair" }), count));
                        assert!(st.balance.set(&format!("coop.hp{}", if seats == 3 { "Trio" } else { "Pair" }), hp));
                        assert!(st.balance.set(&format!("coop.work{}", if seats == 3 { "Trio" } else { "Pair" }), work));
                        let _ = key;
                        let r = bot::run_with(&st, p);
                        won += u32::from(r.won);
                        waves += f64::from(r.cleared);
                        n += 1;
                    }
                }
                line += &format!(" {}: {:.0}% / {:.1} |", if hard { "хард" } else { "спокойный" }, f64::from(won) * 100.0 / f64::from(n), waves / f64::from(n));
            }
            println!("{line}");
        }
    }
}

// ── Находки код-ревью ───────────────────────────────────────────────────

/// Числа комнаты берутся лучшие из мест, числа удара — владельца карты.
#[test]
fn room_numbers_are_the_best_and_blows_use_the_owner() {
    let mut g = Game::new(&setup(31, 3, false));
    g.s.players[1].mods.beam_slow = 3;
    g.s.players[2].mods.cat_slow = 40;
    g.s.players[0].mods.beam_slow = 1;
    let room = coop::room_mods(&g.s);
    assert_eq!((room.beam_slow, room.cat_slow), (3, 40));
    let m0 = coop::owner_mods(&g.s.mods, &g.s.players, g.s.seat, 0);
    let m1 = coop::owner_mods(&g.s.mods, &g.s.players, g.s.seat, 1);
    assert_eq!((m0.beam_slow, m1.beam_slow), (1, 3));
    // Внутри `with_seat` экономика места лежит в полях, а не в записи: числа те же.
    coop::with_seat(&mut g.s, 1, |s| {
        assert_eq!(coop::owner_mods(&s.mods, &s.players, s.seat, 1).beam_slow, 3);
        assert_eq!(coop::owner_mods(&s.mods, &s.players, s.seat, 0).beam_slow, 1);
        assert_eq!(coop::room_mods(s).beam_slow, 3);
    });
}

/// Автоудар по площади берёт радиус владельца управляемой карты.
#[test]
fn auto_area_uses_the_controlled_cards_own_radius() {
    let mut g = Game::new(&setup(32, 2, false));
    g.begin();
    g.s.pests.clear();
    g.s.spawns.clear();
    let f = (g.s.squad[1].x, g.s.squad[1].y);
    let area = g.s.balance.abilities.area_radius;
    let mut pest = None;
    for _ in 0..30 * 20 {
        g.s = step_coop(g.s.clone(), &[Input::default(); 2]).0;
        if let Some(p) = g.s.pests.first().cloned() {
            pest = Some(p);
            break;
        }
    }
    let mut p = pest.expect("вредитель не вышел");
    (p.x, p.y) = (f.0 + area + 500, f.1);
    g.s.pests = vec![p.clone()];
    for fighter in &mut g.s.squad {
        fighter.ready = [0; 3];
    }
    let area_bit = |s: &State| {
        let k = s.squad[1].actions.iter().position(|a| *a == Action::Area).expect("у карты нет площади");
        [PRESS_ACT1, PRESS_ACT2, PRESS_ACT3][k]
    };
    let mut s = g.s.clone();
    s.control = 1;
    assert_eq!(auto_presses(&s, p.x, p.y) & area_bit(&s), 0, "площадь сработала без прибавки радиуса");
    s.players[1].mods.area_extra = 1000;
    s.control = 1;
    assert_ne!(auto_presses(&s, p.x, p.y) & area_bit(&s), 0, "прибавка радиуса места не учтена");
    s.control = 0;
    assert_eq!(s.players[0].mods.area_extra, 0);
}

/// Предметов героя и помощников на двоих и троих в «Магазине» нет; на одном месте и в одиночной — есть.
#[test]
fn crowded_shops_have_no_hero_or_helper_items() {
    use defence_core::shop::Item;
    let banned = |i: &Item| matches!(i, Item::HeroSpeed | Item::HeroHealth | Item::HelperReach | Item::HelperArmor);
    let mut seen_solo = false;
    for seed in 1..=40u64 {
        for seats in [2u8, 3] {
            let mut st = setup(seed, seats, false);
            for k in ["coop.countPair", "coop.countTrio", "coop.hpPair", "coop.hpTrio"] {
                st.balance.set(k, 100);
            }
            let mut g = Game::new(&st);
            g.begin();
            let mut x = seed;
            g.fight(&mut x, 30 * 120);
            if g.s.phase != Phase::Ready {
                continue;
            }
            for e in &g.s.players {
                assert!(!e.shop.iter().any(banned), "в «Магазине» совместной партии предмет героя или помощника: {:?}", e.shop);
            }
        }
        let mut solo = Game::new(&setup(seed, 0, false));
        solo.begin();
        let mut x = seed;
        solo.fight(&mut x, 30 * 120);
        seen_solo |= solo.s.shop.iter().any(banned);
    }
    assert!(seen_solo, "в одиночной партии предметы героя пропали: фильтр задел и её");
}

/// Предложение награды после волны считается после прибавки к выбору земель, как у одиночной партии.
#[test]
fn rewards_see_the_land_picks_of_the_finished_wave() {
    for seed in [3u64, 8, 15, 21, 34] {
        let mut games = [Game::new(&setup(seed, 0, false)), Game::new(&setup(seed, 1, false))];
        for g in &mut games {
            g.s.land_picks = g.s.balance.lands.picks_max.clamp(0, 255) as u8 - 1;
            g.between();
            g.begin();
            let mut x = seed;
            g.fight(&mut x, 30 * 120);
        }
        if games[0].s.phase != Phase::Ready {
            continue;
        }
        assert_eq!(games[0].s.offer, games[1].s.players[0].offer, "награды разошлись, зерно {seed}");
        assert_eq!(games[0].s.land_picks, games[1].s.land_picks);
    }
}

// ── Протокол боя по местам ──────────────────────────────────────────────

/// Партии бота на 2 и 3 места с протоколом проходят проверку без находок, и проверка не пустая.
#[test]
fn coop_games_pass_the_audit() {
    use defence_core::{audit, protocol};
    let mut sum: std::collections::BTreeMap<String, u32> = Default::default();
    let mut bad = Vec::new();
    for seats in [2u8, 3] {
        for seed in 1..=6u64 {
            for hard in [false, true] {
                let mut st = common::setup(seed, usize::from(seats), 3, hard);
                st.seats = seats;
                for k in ["coop.countPair", "coop.countTrio", "coop.hpPair", "coop.hpTrio"] {
                    st.balance.set(k, 100);
                }
                let (_, recs) = protocol::play_bot(&st, bot::Profile::Rotate);
                let rep = audit::audit(&recs);
                for (k, n) in &rep.checked {
                    *sum.entry(k.clone()).or_default() += n;
                }
                for f in rep.findings.iter().take(3) {
                    bad.push(format!("{seats} места, зерно {seed}, хард {hard}: [{:?}] {} w{} t{}: {}", f.sev, f.code, f.wave, f.tick, f.msg));
                }
            }
        }
    }
    println!("проверено: {sum:?}");
    assert!(bad.is_empty(), "находки:\n{}", bad.join("\n"));
    for k in ["calc", "hit", "hp.chain", "buy", "dust.cmd", "dust.flow"] {
        assert!(sum.get(k).copied().unwrap_or(0) > 20, "проверка «{k}» почти не работала: {:?}", sum.get(k));
    }
}

/// Подбор харда: множитель здоровья в харде на двоих и троих при фиксированных групповых числах.
#[test]
#[ignore]
fn coop_tune_hard() {
    for (seats, count, hp, work) in [(3u8, 200, 225, 120), (2, 150, 175, 110)] {
        for hard_hp in [100, 125, 150, 175, 200] {
            let (mut won, mut waves, mut n) = (0u32, 0f64, 0u32);
            for &p in bot::PROFILES.iter() {
                for seed in 1..=12u64 {
                    let mut st = common::setup(seed, usize::from(seats), 3, true);
                    st.seats = seats;
                    let w = if seats == 3 { "Trio" } else { "Pair" };
                    assert!(st.balance.set(&format!("coop.count{w}"), count));
                    assert!(st.balance.set(&format!("coop.hp{w}"), hp));
                    assert!(st.balance.set(&format!("coop.work{w}"), work));
                    assert!(st.balance.set(&format!("coop.hardHp{w}"), hard_hp));
                    let r = bot::run_with(&st, p);
                    won += u32::from(r.won);
                    waves += f64::from(r.cleared);
                    n += 1;
                }
            }
            println!("{seats} места хард ×{hard_hp}%: побед {:.0}%, волн {:.1}", f64::from(won) * 100.0 / f64::from(n), waves / f64::from(n));
        }
    }
}
