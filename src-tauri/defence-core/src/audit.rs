//! Проверка протокола боя: читает записи партии ([`crate::protocol::Rec`]) и
//! находит расхождения. Движок не вызывает: ожидаемое считается из входных
//! чисел самой записи ([`crate::protocol::Tables`]) и из правил, описанных
//! ниже. Расхождение — находка с кодом, волной и шагом.
//!
//! Что проверяется:
//! - `calc.*` — арифметика разбора расчёта и входные числа (броня вредителя,
//!   процент предметов против вида);
//! - `hit.*` — у каждого удара есть разбор, и числа совпадают;
//! - `hp.*` — здоровье цепочкой: следующая запись начинается там, где
//!   кончилась прежняя, снимок состояния сходится с цепочкой;
//! - `blow.base` — базовый урон удара равен урону карты по снимку;
//! - `shot.*` — выстрелы: попаданий не больше пробития, не бьют после конца;
//! - `pick.*`, `boost.*`, `buy.*` — взятое улучшение, усиление и покупка
//!   действительно поменяли числа на столько, на сколько обещает каталог;
//! - `dust.*` — пыль сходится с событиями;
//! - `snap.*` — границы в снимках;
//! - `wave.*` — оценка волны, расписание вредителей.

mod more;

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::protocol::{Body, FighterSnap, Rec, Snap, Tables};
use crate::shop::Item;
use crate::trace::{Calc, CalcKind, Src};
use crate::upgrades::Up;
use crate::{Boost, Command, Event, PestKind, Phase, Who};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Sev {
    /// Подозрение или недочёт протокола.
    Warn,
    /// Расхождение с правилами: ошибка движка или протокола.
    Error,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Finding {
    pub code: String,
    pub sev: Sev,
    pub wave: u8,
    pub tick: u32,
    pub msg: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    /// Первые находки каждого кода (не больше `KEEP`).
    pub findings: Vec<Finding>,
    /// Сколько всего находок каждого кода.
    pub totals: Vec<(String, u32)>,
    /// Сколько записей каждого вида проверено: видно, что проверка не пустая.
    pub checked: Vec<(String, u32)>,
    /// Сколько всего ошибок и замечаний: `findings` хранит лишь первые `KEEP` каждого кода.
    #[serde(default)]
    pub error_count: u32,
    #[serde(default)]
    pub warn_count: u32,
}

impl Report {
    pub fn errors(&self) -> u32 {
        self.error_count
    }
    pub fn warns(&self) -> u32 {
        self.warn_count
    }
    pub fn total(&self, code: &str) -> u32 {
        self.totals.iter().find(|(c, _)| c == code).map_or(0, |(_, n)| *n)
    }
    pub fn count(&self, what: &str) -> u32 {
        self.checked.iter().find(|(c, _)| c == what).map_or(0, |(_, n)| *n)
    }
    /// Есть ли находки степени `Error`.
    pub fn has_errors(&self) -> bool {
        self.error_count > 0
    }
}

/// Сколько находок каждого кода хранить подробно.
pub const KEEP: usize = 25;

type Key = (u8, u32);

fn key(w: Who) -> Option<Key> {
    match w {
        Who::Work => Some((0, 0)),
        Who::Fighter(i) => Some((1, u32::from(i))),
        Who::Pest(id) => Some((2, id)),
        _ => None,
    }
}

fn is_beam(k: PestKind) -> bool {
    matches!(k, PestKind::Sunbeam | PestKind::FireBeam)
}

struct Shot {
    pierce: u8,
    area: bool,
    boomerang: bool,
    hits: u32,
    /// Попаданий в шаге появления: выстрел записан уже после них, пробитие в записи уменьшено.
    hits_at_made: u32,
    made: u32,
    alive: bool,
}

#[derive(Default)]
struct Ctx {
    out: Vec<Finding>,
    totals: HashMap<String, u32>,
    checked: HashMap<String, u32>,
    errors: u32,
    warns: u32,
    traced: bool,
    tables: Tables,
    work_base: i32,
    wave: u8,
    tick: u32,
    kind_of: HashMap<u32, PestKind>,
    bought: Vec<Item>,
    /// Совместная партия: купленное каждым местом (по последней команде места).
    bought_seat: HashMap<u8, Vec<Item>>,
    exp: HashMap<Key, i32>,
    prev: Option<Snap>,
    pending: Vec<Calc>,
    /// Базовый урон ударов и особой способности с шага последнего снимка: слот, база, процент.
    blows: Vec<(u8, i32, i32, u32)>,
    shots: HashMap<u32, Shot>,
    live_shots: i64,
    max_shot_id: u32,
    /// Наибольший номер выстрела, записанного до шага последнего появления выстрелов.
    max_shot_before: u32,
    last_made_tick: u32,
    instant: HashSet<u32>,
    down: HashSet<u32>,
    recent: Vec<Event>,
    spawned: Vec<PestKind>,
    scheduled: Vec<PestKind>,
    /// Хард: волна кончается по таймеру, и невышедшие по расписанию — не ошибка.
    hard: bool,
    wave_start_work: i32,
    /// Снимок сразу после начала волны: с ним сравнивается конец волны (усиления на волну сняты).
    wave_start: Option<Snap>,
    wave_snap_pending: bool,
    wave_falls: u32,
    wave_streak: u16,
    /// Усиления, взятые после прошлого снимка, и снимок до них.
    boosts_taken: Vec<Boost>,
    /// Шаги, в которых взято усиление урона: в конце такого шага карта могла уже вернуться к прежнему урону.
    damage_boost_ticks: Vec<u32>,
    boost_base: Option<Snap>,
    dust_events: i32,
    more: more::More,
}

impl Ctx {
    fn note(&mut self, what: &str) {
        *self.checked.entry(what.to_string()).or_default() += 1;
    }

    fn find(&mut self, code: &str, sev: Sev, msg: String) {
        let n = self.totals.entry(code.to_string()).or_default();
        *n += 1;
        match sev {
            Sev::Error => self.errors += 1,
            Sev::Warn => self.warns += 1,
        }
        if self.out.iter().filter(|f| f.code == code).count() < KEEP {
            self.out.push(Finding { code: code.to_string(), sev, wave: self.wave, tick: self.tick, msg });
        }
    }

    fn err(&mut self, code: &str, msg: String) {
        self.find(code, Sev::Error, msg);
    }

    fn warn(&mut self, code: &str, msg: String) {
        self.find(code, Sev::Warn, msg);
    }
}

/// Проверить протокол одной партии: записи по порядку, волны подряд.
pub fn audit(recs: &[Rec]) -> Report {
    let mut c = Ctx::default();
    for r in recs {
        c.wave = r.wave;
        c.tick = r.tick;
        match &r.body {
            Body::Start(s) => {
                c.tables = s.tables.clone();
                c.traced = s.trace;
                c.hard = s.hard;
            }
            Body::WaveBegin { spawns, .. } => wave_begin(&mut c, spawns.iter().map(|s| s.kind).collect()),
            Body::Input { .. } => {}
            Body::Page(p) => page(&mut c, p),
            Body::Ev(e) => event(&mut c, e),
            Body::Calc(k) => calc(&mut c, k),
            Body::Snap(s) => snapshot(&mut c, s),
            Body::ShotMade(sh) => {
                c.note("shot");
                c.live_shots += 1;
                if r.tick > c.last_made_tick {
                    c.max_shot_before = c.max_shot_id;
                    c.last_made_tick = r.tick;
                }
                c.max_shot_id = c.max_shot_id.max(sh.id);
                more::shot_made(&mut c, r, sh);
                if sh.damage <= 0 || (sh.left == 0 && sh.area == 0) {
                    c.err("shot.made", format!("выстрел {}: урон {} и дальность {}", sh.id, sh.damage, sh.left));
                }
                c.shots.insert(sh.id, Shot { pierce: sh.pierce, area: sh.area > 0, boomerang: sh.boomerang, hits: 0, hits_at_made: 0, made: r.tick, alive: true });
            }
            Body::ShotGone { id, .. } => {
                c.live_shots -= 1;
                match c.shots.get_mut(id) {
                    Some(sh) if sh.alive => sh.alive = false,
                    _ => c.err("shot.gone", format!("выстрел {id} пропал, которого не было или уже пропал")),
                }
            }
            Body::Cmd { cmd, ok, refusal, before, after } => command(&mut c, cmd, *ok, refusal.as_deref(), before, after),
            Body::WaveEnd { .. } => {
                end_pending(&mut c);
            }
        }
    }
    end_pending(&mut c);
    let mut totals: Vec<(String, u32)> = c.totals.into_iter().collect();
    totals.sort();
    let mut checked: Vec<(String, u32)> = c.checked.into_iter().collect();
    checked.sort();
    Report { findings: c.out, totals, checked, error_count: c.errors, warn_count: c.warns }
}

/// Со страницы: итог сошёлся с сервером, кадры не тормозили.
fn page(c: &mut Ctx, p: &crate::protocol::PageStats) {
    c.note("page");
    if p.mismatch {
        let at = p.diverged_at.map_or(String::new(), |t| format!(", первое расхождение на шаге {t}"));
        c.err("page.mismatch", format!("итог страницы не сошёлся с сервером: здоровье работы {} против {}{at}", p.browser_work_hp, p.server_work_hp));
    }
    if p.diverged_at.is_some() && !p.mismatch {
        c.warn("page.diverged", format!("состояние страницы разошлось с серверным на шаге {}, но итог сошёлся", p.diverged_at.unwrap_or(0)));
    }
    if p.p95_ms > 50.0 {
        c.warn("page.slow", format!("95 % кадров дольше {:.0} мс ({} из {} кадров медленнее 50 мс)", p.p95_ms, p.slow_frames, p.frames));
    }
}

fn end_pending(c: &mut Ctx) {
    if c.traced && !c.pending.is_empty() {
        let n = c.pending.len();
        c.pending.clear();
        c.err("hit.nohit", format!("{n} разборов урона без события удара в конце шага"));
    }
}

fn wave_begin(c: &mut Ctx, scheduled: Vec<PestKind>) {
    end_pending(c);
    c.wave_snap_pending = true;
    more::new_wave(c);
    c.wave_start = None;
    c.scheduled = scheduled;
    c.spawned.clear();
    c.wave_falls = 0;
    c.wave_streak = 0;
    c.recent.clear();
    c.down.clear();
    c.damage_boost_ticks.clear();
}

// ── Разбор расчёта ──────────────────────────────────────────────────────

fn calc(c: &mut Ctx, k: &Calc) {
    c.note("calc");
    if matches!(k.to, Who::Pest(_)) {
        more::shot_calc(c, k);
    }
    arith(c, k);
    // Здоровье цепочкой.
    if let Some(id) = key(k.to) {
        let skip = matches!(k.to, Who::Pest(p) if c.kind_of.get(&p).is_some_and(|&kind| is_beam(kind)));
        if !skip && let Some(&exp) = c.exp.get(&id) {
            c.note("hp.chain");
            if exp != k.hp_before {
                c.err("hp.unlogged", format!("{:?}: перед расчётом здоровье {}, а по записям должно быть {} (разница {})", k.to, k.hp_before, exp, k.hp_before - exp));
            }
        }
        c.exp.insert(id, k.hp_after);
    }
    match k.kind {
        CalcKind::Damage => {
            if k.hp_before <= 0 && matches!(k.to, Who::Pest(_)) {
                c.err("hit.dead", format!("урон по мёртвому вредителю {:?}, здоровье {}", k.to, k.hp_before));
            }
            // Карта, упавшая в прошлой секунде, не должна получать урон: вредители её не выбирают.
            if let Who::Fighter(i) = k.to
                && c.prev.as_ref().is_some_and(|p| p.phase == Phase::Fighting && p.squad.get(i as usize).is_some_and(|f| f.fallen))
            {
                c.err("hit.fallen", format!("урон по карте {i}, которая уже упала"));
            }
            if matches!(k.to, Who::Work | Who::Fighter(_) | Who::Pest(_)) {
                c.pending.push(k.clone());
            }
            if let Who::Pest(id) = k.to {
                pest_hit(c, k, id);
            }
        }
        CalcKind::Heal => {
            if k.steps.iter().any(|s| s.what == "mending") {
                c.note("calc.mending");
                if let Who::Fighter(i) = k.to
                    && let Some(f) = c.prev.as_ref().and_then(|s| s.squad.get(i as usize))
                {
                    let want = f.max_hp * c.tables.mending_percent / 100;
                    if k.base != want {
                        c.err("calc.mending", format!("усиление «лечение»: карта {i} получила базу {}, а должно быть {} % от {} = {want}", k.base, c.tables.mending_percent, f.max_hp));
                    }
                }
            }
            let max = match k.to {
                Who::Work => c.prev.as_ref().map(|s| s.work_max),
                Who::Fighter(i) => c.prev.as_ref().and_then(|s| s.squad.get(i as usize)).map(|f| f.max_hp),
                _ => None,
            };
            if let Some(max) = max
                && k.hp_after > max
            {
                c.err("calc.heal.over", format!("лечение подняло здоровье {:?} до {}, выше предела {}", k.to, k.hp_after, max));
            }
        }
        CalcKind::Blocked => {
            if k.hp_before != k.hp_after || k.dealt != 0 {
                c.err("calc.blocked", "заблокированный урон поменял здоровье".to_string());
            }
        }
    }
}

fn arith(c: &mut Ctx, k: &Calc) {
    let mut sum = k.base;
    for st in &k.steps {
        if st.before != sum {
            c.err("calc.chain", format!("{:?}: поправка «{}» начинается с {}, а до неё было {}", k.to, st.what, st.before, sum));
        }
        let want = match st.what.as_str() {
            "versus" => Some(st.before * (100 + st.arg) / 100),
            "armor" | "guard" | "shield" => Some(st.before - st.arg),
            "floor" => Some(st.before.max(st.arg)),
            "workShield" => Some(0),
            "cap" => Some(st.before.min(st.arg)),
            _ => None,
        };
        if let Some(w) = want
            && w != st.after
        {
            c.err("calc.step", format!("{:?}: поправка «{}» (число {}) из {} даёт {}, а записано {}", k.to, st.what, st.arg, st.before, w, st.after));
        }
        sum = st.after;
    }
    if !k.steps.is_empty() && sum != k.dealt {
        c.err("calc.total", format!("{:?}: итог поправок {} не равен записанному урону {}", k.to, sum, k.dealt));
    }
    let want_after = match k.kind {
        CalcKind::Damage => k.hp_before - k.dealt,
        CalcKind::Heal => k.hp_before + k.dealt,
        CalcKind::Blocked => k.hp_before,
    };
    if want_after != k.hp_after {
        c.err("calc.hp", format!("{:?}: здоровье {} {} {} даёт {}, записано {}", k.to, k.hp_before, if k.kind == CalcKind::Heal { "+" } else { "−" }, k.dealt, want_after, k.hp_after));
    }
}

/// Ожидаемая прибавка урона по виду от купленного: правило названо в `Item`.
fn expected_versus(c: &Ctx, kind: PestKind, by: Who) -> i32 {
    // В совместной партии прибавку даёт купленное тем местом, чья карта бьёт.
    // Урон не от карты (соль, лампа) идёт по лучшим числам мест.
    let owned = |it: Item| match by {
        Who::Fighter(slot) if !c.bought_seat.is_empty() => c.bought_seat.get(&slot).map_or(0, |l| l.iter().filter(|&&b| b == it).count() as i32),
        _ if !c.bought_seat.is_empty() => c.bought_seat.values().map(|l| l.iter().filter(|&&b| b == it).count() as i32).max().unwrap_or(0),
        _ => c.bought.iter().filter(|&&b| b == it).count() as i32,
    };
    match kind {
        PestKind::Moth | PestKind::Queen => owned(Item::MothNet) * c.tables.moth_net,
        PestKind::Mouse | PestKind::Thief | PestKind::Alpha => owned(Item::MouseBane) * c.tables.mouse_bane,
        PestKind::Damp => owned(Item::Sponge) * c.tables.sponge,
        _ => 0,
    }
}

fn pest_hit(c: &mut Ctx, k: &Calc, id: u32) {
    let Some(&kind) = c.kind_of.get(&id) else { return };
    let (mut vs, mut armor) = (None, None);
    for st in &k.steps {
        match st.what.as_str() {
            "versus" => vs = Some(st.arg),
            "armor" => armor = Some(st.arg),
            _ => {}
        }
    }
    if let Some(a) = armor {
        let want = c.tables.pest_armor.iter().find(|(p, _)| *p == kind).map(|(_, a)| *a);
        c.note("calc.armor");
        if want.is_some_and(|w| w != a) {
            c.err("calc.armor", format!("{kind:?}: в расчёте броня {a}, а по числам баланса {}", want.unwrap_or(0)));
        }
    }
    if let Some(v) = vs {
        let want = expected_versus(c, kind, k.by);
        c.note("calc.versus");
        if v != want {
            c.err("calc.versus", format!("{kind:?}: прибавка против вида {v} %, а по купленному должно быть {want} %"));
        }
    }
    match k.src {
        Some(Src::Blow) => {
            if let Who::Fighter(i) = k.by {
                c.blows.push((i, k.base, 100, c.tick));
            }
        }
        Some(Src::Special) => {
            if let Who::Fighter(i) = k.by {
                let pct = c.tables.special_percent;
                c.blows.push((i, k.base, pct, c.tick));
            }
        }
        Some(Src::Shot(sid)) => {
            if c.instant.contains(&sid) {
                return;
            }
            let tick = c.tick;
            let hit = c.shots.get_mut(&sid).map(|sh| {
                sh.hits += 1;
                if tick == sh.made {
                    sh.hits_at_made += 1;
                }
                (sh.hits, sh.pierce + sh.hits_at_made.min(255) as u8, sh.area, sh.boomerang, sh.alive)
            });
            match hit {
                None if sid > (if c.tick > c.last_made_tick { c.max_shot_id } else { c.max_shot_before }) => {
                    // Родился и пропал в том же шаге: в состояние не попал.
                    c.note("shot.instant");
                    c.instant.insert(sid);
                }
                None => c.err("shot.hit", format!("попадание выстрелом {sid}, который не записан")),
                Some((hits, pierce, area, boomerang, alive)) => {
                    c.note("shot.hit");
                    let most = (u32::from(pierce) + 1) * if boomerang { 2 } else { 1 };
                    if !area && hits > most {
                        c.err("shot.pierce", format!("выстрел {sid}: {hits} попаданий, а пробитие {pierce} разрешает не больше {most}"));
                    }
                    if !alive {
                        c.err("shot.hit", format!("выстрел {sid} бьёт после того, как пропал"));
                    }
                }
            }
        }
        _ => {}
    }
}

// ── События ─────────────────────────────────────────────────────────────

fn event(c: &mut Ctx, e: &Event) {
    more::event(c, e);
    match e {
        Event::Spawned { id, pest, .. } => {
            c.kind_of.insert(*id, *pest);
            c.spawned.push(*pest);
        }
        Event::Hit { by, to, amount, .. } => {
            if matches!(to, Who::Land(_)) || !c.traced {
                return;
            }
            c.note("hit");
            if c.pending.is_empty() {
                c.err("hit.nocalc", format!("удар {by:?} → {to:?} на {amount} без разбора расчёта"));
            } else {
                let k = c.pending.remove(0);
                if k.by != *by || k.to != *to || k.dealt != *amount {
                    c.err("hit.mismatch", format!("удар {by:?} → {to:?} на {amount}, а разбор {:?} → {:?} на {}", k.by, k.to, k.dealt));
                }
            }
        }
        Event::PestDown { id, .. } => {
            c.down.insert(*id);
            c.exp.remove(&(2, *id));
        }
        Event::Fell { slot } => {
            c.wave_falls += 1;
            c.exp.insert((1, u32::from(*slot)), 0);
        }
        // Возрождение союзником ставит здоровье без расчёта: цепочка продолжается с него.
        Event::Revived { slot, hp, .. } => {
            c.exp.insert((1, u32::from(*slot)), *hp);
        }
        Event::Streak { n } => c.wave_streak = c.wave_streak.max(*n),
        Event::BoostTaken { boost } => {
            if *boost == Boost::Damage {
                let tick = c.tick;
                c.damage_boost_ticks.push(tick);
            }
            if c.boosts_taken.is_empty() {
                c.boost_base = c.prev.clone();
            }
            c.boosts_taken.push(*boost);
        }
        Event::Collected { amount, .. } => c.dust_events += *amount,
        Event::BoostLapsed { dust, .. } => c.dust_events += *dust,
        Event::WaveCleared { dust, wave } => {
            // В совместной партии волновую пыль получает каждое место.
            let seats = c.prev.as_ref().filter(|p| p.coop).map_or(1, |p| p.squad.len() as i32);
            c.dust_events += *dust * seats;
            wave_cleared(c, *wave);
        }
        Event::WaveRated { wave, stars, flags } => rated(c, *wave, *stars, *flags),
        _ => {}
    }
    c.recent.push(e.clone());
}

fn wave_cleared(c: &mut Ctx, _wave: u8) {
    // Каждый вредитель из расписания волны вышел: лишние (босс, матка, событие) допустимы.
    let mut want: HashMap<PestKind, i32> = HashMap::new();
    for k in &c.scheduled {
        *want.entry(*k).or_default() += 1;
    }
    for k in &c.spawned {
        *want.entry(*k).or_default() -= 1;
    }
    c.note("wave.spawns");
    for (k, left) in want {
        if left > 0 && !c.hard {
            c.err("wave.spawns", format!("в расписании волны {left} × {k:?} не вышли, а волна пройдена"));
        }
    }
}

fn rated(c: &mut Ctx, wave: u8, stars: u8, flags: [bool; 3]) {
    c.note("wave.rating");
    let n = flags.iter().filter(|f| **f).count() as u8;
    if n != stars {
        c.err("wave.rating", format!("волна {wave}: звёзд {stars}, а выполнено условий {n}"));
    }
    if flags[2] != (c.wave_falls == 0) {
        c.err("wave.rating", format!("волна {wave}: условие «все на ногах» {}, а упавших карт {}", flags[2], c.wave_falls));
    }
    if flags[1] != (c.wave_streak >= crate::RATING_STREAK) {
        c.err("wave.rating", format!("волна {wave}: условие «серия» {}, а лучшая серия {}", flags[1], c.wave_streak));
    }
    if let Some(&hp) = c.exp.get(&(0, 0))
        && flags[0] != (hp >= c.wave_start_work)
    {
        c.err("wave.rating", format!("волна {wave}: условие «работа без урона» {}, а здоровье работы {} при начале {}", flags[0], hp, c.wave_start_work));
    }
}

// ── Снимки ──────────────────────────────────────────────────────────────

fn snapshot(c: &mut Ctx, s: &Snap) {
    c.note("snap");
    more::snapshot(c, s);
    if !s.builds.is_empty() {
        c.tables.shots = s.builds.clone();
    }
    end_pending(c);
    if c.work_base == 0 {
        c.work_base = s.work_max;
    }
    if c.bought.is_empty() || c.bought.len() != s.bought.len() {
        c.bought = s.bought.clone();
    }
    if std::mem::take(&mut c.wave_snap_pending) {
        c.wave_start_work = s.work_hp;
        c.wave_start = Some(s.clone());
    }
    // Границы.
    if s.work_hp > s.work_max {
        c.err("snap.bounds", format!("здоровье работы {} выше предела {}", s.work_hp, s.work_max));
    }
    if s.dust < 0 {
        c.err("snap.bounds", format!("пыль {} меньше нуля", s.dust));
    }
    if let Some(p) = &c.prev
        && s.dust_earned < p.dust_earned
    {
        c.err("snap.bounds", format!("набрано пыли {} меньше, чем было {}", s.dust_earned, p.dust_earned));
    }
    for f in &s.squad {
        if f.hp > f.max_hp {
            c.err("snap.bounds", format!("карта {}: здоровье {} выше предела {}", f.slot, f.hp, f.max_hp));
        }
        if f.fallen != (f.hp <= 0) {
            c.err("snap.fallen", format!("карта {}: здоровье {}, а упала = {}", f.slot, f.hp, f.fallen));
        }
    }
    let mut ids = HashSet::new();
    for p in &s.pests {
        if !ids.insert(p.id) {
            c.err("snap.bounds", format!("вредитель {} записан дважды", p.id));
        }
        if p.hp <= 0 && !is_beam(p.kind) {
            c.err("snap.bounds", format!("вредитель {} {:?} на поле со здоровьем {}", p.id, p.kind, p.hp));
        }
        if p.hp > p.max_hp {
            c.err("snap.bounds", format!("вредитель {} {:?}: здоровье {} выше предела {}", p.id, p.kind, p.hp, p.max_hp));
        }
    }
    // Здоровье: цепочка событий должна сойтись со снимком.
    anchor(c, (0, 0), s.work_hp, "работа");
    for f in &s.squad {
        anchor(c, (1, u32::from(f.slot)), f.hp, &format!("карта {}", f.slot));
    }
    let present: HashSet<u32> = s.pests.iter().map(|p| p.id).collect();
    for p in &s.pests {
        if !is_beam(p.kind) {
            anchor(c, (2, p.id), p.hp, &format!("вредитель {} {:?}", p.id, p.kind));
        }
    }
    c.exp.retain(|(t, id), _| *t != 2 || present.contains(id));
    if let Some(prev) = c.prev.clone() {
        for p in &prev.pests {
            if !present.contains(&p.id) && !c.down.contains(&p.id) && !is_beam(p.kind) && s.phase == Phase::Fighting {
                let m = format!("вредитель {} {:?} пропал без события гибели", p.id, p.kind);
                c.err("pest.vanished", m);
            }
        }
    }
    // Базовый урон ударов: равен урону карты в одном из двух снимков.
    let blows = std::mem::take(&mut c.blows);
    for (slot, base, pct, tick) in blows {
        c.note("blow.base");
        let now = s.squad.get(slot as usize).map(|f| f.hit * pct / 100);
        let was = c.prev.as_ref().and_then(|p| p.squad.get(slot as usize)).map(|f| f.hit * pct / 100);
        // Усиление урона взято в этом же шаге, а волна кончилась и усиление уже снято:
        // промежуточного снимка нет, урон мог быть выше прежнего на прибавку усиления.
        let boosted = c.damage_boost_ticks.contains(&tick)
            && was.is_some_and(|w| base >= w + c.tables.boost_damage * pct / 100 && base <= w + c.tables.boost_damage * 2 * pct / 100);
        if Some(base) != now && Some(base) != was && !boosted {
            let m = format!("шаг {tick}: карта {slot} ударила с базой {base}, а её урон {was:?} → {now:?}");
            c.err("blow.base", m);
        }
    }
    // Усиления этой секунды.
    // Усиление на волну снимается в конце волны: тогда проверять нечего.
    if !c.boosts_taken.is_empty()
        && let Some(base) = c.boost_base.take()
    {
        let taken = std::mem::take(&mut c.boosts_taken);
        let special = c.recent.iter().any(|e| matches!(e, Event::Special { .. }));
        if s.phase == Phase::Fighting {
            for b in taken {
                // Особая способность за ту же секунду сбрасывает заряд: тогда заряд не проверяется.
                if b == Boost::Charge && special {
                    continue;
                }
                check_boost(c, b, &base, s);
            }
        }
    }
    // Пыль в бою: приход только из подобранного и награды за волну.
    if let Some(p) = c.prev.clone()
        && p.phase == Phase::Fighting
    {
        c.note("dust.flow");
        let d = s.dust - p.dust;
        if d != c.dust_events {
            let m = format!("пыль за секунду {} → {} ({:+}), а по событиям {:+}", p.dust, s.dust, d, c.dust_events);
            c.err("dust.flow", m);
        }
    }
    c.dust_events = 0;
    // Выстрелы в снимке и по записям.
    if i64::from(s.shots) != c.live_shots {
        c.err("shot.count", format!("в снимке выстрелов {}, а по записям {}", s.shots, c.live_shots));
    }
    if s.phase != Phase::Fighting {
        wave_end_numbers(c, s);
    }
    c.prev = Some(s.clone());
    c.recent.clear();
}

/// Конец волны: усиления на волну сняты, числа карт и `mods` вернулись к началу волны.
fn wave_end_numbers(c: &mut Ctx, end: &Snap) {
    let Some(start) = c.wave_start.take() else { return };
    c.note("boost.expiry");
    if !end.boosts.is_empty() {
        c.err("boost.expiry", format!("после волны остались усиления: {:?}", end.boosts));
    }
    if end.mods != start.mods {
        c.err("boost.expiry", format!("после волны числа предметов и усилений не вернулись к началу: {:?} → {:?}", start.mods, end.mods));
    }
    // Бонус за состав зависит от упавших карт, поэтому числа карт сравниваются, только если никто не падал.
    if c.wave_falls == 0 {
        for (x, y) in start.squad.iter().zip(&end.squad) {
            for (what, a, b) in [("урон", x.hit, y.hit), ("броня", x.armor, y.armor), ("скорость", x.speed, y.speed), ("радиус", x.radius, y.radius)] {
                if a != b {
                    c.err("boost.expiry", format!("карта {}: {what} до волны {a}, после {b}", x.slot));
                }
            }
        }
    }
}

fn anchor(c: &mut Ctx, id: Key, hp: i32, who: &str) {
    // Здоровье работы после падения в ноль обрезается до нуля.
    let clamped = id == (0, 0) && hp == 0 && c.exp.get(&id).is_some_and(|&e| e < 0);
    if let Some(&exp) = c.exp.get(&id) {
        c.note("hp.anchor");
        if exp != hp && !clamped {
            c.err("hp.unlogged", format!("{who}: в снимке здоровье {hp}, а по записям {exp} (разница {})", hp - exp));
        }
    }
    c.exp.insert(id, hp);
}

fn check_boost(c: &mut Ctx, b: Boost, before: &Snap, after: &Snap) {
    let t = c.tables.clone();
    let alive: Vec<(&FighterSnap, &FighterSnap)> = before
        .squad
        .iter()
        .zip(&after.squad)
        .filter(|(x, y)| !x.fallen && !y.fallen)
        .collect();
    let all = |c: &mut Ctx, what: &str, f: &dyn Fn(&FighterSnap) -> i32, min: i32| {
        c.note("boost.effect");
        for (x, y) in &alive {
            let d = f(y) - f(x);
            if d < min {
                c.err("boost.effect", format!("усиление {b:?}: у карты {} «{what}» {} → {}, прибавка {d}, а должна быть не меньше {min}", x.slot, f(x), f(y)));
            }
        }
    };
    match b {
        Boost::Damage => all(c, "урон", &|f| f.hit, t.boost_damage),
        Boost::Armor => all(c, "броня", &|f| f.armor, t.boost_armor),
        Boost::Speed => all(c, "скорость", &|f| f.speed, t.boost_speed),
        Boost::Reach => all(c, "радиус", &|f| f.radius, t.boost_reach),
        Boost::Quicker => {
            c.note("boost.effect");
            if after.mods.quick_items - before.mods.quick_items < 1 {
                c.err("boost.effect", "усиление «быстрее» не прибавило ускорения способностей".to_string());
            }
        }
        Boost::Greed => {
            c.note("boost.effect");
            if after.mods.dust_per_kill - before.mods.dust_per_kill < 1 {
                c.err("boost.effect", "усиление «больше пыли» не прибавило пыль за убийство".to_string());
            }
        }
        Boost::Charge => {
            c.note("boost.effect");
            let want = (i32::from(before.charge) + t.charge_boost).min(t.charge_max);
            // Заряд растёт и от убийств: не меньше, чем обещает усиление.
            if i32::from(after.charge) < want.min(t.charge_max) {
                c.err("boost.effect", format!("усиление «заряд»: заряд {} → {}, а должен быть не меньше {want}", before.charge, after.charge));
            }
        }
        _ => {}
    }
}

// ── Команды между волнами ───────────────────────────────────────────────

fn rank_of(ups: &[Up], u: Up) -> u8 {
    ups.iter().filter(|&&x| x == u).count() as u8
}

fn command(c: &mut Ctx, cmd: &Command, ok: bool, _refusal: Option<&str>, before: &Snap, after: &Snap) {
    end_pending(c);
    c.exp.clear();
    if !ok {
        c.note("cmd.refused");
        c.recent.clear();
        return;
    }
    c.note("cmd");
    // Пыль: разница равна сумме цен событий этой команды.
    let mut want = 0;
    let mut priced = false;
    for e in &c.recent {
        match e {
            Event::Bought { price, .. } | Event::Retaken { price, .. } | Event::MoreOptions { price, .. } | Event::Repaired { price, .. } | Event::SquadHealed { price } | Event::Replaced { price, .. } | Event::WeaponBought { price, .. } => {
                want -= price;
                priced = true;
            }
            Event::Sold { refund, .. } | Event::WeaponSold { refund, .. } => {
                want += refund;
                priced = true;
            }
            _ => {}
        }
    }
    let got = after.dust - before.dust;
    c.note("dust.cmd");
    if got != want {
        let m = format!("команда {}: пыль {} → {} ({:+}), а по событиям {:+}{}", name(cmd), before.dust, after.dust, got, want, if priced { "" } else { " (цен в событиях нет)" });
        c.err("dust.cmd", m);
    }
    if after.dust < 0 {
        c.err("dust.cmd", format!("после команды {} пыль {}", name(cmd), after.dust));
    }
    let events = std::mem::take(&mut c.recent);
    for e in &events {
        match e {
            Event::Picked { slot, up, rank } => check_pick(c, cmd, *slot, *up, *rank, before, after),
            Event::Bought { item, .. } => check_buy(c, *item, before, after),
            Event::RewardTaken { reward } => check_reward(c, *reward, before, after),
            _ => {}
        }
    }
    more::command(c, cmd, &events, before, after);
    if !after.builds.is_empty() {
        c.tables.shots = after.builds.clone();
    }
    c.bought = after.bought.clone();
    if let Some(seat) = after.seat {
        c.bought_seat.insert(seat, after.bought.clone());
    }
    if matches!(cmd, Command::Heal) {
        c.note("cmd.heal");
        if after.squad.iter().any(|f| after.seat.is_none_or(|k| k == f.slot) && (f.fallen || f.hp != f.max_hp)) {
            c.err("cmd.heal", "после «Вылечить отряд» не все карты здоровы".to_string());
        }
    }
    if matches!(cmd, Command::Repair) {
        c.note("cmd.repair");
        if after.work_hp <= before.work_hp && before.work_hp < before.work_max {
            c.err("cmd.repair", format!("после починки здоровье работы {} → {}", before.work_hp, after.work_hp));
        }
    }
}

fn name(cmd: &Command) -> String {
    let s = format!("{cmd:?}");
    s.split([' ', '{']).next().unwrap_or("").to_string()
}

fn check_pick(c: &mut Ctx, cmd: &Command, slot: u8, up: Up, rank: u8, before: &Snap, after: &Snap) {
    c.note("pick");
    let (Some(b), Some(a)) = (before.squad.get(slot as usize), after.squad.get(slot as usize)) else {
        c.err("pick.slot", format!("улучшение взято у несуществующей карты {slot}"));
        return;
    };
    let was = rank_of(&b.ups, up);
    if rank != was + 1 || rank_of(&a.ups, up) != rank {
        c.err("pick.rank", format!("{up:?}: ранг был {was}, событие говорит {rank}, у карты стал {}", rank_of(&a.ups, up)));
    }
    if a.ups.len() != b.ups.len() + 1 {
        c.err("pick.list", format!("{up:?}: список улучшений {} → {}", b.ups.len(), a.ups.len()));
    }
    let info = c.tables.upgrades.iter().find(|i| i.up == up).cloned();
    if let Some(i) = &info {
        if rank > i.max_rank {
            c.err("pick.max", format!("{up:?}: ранг {rank} выше предела {}", i.max_rank));
        }
        if let Some(ab) = i.ability
            && !b.actions.contains(&ab)
        {
            c.err("pick.ability", format!("{up:?} взято у карты без способности {ab:?}"));
        }
        if i.unlock > b.level {
            c.err("pick.level", format!("{up:?} открывается с уровня {}, а у карты {}", i.unlock, b.level));
        }
        if let Some(req) = i.requires
            && rank_of(&b.ups, req) == 0
        {
            c.err("pick.requires", format!("{up:?} взято без {req:?}"));
        }
    }
    // Очко потрачено.
    match cmd {
        Command::Free { .. } => {
            if after.free_points + 1 != before.free_points {
                c.err("pick.points", format!("свободное очко: {} → {}", before.free_points, after.free_points));
            }
        }
        _ => {
            if a.points + 1 != b.points {
                c.err("pick.points", format!("очки карты {slot}: {} → {}", b.points, a.points));
            }
        }
    }
    // Числа, которые общие улучшения обещают каталогом.
    let step = info.as_ref().map_or(0, |i| i.step);
    c.note("pick.effect");
    match up {
        Up::Hit => {
            let d = a.hit - b.hit;
            if d < step || d > step * 2 + 2 {
                c.err("pick.effect", format!("«Урон»: урон карты {} → {} (+{d}), каталог обещает +{step}", b.hit, a.hit));
            }
        }
        Up::Reach => {
            if a.radius - b.radius != step {
                c.err("pick.effect", format!("«Дальность»: радиус {} → {}, каталог обещает +{step}", b.radius, a.radius));
            }
        }
        Up::Speed => {
            if a.speed - b.speed != step {
                c.err("pick.effect", format!("«Скорость»: {} → {}, каталог обещает +{step}", b.speed, a.speed));
            }
        }
        Up::Stand => {
            if a.guard - b.guard != step {
                c.err("pick.effect", format!("«Стойка»: {} → {}, каталог обещает +{step}", b.guard, a.guard));
            }
        }
        Up::Health => {
            let want = c.work_base.max(1) * step / 100;
            if after.work_max - before.work_max != want {
                c.err("pick.effect", format!("«Здоровье работы»: предел {} → {}, каталог обещает +{want}", before.work_max, after.work_max));
            }
        }
        Up::Armor if after.work_armor - before.work_armor != step => {
            c.err("pick.effect", format!("«Броня работы»: {} → {}, каталог обещает +{step}", before.work_armor, after.work_armor));
        }
        _ => {}
    }
}

/// Сколько предмет прибавляет по числам баланса.
fn item_value(t: &Tables, item: Item) -> i32 {
    t.items.iter().find(|(i, _)| *i == item).map_or(0, |(_, v)| *v)
}

/// Прибавка по картам: `who` выбирает, кому она положена (остальным — ноль); `exact` — ровно,
/// иначе не меньше (бонус за состав множит число).
#[allow(clippy::too_many_arguments)]
fn fighters_delta(bad: &mut Vec<String>, before: &Snap, after: &Snap, what: &str, f: &dyn Fn(&FighterSnap) -> i32, who: &dyn Fn(u8) -> bool, want: i32, exact: bool) {
    for (x, y) in before.squad.iter().zip(&after.squad) {
        let d = f(y) - f(x);
        // В совместной партии команда места меняет только карту этого места.
        let mine = before.seat.is_none_or(|k| k == x.slot);
        let want = if who(x.slot) && mine { want } else { 0 };
        let wrong = if want == 0 || exact { d != want } else { d < want };
        if wrong {
            bad.push(format!("{what} карты {}: {} → {} (+{d}), обещано +{want}", x.slot, f(x), f(y)));
        }
    }
}

fn check_buy(c: &mut Ctx, item: Item, before: &Snap, after: &Snap) {
    c.note("buy");
    c.note("buy.effect");
    let t = c.tables.clone();
    let v = item_value(&t, item);
    let (bm, am) = (&before.mods, &after.mods);
    let mut bad: Vec<String> = Vec::new();
    let (any, helpers, hero) = (&|_: u8| true, &|s: u8| s != 0, &|s: u8| s == 0);
    macro_rules! all {
        ($what:expr, $f:expr, $who:expr, $exact:expr) => {
            fighters_delta(&mut bad, before, after, $what, &$f, $who, v, $exact)
        };
    }
    macro_rules! field {
        ($what:expr, $got:expr, $want:expr) => {
            if $got != $want {
                bad.push(format!("{}: +{}, обещано +{}", $what, $got, $want));
            }
        };
    }
    match item {
        Item::ArmorAll => all!("броня", |f: &FighterSnap| f.armor, any, true),
        Item::HealthAll => all!("здоровье", |f: &FighterSnap| f.max_hp, any, false),
        Item::DamageAll => all!("урон", |f: &FighterSnap| f.hit, any, false),
        Item::HelperReach => all!("радиус", |f: &FighterSnap| f.radius, helpers, true),
        Item::HelperArmor => all!("броня", |f: &FighterSnap| f.armor, helpers, true),
        Item::HeroSpeed => all!("скорость", |f: &FighterSnap| f.speed, hero, true),
        Item::HeroHealth => all!("здоровье", |f: &FighterSnap| f.max_hp, hero, false),
        Item::WorkShield => field!("щит работы", i64::from(am.work_shield) - i64::from(bm.work_shield), i64::from(v)),
        Item::WorkArmor => field!("броня работы", i64::from(after.work_armor - before.work_armor), i64::from(v)),
        Item::StillGuard => field!("стойка", i64::from(am.still_guard - bm.still_guard), i64::from(v)),
        Item::ShieldLonger => field!("щит дольше", i64::from(am.shield_extra) - i64::from(bm.shield_extra), i64::from(v)),
        Item::HealMore => field!("лечение сильнее", i64::from(am.heal_percent - bm.heal_percent), i64::from(v)),
        Item::AreaWider => field!("площадь шире", i64::from(am.area_extra - bm.area_extra), i64::from(v)),
        Item::SlowLonger => field!("замедление дольше", i64::from(am.slow_extra) - i64::from(bm.slow_extra), i64::from(v)),
        Item::Quicker => field!("быстрее", i64::from(am.quick_items) - i64::from(bm.quick_items), 1),
        Item::ExtraLand => field!("земель к расстановке", i64::from(am.extra_lands) - i64::from(bm.extra_lands), i64::from(v)),
        Item::MothNet => field!("против моли", i64::from(am.vs_moth - bm.vs_moth), i64::from(v)),
        Item::MouseBane => field!("против мышей", i64::from(am.vs_mouse - bm.vs_mouse), i64::from(v)),
        Item::Sponge => field!("против сырости", i64::from(am.vs_damp - bm.vs_damp), i64::from(v)),
        Item::Curtain => field!("занавеска", i64::from(am.beam_slow - bm.beam_slow), i64::from(v)),
        Item::CatBell => field!("колокольчик", i64::from(am.cat_slow - bm.cat_slow), i64::from(v)),
        Item::Thorns => field!("шипы", i64::from(am.thorns - bm.thorns), i64::from(v)),
        Item::DustMagnet => field!("пыль за убийство", i64::from(am.dust_per_kill - bm.dust_per_kill), i64::from(v)),
        Item::Pierce => field!("пробитие", i64::from(am.pierce) - i64::from(bm.pierce), i64::from(v)),
    }
    for m in bad {
        c.err("buy.effect", format!("{item:?}: {m}"));
    }
    // Предмет, который по числам баланса ничего не прибавляет, продаётся за пыль впустую.
    if v == 0 {
        c.warn("buy.dead", format!("{item:?}: по числам баланса предмет ничего не прибавляет"));
    }
    if after.bought.len() != before.bought.len() + 1 || after.bought.last() != Some(&item) {
        c.err("buy.effect", format!("{item:?}: список купленного {} → {}", before.bought.len(), after.bought.len()));
    }
}

fn check_reward(c: &mut Ctx, reward: crate::Reward, before: &Snap, after: &Snap) {
    use crate::Reward as R;
    c.note("reward");
    c.note("reward.effect");
    let t = c.tables.clone();
    let mut bad: Vec<String> = Vec::new();
    let mut each = |what: &str, f: &dyn Fn(&FighterSnap) -> i32, want: i32, exact: bool| {
        fighters_delta(&mut bad, before, after, what, f, &|_| true, want, exact);
    };
    match reward {
        R::Damage => each("урон", &|f| f.hit, t.boost_damage, false),
        R::Armor => each("броня", &|f| f.armor, t.boost_armor, true),
        R::Health => each("здоровье", &|f| f.max_hp, t.reward_health, false),
        R::Reach => each("радиус", &|f| f.radius, t.boost_reach, true),
        R::Speed => each("скорость", &|f| f.speed, t.boost_speed, true),
        R::Insight => each("очки", &|f| i32::from(f.points), 1, true),
        R::Quicker => {
            if after.quick != before.quick + 1 {
                bad.push(format!("«быстрее» {} → {}", before.quick, after.quick));
            }
        }
        R::Repair => {
            let want = (before.work_hp + t.reward_repair).min(before.work_max);
            if after.work_hp != want || after.work_fire != 0 {
                bad.push(format!("здоровье работы {} → {}, а должно быть {want}, огонь {}", before.work_hp, after.work_hp, after.work_fire));
            }
        }
        R::Mending => {
            if after.squad.iter().any(|f| after.seat.is_none_or(|k| k == f.slot) && (f.fallen || f.hp != f.max_hp)) {
                bad.push("после «Лечения отряда» не все карты здоровы".to_string());
            }
        }
        R::LandPick => {
            if after.land_picks != before.land_picks.saturating_add(1) && after.land_picks <= before.land_picks {
                bad.push(format!("земель к расстановке {} → {}", before.land_picks, after.land_picks));
            }
        }
        R::WorkArmor => {
            if after.work_armor != before.work_armor + 1 {
                bad.push(format!("броня работы {} → {}", before.work_armor, after.work_armor));
            }
        }
        R::WorkShield => {
            let want = item_value(&t, Item::WorkShield);
            if i32::from(after.mods.work_shield) - i32::from(before.mods.work_shield) != want {
                bad.push(format!("щит работы {} → {}, обещано +{want}", before.mods.work_shield, after.mods.work_shield));
            }
        }
    }
    for m in bad {
        c.err("reward.effect", format!("{reward:?}: {m}"));
    }
    let promised = match reward {
        R::Damage => t.boost_damage,
        R::Armor => t.boost_armor,
        R::Health => t.reward_health,
        R::Reach => t.boost_reach,
        R::Speed => t.boost_speed,
        R::Repair => t.reward_repair,
        _ => 1,
    };
    if promised == 0 {
        c.warn("reward.dead", format!("{reward:?}: по числам баланса награда ничего не прибавляет"));
    }
}
