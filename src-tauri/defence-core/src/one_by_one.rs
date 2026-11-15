//! Проверка по одному: каждое из 50 улучшений проверяется опытом «с ним» и
//! «без него» на одной и той же сцене.
//!
//! Сцена: карта с нужной способностью, вредители в ряд с большим здоровьем
//! (они стоят: ход вредителей не вызывается), раненые союзники. Способность
//! применяется один раз, затем выстрелы летят 40 шагов. Из событий и состояния
//! собираются числа ([`Obs`]); сравнение двух опытов говорит, изменилось ли
//! именно то, что обещает улучшение, и в ту ли сторону. Для процентных
//! улучшений проверяется и величина по числам каталога (`upgrades::per_rank`).
//!
//! Это не повторяет движок: ожидаемое берётся из описания улучшения (что оно
//! меняет и на сколько), а наблюдаемое — из событий и состояния после применения.

use serde::{Deserialize, Serialize};

use crate::audit;
use crate::balance::Balance;
use crate::protocol;
use crate::shop;
use crate::card::CardStats;
use crate::trace::Src;
use crate::upgrades::{self, Up};
use crate::*;

/// Сцена и числа, снятые с неё.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Obs {
    /// Сумма урона вредителям до брони (по записям расчёта).
    pub dmg_base: i64,
    /// Наибольший базовый урон одного попадания.
    pub max_base: i64,
    /// Сколько попаданий по вредителям всего.
    pub hits: i64,
    /// Сколько разных вредителей задето выстрелом (пробитие).
    pub pierced: i64,
    /// Выстрелов создано способностью.
    pub shots: i64,
    /// Дальность первого выстрела, шагов.
    pub shot_life: i64,
    /// Замедление, которое несёт первый выстрел.
    pub shot_slow: i64,
    /// Откат способности, % от обычного (меньше — быстрее).
    pub cut: i64,
    /// Вредителей замедлено.
    pub slow_targets: i64,
    /// Самое долгое замедление, шагов.
    pub slow_max: i64,
    /// Самое глубокое замедление.
    pub deep: i64,
    /// Насколько дальше от карты задет самый дальний вредитель.
    pub reach_far: i64,
    /// Отброшено: сумма сил отбрасывания вдоль ряда.
    pub push: i64,
    /// Притянуто: на сколько вредители сдвинулись к центру.
    pub pull: i64,
    /// Вылечено здоровья у карт.
    pub heal_total: i64,
    /// Сколько карт вылечено.
    pub heal_targets: i64,
    /// Вылечено работе.
    pub work_heal: i64,
    /// Сумма щитов у карт после применения.
    pub shield: i64,
    pub shield_steps: i64,
    pub shield_targets: i64,
    /// На сколько сместилась карта.
    pub dash_dist: i64,
    /// Урон вредителю, который ударил щит с отражением.
    pub reflected: i64,
    /// Урон карты в способности до улучшений способности (удар × сила клавиши).
    pub act_hit: i64,
    /// Доля урона рывка от удара, %.
    pub dash_pct: i64,
    /// Вылечено щитом от удара по нему.
    pub shield_heal: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Dir {
    Up,
    Down,
}

/// Что должно измениться от улучшения.
#[derive(Clone, Copy, Debug)]
struct Exp {
    what: &'static str,
    dir: Dir,
    /// Величина по каталогу: `true` — проверить, что число выросло ровно на процент.
    percent: bool,
    /// Число с улучшением не меньше этого (охват: сколько карт или вредителей достало).
    at_least: i64,
}

const fn up(what: &'static str) -> Exp {
    Exp { what, dir: Dir::Up, percent: false, at_least: 0 }
}
const fn pct(what: &'static str) -> Exp {
    Exp { what, dir: Dir::Up, percent: true, at_least: 0 }
}
const fn down(what: &'static str) -> Exp {
    Exp { what, dir: Dir::Down, percent: false, at_least: 0 }
}
const fn reach(what: &'static str, n: i64) -> Exp {
    Exp { what, dir: Dir::Up, percent: false, at_least: n }
}

/// Что меняет каждое улучшение. Таблица написана по описанию улучшений для
/// игрока (ключи `defenceUp3…Text`), а не по коду `act`.
fn expectations(u: Up) -> Vec<Exp> {
    match u {
        Up::ShotPierce => vec![up("pierced")],
        Up::ShotRange => vec![pct("shot_life"), up("max_base")],
        Up::ShotStrong => vec![pct("max_base")],
        Up::ShotQuick => vec![down("cut")],
        Up::ShotVolley => vec![up("shots"), up("dmg_base")],
        Up::SlowingShot => vec![up("shot_slow"), up("slow_targets")],
        Up::AreaWide => vec![up("reach_far"), up("hits")],
        Up::AreaKnock => vec![up("push")],
        Up::AreaStrong => vec![pct("max_base")],
        Up::AreaQuick => vec![down("cut")],
        Up::AreaPull => vec![up("pull")],
        Up::AreaFar => vec![up("reach_far")],
        Up::StickyWave => vec![up("slow_max")],
        Up::DashLong => vec![up("dash_dist")],
        Up::DashTwice => vec![up("dmg_base"), up("hits")],
        Up::DashStrong => vec![pct("max_base")],
        Up::DashQuick => vec![down("cut")],
        Up::DashWide => vec![up("hits")],
        Up::DashShield => vec![reach("shield_targets", 3), up("shield")],
        Up::DashSweep => vec![up("hits")],
        Up::DashHeals => vec![up("heal_total"), reach("heal_targets", 3)],
        Up::StickyTrail => vec![up("slow_max")],
        Up::SlowWide => vec![up("slow_targets")],
        Up::SlowLong => vec![up("slow_max")],
        Up::SlowQuick => vec![down("cut")],
        Up::SlowHit => vec![up("dmg_base"), up("hits")],
        Up::SlowDeep => vec![up("deep")],
        Up::ShieldStrong => vec![pct("shield")],
        Up::ShieldWide => vec![up("shield_targets")],
        Up::ShieldLong => vec![up("shield_steps")],
        Up::ShieldQuick => vec![down("cut")],
        Up::ShieldReflect => vec![up("reflected")],
        Up::ShieldHeals => vec![up("shield_heal")],
        Up::ShieldKnock => vec![up("push")],
        Up::ThrowWide => vec![up("hits")],
        Up::ThrowStrong => vec![pct("max_base")],
        Up::ThrowSlow => vec![up("slow_max")],
        Up::ThrowFar => vec![up("reach_far")],
        Up::ThrowQuick => vec![down("cut")],
        Up::HealStrong => vec![pct("heal_total")],
        Up::HealWide => vec![up("heal_targets")],
        Up::HealLow => vec![pct("heal_total")],
        Up::HealWork => vec![up("work_heal")],
        Up::HealQuick => vec![down("cut")],
        // Общие меняют числа карты и работы: проверяются отдельно (`general`).
        Up::Hit | Up::Health | Up::Armor | Up::Reach | Up::Speed | Up::Stand => vec![],
    }
}

fn get(o: &Obs, what: &str) -> i64 {
    match what {
        "dmg_base" => o.dmg_base,
        "max_base" => o.max_base,
        "hits" => o.hits,
        "pierced" => o.pierced,
        "shots" => o.shots,
        "shot_life" => o.shot_life,
        "shot_slow" => o.shot_slow,
        "cut" => o.cut,
        "slow_targets" => o.slow_targets,
        "slow_max" => o.slow_max,
        "deep" => o.deep,
        "reach_far" => o.reach_far,
        "push" => o.push,
        "pull" => o.pull,
        "heal_total" => o.heal_total,
        "heal_targets" => o.heal_targets,
        "work_heal" => o.work_heal,
        "shield" => o.shield,
        "shield_steps" => o.shield_steps,
        "shield_targets" => o.shield_targets,
        "dash_dist" => o.dash_dist,
        "reflected" => o.reflected,
        "shield_heal" => o.shield_heal,
        "act_hit" => o.act_hit,
        "dash_pct" => o.dash_pct,
        _ => 0,
    }
}

fn melee() -> CardStats {
    CardStats { power: 5, health: 6, armor: 0, ward: 1, reach: 1, step: 2, verbs: vec![], race: String::new() }
}

fn ranged(verb: &str) -> CardStats {
    CardStats { power: 5, health: 6, armor: 0, ward: 1, reach: 2, step: 2, verbs: if verb.is_empty() { vec![] } else { vec![verb.to_string()] }, race: String::new() }
}

/// Карта, у которой способность стоит на клавише.
fn card_for(a: Action) -> CardStats {
    match a {
        Action::Shot => ranged(""),
        Action::Dash | Action::Area | Action::Throw => melee(),
        Action::Heal => ranged("heal"),
        Action::Shield => ranged("shield"),
        Action::Slow => ranged("slow"),
    }
}

fn pest(id: u32, x: i32, y: i32, hp: i32) -> Pest {
    Pest {
        id,
        kind: PestKind::Mouse,
        x,
        y,
        hp,
        max_hp: hp,
        cooldown: 0,
        target: Target::Work,
        slow_left: 0,
        deep: 0,
        wx: x,
        wy: y,
        blocked: 0,
        drip: 0,
        life: 0,
        speed: 100,
        windup: 0,
        variant: 0,
        loot: 0,
        kx: 0,
        ky: 0,
    }
}

/// Сцена с картой нужной способности и улучшениями `ups`.
fn scene(a: Action, ups: &[Up], bal: &Balance) -> (State, usize) {
    let setup = Setup {
        seed: 7,
        work: WorkSpec { health: 100, armor: 0, material: Material::Wood },
        squad: vec![
            Member { stats: card_for(a), level: 5, ..Default::default() },
            Member { stats: melee(), level: 5, ..Default::default() },
            Member { stats: melee(), level: 5, ..Default::default() },
        ],
        trace: true,
        balance: bal.clone(),
        ..Default::default()
    };
    let mut s = new_game(&setup);
    s.phase = Phase::Fighting;
    s.tick = 100;
    s.spawns.clear();
    let (m, q, bal) = (s.mods.clone(), s.quick, s.balance.clone());
    s.squad[0].ups = ups.to_vec();
    refit(&mut s.squad[0], &m, q, &bal);
    for &u in ups {
        // Здоровье и броня работы меняют работу, а не карту.
        if matches!(u, Up::Health | Up::Armor) {
            work_up(&mut s, u, 1);
        }
    }
    let k = s.squad[0].actions.iter().position(|&x| x == a).expect("у карты есть способность");
    (s, k)
}

/// Сколько вредителей в ряду и с какого номера они идут.
const LINE: i32 = 28;
const LINE_ID: u32 = 1000;

/// Ряд вредителей справа от карты: каждые 500, до 14 000.
fn line(s: &mut State) {
    let (fx, fy) = (s.squad[0].x, s.squad[0].y);
    for i in 0..LINE {
        let id = LINE_ID + i as u32;
        s.pests.push(pest(id, fx + 500 + 500 * i, fy, 100_000));
    }
    s.next_id = 2000;
}

/// Применить способность на сцене и снять числа.
pub fn observe(a: Action, ups: &[Up], bal: &Balance) -> Obs {
    let (mut s, k) = scene(a, ups, bal);
    let mut o = Obs::default();
    // Карта у левой стены: справа от неё есть куда бросать и стрелять.
    s.squad[0].x = 1000;
    let (fx, fy) = (s.squad[0].x, s.squad[0].y);
    // Союзники ранены: лечение и щит видны.
    // Здоровье у всех минимальное: лечение не упирается в предел, а «ранены тяжело» верно для всех.
    for f in &mut s.squad {
        f.hp = 1;
    }
    s.work.hp = s.work.max_hp / 2;
    let ab = shooter_abilities(&s, 0);
    // Союзники стоят у границ предполагаемых радиусов: широкий радиус их достаёт.
    let near = match a {
        Action::Heal => ab.heal_radius,
        Action::Shield => ab.shield_radius,
        _ => 1500,
    };
    s.squad[1].x = fx + near * 9 / 10;
    s.squad[1].y = fy;
    s.squad[2].x = fx + near * 12 / 10;
    s.squad[2].y = fy;
    if a == Action::Dash {
        // Союзники у места приземления: щит и лечение рывка достают их.
        s.squad[1].x = fx + 2500;
        s.squad[2].x = fx + 3500;
        s.squad[1].y = fy;
        s.squad[2].y = fy;
    }
    line(&mut s);
    let before: Vec<(i32, i32)> = s.pests.iter().map(|p| (p.x, p.y)).collect();
    s.squad[0].ready = [0; 3];
    let aim = (fx + 14_000, fy);
    let mut ev = Vec::new();
    let (hp0, work0) = (s.squad.iter().map(|f| f.hp).collect::<Vec<_>>(), s.work.hp);
    act(&mut s, 0, k, aim.0, aim.1, &mut ev);
    o.act_hit = i64::from(s.squad[0].hit * s.squad[0].power[k] / 100);
    o.dash_pct = i64::from(ab.dash_damage);
    o.shots = s.shots.len() as i64;
    if let Some(sh) = s.shots.first() {
        o.shot_life = i64::from(sh.span.max(sh.left));
        o.shot_slow = i64::from(sh.slow);
    }
    o.cut = i64::from(s.squad[0].cut[k]);
    o.dash_dist = i64::from((s.squad[0].x - fx).abs() + (s.squad[0].y - fy).abs());
    o.shield = s.squad.iter().map(|f| i64::from(f.shield)).sum();
    o.shield_steps = s.squad.iter().map(|f| i64::from(f.shield_left)).max().unwrap_or(0);
    o.shield_targets = s.squad.iter().filter(|f| f.shield > 0).count() as i64;
    for _ in 0..80 {
        move_shots(&mut s, &mut ev);
    }
    // Щит с отражением: по карте бьёт вредитель, стоящий рядом.
    if a == Action::Shield {
        let (px, py) = (s.squad[0].x + 400, s.squad[0].y);
        s.pests.push(pest(900, px, py, 100_000));
        let j = s.pests.len() - 1;
        let mut ev2 = Vec::new();
        strike(&mut s, j, Target::Fighter(0), &mut ev2);
        for e in &ev2 {
            match e {
                Event::Calc(c) if c.src == Some(Src::Reflect) => o.reflected += i64::from(c.dealt),
                Event::Healed { slot: 0, amount } => o.shield_heal += i64::from(*amount),
                _ => {}
            }
        }
    }
    let mut seen: Vec<u32> = Vec::new();
    for e in &ev {
        match e {
            Event::Calc(c) if matches!(c.to, Who::Pest(_)) && c.kind == trace::CalcKind::Damage => {
                o.dmg_base += i64::from(c.base);
                o.max_base = o.max_base.max(i64::from(c.base));
                o.hits += 1;
                if let (Who::Pest(id), Some(Src::Shot(_))) = (c.to, c.src)
                    && !seen.contains(&id)
                {
                    seen.push(id);
                }
            }
            Event::Calc(c) if c.kind == trace::CalcKind::Heal && c.to == Who::Work => o.work_heal += i64::from(c.dealt),
            Event::Healed { amount, .. } => {
                o.heal_total += i64::from(*amount);
                o.heal_targets += 1;
            }
            _ => {}
        }
    }
    o.pierced = seen.len() as i64;
    // Работа лечится и событием-разбором; у карт — по разнице здоровья, если событий нет.
    if o.heal_total == 0 {
        let gained: i64 = s.squad.iter().zip(&hp0).map(|(f, h)| i64::from((f.hp - h).max(0))).sum();
        o.heal_total = gained;
    }
    if o.work_heal == 0 {
        o.work_heal = i64::from((s.work.hp - work0).max(0));
    }
    for (p, (bx, by)) in s.pests.iter().zip(before.iter()) {
        if p.id < LINE_ID || p.id >= LINE_ID + LINE as u32 {
            continue;
        }
        let hurt = p.hp < p.max_hp;
        if hurt || p.kx != 0 || p.ky != 0 || p.x != *bx || p.y != *by {
            o.reach_far = o.reach_far.max(i64::from((bx - fx).abs()));
        }
        if p.slow_left > 0 {
            o.slow_targets += 1;
            o.slow_max = o.slow_max.max(i64::from(p.slow_left));
            o.deep = o.deep.max(i64::from(p.deep));
        }
        o.push += i64::from(p.kx);
        o.pull += i64::from((bx - p.x).max(0));
    }
    // Дальность попадания считается только по задетым: рядом с картой незадетых нет.
    let _ = (fy, aim);
    o
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Probe {
    pub up: Up,
    pub rank: u8,
    pub ok: bool,
    pub note: String,
}

/// Общие улучшения: числа карты или работы меняются на столько, сколько в каталоге.
fn general(u: Up, rank: u8, bal: &Balance) -> (bool, String) {
    let g = bal.clone().clamped().for_play(false).upgrades;
    let (step, _) = upgrades::per_rank(u, &g);
    let ups: Vec<Up> = vec![u; rank as usize];
    let (a, _) = scene(Action::Dash, &[], bal);
    let (b, _) = scene(Action::Dash, &ups, bal);
    let r = i32::from(rank);
    let (fa, fb) = (&a.squad[0], &b.squad[0]);
    let (got, want, what) = match u {
        Up::Hit => (fb.hit - fa.hit, step * r, "урон"),
        Up::Reach => (fb.radius - fa.radius, step * r, "радиус"),
        Up::Speed => (fb.speed - fa.speed, step * r, "скорость"),
        Up::Stand => (fb.guard - fa.guard, step * r, "стойка"),
        Up::Health => (b.work.max_hp - a.work.max_hp, a.work_base.max(1) * step / 100 * r, "здоровье работы"),
        Up::Armor => (b.work.armor - a.work.armor, step * r, "броня работы"),
        _ => return (false, "не общее улучшение".into()),
    };
    // Урон карты ещё умножается на бонус за состав: допуск в одно округление.
    let tol = i32::from(u == Up::Hit);
    let ok = (got - want).abs() <= tol && got != 0;
    (ok, format!("{what}: {} → {} (+{got}), каталог обещает +{want}", match u { Up::Hit => fa.hit, Up::Reach => fa.radius, Up::Speed => fa.speed, Up::Stand => fa.guard, Up::Health => a.work.max_hp, _ => a.work.armor }, match u { Up::Hit => fb.hit, Up::Reach => fb.radius, Up::Speed => fb.speed, Up::Stand => fb.guard, Up::Health => b.work.max_hp, _ => b.work.armor }))
}

/// Проверить улучшение `u` на ранге `rank`.
/// Проверить улучшение `u` на ранге `rank` при числах `bal`.
pub fn probe(u: Up, rank: u8, bal: &Balance) -> Probe {
    let mk = |ok: bool, note: String| Probe { up: u, rank, ok, note };
    if expectations(u).is_empty() {
        let (ok, note) = general(u, rank, bal);
        return mk(ok, note);
    }
    let a = upgrades::ability(u).unwrap_or(Action::Shot);
    let base = observe(a, &[], bal);
    let with = observe(a, &vec![u; rank as usize], bal);
    let g = bal.clone().clamped().for_play(false).upgrades;
    let (step, _) = upgrades::per_rank(u, &g);
    let mut notes = Vec::new();
    let mut ok = true;
    for e in expectations(u) {
        let (x, y) = (get(&base, e.what), get(&with, e.what));
        let moved = match e.dir {
            Dir::Up => y > x,
            Dir::Down => y < x,
        };
        let mut line = format!("{}: {x} → {y}", e.what);
        if y < e.at_least {
            ok = false;
            line.push_str(&format!(" — охват меньше {}", e.at_least));
        } else if !moved {
            ok = false;
            line.push_str(" — не изменилось, как обещано");
        } else if e.what == "cut" {
            // Откат короче ровно на число каталога за ранг.
            let want = i64::from(step) * i64::from(rank);
            if x - y != want {
                ok = false;
                line.push_str(&format!(" — каталог обещает −{want}"));
            }
        } else if e.percent {
            let want = x * (100 + i64::from(step) * i64::from(rank)) / 100;
            // Допуск: два округления целых шагов (рывок считает урон в два приёма).
            // Допуск: округление у каждой из задетых карт и два приёма у рывка.
            if (y - want).abs() > 4 {
                ok = false;
                line.push_str(&format!(" — каталог обещает {want}"));
            }
        }
        notes.push(line);
    }
    // Величина урона и лечения по числам каталога там, где ответ однозначен.
    let r = i64::from(rank);
    let (ph, dh) = (
        |o: &Obs| if o.hits > 0 { o.dmg_base / o.hits } else { 0 },
        with.hits - base.hits,
    );
    let mut magnitude = |name: &str, got: i64, want: i64, tol: i64| {
        if (got - want).abs() > tol {
            ok = false;
            notes.push(format!("{name}: {got}, каталог обещает {want}"));
        }
    };
    match u {
        // Каждое попадание «Удара по замедлению» бьёт на долю урона карты за ранг.
        Up::SlowHit => magnitude("урон одного попадания", ph(&with), with.act_hit * r * i64::from(step) / 100, 1),
        // Добавочные попадания рывка бьют долей обычного урона рывка.
        Up::DashTwice if dh > 0 => {
            let part = with.act_hit * with.dash_pct / 100 * (i64::from(step) * r).min(300) / 100;
            magnitude("урон добавочного попадания", (with.dmg_base - base.dmg_base) / dh, part, 2);
        }
        Up::DashSweep if dh > 0 => {
            let part = with.act_hit * with.dash_pct / 100 * r * i64::from(step) / 100;
            magnitude("урон добавочного попадания", (with.dmg_base - base.dmg_base) / dh, part, 2);
        }
        // Работа получает долю того, что вылечили у карт.
        Up::HealWork => magnitude("лечение работы", with.work_heal, with.heal_total * r * i64::from(step) / 100, 1),
        _ => {}
    }
    mk(ok, notes.join("; "))
}

/// Все улучшения на рангах 1 и на пределе, при числах по умолчанию.
pub fn probe_all() -> Vec<Probe> {
    probe_all_with(&Balance::default())
}

/// То же при числах `bal` (например, сохранённых в админке): так видно, что правка
/// чисел не сделала улучшение мёртвым.
pub fn probe_all_with(bal: &Balance) -> Vec<Probe> {
    let base = bal.upgrades.rank_max.clamp(1, 255) as u8;
    let mut out = Vec::new();
    for &u in &upgrades::ALL {
        out.push(probe(u, 1, bal));
        let top = upgrades::max_rank(u, base);
        if top > 1 {
            out.push(probe(u, top, bal));
        }
    }
    out
}

// ── Предметы, награды, усиления ─────────────────────────────────────────

/// Итог проверки одного предмета, награды или усиления.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Check {
    pub name: String,
    pub ok: bool,
    pub note: String,
}

fn game(bal: &Balance) -> State {
    let setup = Setup {
        seed: 11,
        work: WorkSpec { health: 100, armor: 1, material: Material::Wood },
        squad: vec![
            Member { stats: ranged("heal"), level: 3, ..Default::default() },
            Member { stats: melee(), level: 3, ..Default::default() },
            Member { stats: ranged("shield"), level: 3, ..Default::default() },
        ],
        unlocked_items: shop::ALL.to_vec(),
        unlocked_lands: vec![ground::LandKind::Mousetrap, ground::LandKind::Rug],
        trace: true,
        balance: bal.clone(),
        ..Default::default()
    };
    new_game(&setup)
}

/// Команда на одном состоянии, записанная и проверенная.
fn run_command(s: State, cmd: Command, what: &str) -> Check {
    let mut rec = protocol::Recorder::new();
    rec.start(&s);
    let res = command(s.clone(), &cmd);
    match &res {
        Ok((after, ev)) => rec.command(&s, &cmd, Ok((after, ev))),
        Err(why) => rec.command(&s, &cmd, Err(why)),
    }
    let report = audit::audit(&rec.recs);
    let mut notes: Vec<String> = report.findings.iter().map(|f| format!("{}: {}", f.code, f.msg)).collect();
    if let Err(why) = res {
        notes.push(format!("команда отклонена: {why}"));
    }
    let checked = report.count(what);
    if checked == 0 {
        notes.push(format!("проверка «{what}» не сработала"));
    }
    Check { name: String::new(), ok: notes.is_empty(), note: notes.join("; ") }
}

/// Каждый предмет «Магазина»: куплен, числа сдвинулись на обещанное.
pub fn probe_items() -> Vec<Check> {
    probe_items_with(&Balance::default())
}

pub fn probe_items_with(bal: &Balance) -> Vec<Check> {
    shop::ALL
        .iter()
        .map(|&item| {
            let mut s = game(bal);
            s.dust = 1000;
            s.shop = vec![item];
            let mut c = run_command(s, Command::Buy { index: 0 }, "buy.effect");
            c.name = format!("{item:?}");
            c
        })
        .collect()
}

/// Каждая награда после волны.
pub fn probe_rewards() -> Vec<Check> {
    probe_rewards_with(&Balance::default())
}

pub fn probe_rewards_with(bal: &Balance) -> Vec<Check> {
    let all = [
        Reward::Repair,
        Reward::Damage,
        Reward::Armor,
        Reward::Health,
        Reward::Quicker,
        Reward::Reach,
        Reward::Speed,
        Reward::Mending,
        Reward::Insight,
        Reward::LandPick,
        Reward::WorkArmor,
        Reward::WorkShield,
    ];
    all.iter()
        .map(|&reward| {
            let mut s = game(bal);
            s.offer = vec![reward];
            // Ранены и работа, и карты: починка и лечение видны. Земель нет: «Земля» прибавляет.
            s.work.hp = s.work.max_hp / 2;
            for f in &mut s.squad {
                f.hp = 1;
            }
            s.land_picks = 0;
            let mut c = run_command(s, Command::Reward { index: 0 }, "reward.effect");
            c.name = format!("{reward:?}");
            c
        })
        .collect()
}

/// Каждое усиление на волну: берётся в бою, числа сдвигаются сразу.
pub fn probe_boosts() -> Vec<Check> {
    probe_boosts_with(&Balance::default())
}

pub fn probe_boosts_with(bal: &Balance) -> Vec<Check> {
    Boost::ALL
        .iter()
        .map(|&boost| {
            let mut s0 = game(bal);
            // Карты ранены ещё до записи: «Лечение» видно, а снимок и записи сходятся.
            for f in &mut s0.squad {
                f.hp = (f.max_hp / 2).max(1);
            }
            let mut rec = protocol::Recorder::new();
            rec.start(&s0);
            let (mut s, ev) = begin_wave(s0);
            rec.wave_begin(&s, &ev);
            // Предложение стоит; игрок нажимает «первое».
            let others: Vec<Boost> = Boost::ALL.iter().copied().filter(|&b| b != boost).take(2).collect();
            s.boost_offer = vec![boost, others[0], others[1]];
            let input = Input { pressed: PRESS_BOOST[0], aim_x: s.room.cx(), aim_y: s.room.cy(), ..Input::default() };
            let (next, ev) = step(s, &input);
            rec.step(&input, &next, &ev);
            let mut s = next;
            for _ in 0..SNAPSHOT_STEPS {
                let (next, ev) = step(s, &Input::default());
                rec.step(&Input::default(), &next, &ev);
                s = next;
            }
            let report = audit::audit(&rec.recs);
            let mut notes: Vec<String> = report.findings.iter().map(|f| format!("{}: {}", f.code, f.msg)).collect();
            // «Лечение» проверяет разбор лечения, остальные — числа карт после усиления.
            let (needed, name) = if boost == Boost::Mending { ("calc.mending", "разбор лечения") } else { ("boost.effect", "числа после усиления") };
            if report.count(needed) == 0 {
                notes.push(format!("проверка «{name}» не сработала"));
            }
            let taken = rec.recs.iter().any(|r| matches!(&r.body, protocol::Body::Ev(Event::BoostTaken { boost: b }) if *b == boost));
            if !taken {
                notes.push("усиление не взялось".to_string());
            }
            Check { name: format!("{boost:?}"), ok: notes.is_empty(), note: notes.join("; ") }
        })
        .collect()
}

/// Шагов после взятия усиления: хватает на один снимок секунды.
const SNAPSHOT_STEPS: u32 = 35;

/// Что оружие даёт на сцене: сколько раз выстрелило, сколько урона нанесло, скольких задело.
struct WeaponObs {
    fired: i64,
    damage: i64,
    victims: usize,
    /// Вредителей замедлено к концу.
    slowed: usize,
    /// Самое глубокое замедление.
    deep: u8,
    /// На сколько вредители в сумме приблизились к карте.
    pulled: i64,
}

/// Герой с одним купленным оружием против ряда стоящих вредителей, 150 шагов.
fn observe_weapon(kind: weapons::WeaponKind, level: u8, bal: &Balance) -> WeaponObs {
    let mut bal = bal.clone();
    bal.weapons.on = 1;
    let (mut s, _) = scene(Action::Shot, &[], &bal);
    s.tick = 0;
    // Помощники не бьют: считается только оружие героя.
    for f in s.squad.iter_mut().skip(1) {
        f.fallen = true;
    }
    s.pests.clear();
    s.boss_called = true;
    line(&mut s);
    let full = weapons::full_charges(&s, kind);
    s.squad[0].weapons.push(weapons::Held { kind, level, charges: full, full, bought: true, wait: 0, heat: 0, aim: 0, paid: 0, lent: 0 });
    let mut obs = WeaponObs { fired: 0, damage: 0, victims: 0, slowed: 0, deep: 0, pulled: 0 };
    let mut hit = std::collections::BTreeSet::new();
    let (fx, fy) = (s.squad[0].x, s.squad[0].y);
    let away = |s: &State| s.pests.iter().map(|p| i64::from(dist(p.x, p.y, fx, fy))).sum::<i64>();
    let before = away(&s);
    for _ in 0..150 {
        let (ax, ay) = s.pests.first().map_or((s.room.cx(), s.room.cy()), |p| (p.x, p.y));
        let (next, ev) = step(s, &Input { aim_x: ax, aim_y: ay, ..Input::default() });
        s = next;
        for e in &ev {
            match e {
                Event::WeaponFired { .. } => obs.fired += 1,
                Event::Hit { by: Who::Fighter(0), to: Who::Pest(id), amount, .. } => {
                    obs.damage += i64::from(*amount);
                    hit.insert(*id);
                }
                _ => {}
            }
        }
    }
    obs.victims = hit.len();
    obs.slowed = s.pests.iter().filter(|p| p.slow_left > 0).count();
    obs.deep = s.pests.iter().map(|p| p.deep).max().unwrap_or(0);
    obs.pulled = before - away(&s);
    obs
}

/// Каждое оружие на первом и третьем уровне: стреляет, наносит урон, а предельное не слабее обычного.
pub fn probe_weapons() -> Vec<Check> {
    probe_weapons_with(&Balance::default())
}

pub fn probe_weapons_with(bal: &Balance) -> Vec<Check> {
    let mut out = Vec::new();
    for kind in weapons::KINDS {
        let low = observe_weapon(kind, 1, bal);
        let high = observe_weapon(kind, 3, bal);
        for (level, o) in [(1u8, &low), (3u8, &high)] {
            let mut notes = Vec::new();
            if o.fired == 0 {
                notes.push("не выстрелило ни разу".to_string());
            }
            match kind {
                // Магнит ничего не бьёт: он стягивает вредителей к карте.
                weapons::WeaponKind::Magnet => {
                    if o.pulled <= 0 {
                        notes.push("вредителей не стянуло".to_string());
                    }
                    // Предельный магнит ещё и придерживает вредителей (они идут медленнее, поэтому сумма не сравнивается).
                    if level == 3 && o.slowed == 0 {
                        notes.push("предельный магнит не придерживает".to_string());
                    }
                }
                // Посох бьёт слабо, зато замедляет; предельный замораживает.
                weapons::WeaponKind::IceStaff => {
                    if o.damage == 0 {
                        notes.push("урона нет".to_string());
                    }
                    if o.slowed == 0 {
                        notes.push("никого не замедлило".to_string());
                    }
                    if level == 3 && o.deep < 3 {
                        notes.push("предельный посох не замораживает".to_string());
                    }
                    if level == 3 && high.damage < low.damage {
                        notes.push(format!("предельный слабее обычного: урон {} против {}", high.damage, low.damage));
                    }
                }
                _ => {
                    if o.damage == 0 {
                        notes.push("урона нет".to_string());
                    }
                    if level == 3 && (high.damage < low.damage || high.victims < low.victims) {
                        notes.push(format!("предельное слабее обычного: урон {} против {}, задето {} против {}", high.damage, low.damage, high.victims, low.victims));
                    }
                }
            }
            let line = format!("выстрелов {}, урон {}, задето {}, замедлено {}, стянуто {}", o.fired, o.damage, o.victims, o.slowed, o.pulled);
            out.push(Check { name: format!("{kind:?} L{level}"), ok: notes.is_empty(), note: if notes.is_empty() { line } else { notes.join("; ") } });
        }
    }
    out
}
