//! Протокол боя: запись партии для автоматической проверки (`audit.rs`).
//!
//! Записывающий ([`Recorder`]) сидит рядом с движком: страница, сервер или бот
//! отдают ему то же, что отдают движку, и то, что движок вернул. Он ничего не
//! подсказывает движку и ход игры не меняет. Записи идут по порядку: событие
//! шага, разбор его расчёта ([`Body::Calc`]), раз в секунду — снимок состояния,
//! вокруг каждой команды между волнами — снимки «до» и «после».
//!
//! Чтобы проверка не повторяла ошибку движка, в начале партии записываются
//! входные числа ([`Tables`]): броня вредителей, числа предметов и усилений.
//! Проверка считает ожидаемое по ним сама, а не вызывает код движка.

use serde::{Deserialize, Serialize};

use crate::shop::{Item, Mods};
use crate::trace::Calc;
use crate::upgrades::Up;
use crate::{Action, Boost, Command, Event, Input, Phase, PestKind, Side, State};

/// Версия формата записей: растёт, когда меняется их смысл.
pub const VERSION: u8 = 1;
/// Снимок состояния каждые столько шагов (одна секунда).
pub const SNAPSHOT_EVERY: u32 = crate::STEPS_PER_SECOND;
/// Прицел пишется заново, когда сдвинулся больше чем на столько (тысячных клетки).
pub const AIM_MOVE: i32 = 800;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Rec {
    pub wave: u8,
    pub tick: u32,
    #[serde(flatten)]
    pub body: Body,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "kind", content = "data")]
pub enum Body {
    /// Начало партии: кто в отряде и числа, по которым проверка считает сама.
    Start(Start),
    /// Начало волны: расписание вредителей.
    WaveBegin { spawns: Vec<SpawnInfo>, event: Option<String> },
    /// Изменение ввода игрока (как в записи для переигровки).
    Input {
        held: u8,
        pressed: u8,
        aim_x: i32,
        aim_y: i32,
        auto: bool,
        /// Клавиша `R` оружия в этот шаг (см. `Input::drop`).
        #[serde(default)]
        drop: u8,
    },
    /// Событие движка как есть.
    Ev(Event),
    /// Разбор расчёта урона или лечения (только при `State::trace`).
    Calc(Calc),
    /// Состояние раз в секунду и на границах волны.
    Snap(Snap),
    /// Выстрел появился.
    ShotMade(ShotInfo),
    /// Выстрел пропал: `reason` — `hit`, `burst`, `range`, `wall`.
    ShotGone { id: u32, reason: String },
    /// Команда между волнами: состояние до и после.
    Cmd { cmd: Command, ok: bool, refusal: Option<String>, before: Box<Snap>, after: Box<Snap> },
    /// Конец волны.
    WaveEnd { phase: Phase, ticks: u32 },
    /// Со страницы: время кадров и потерянный ввод (`page.rs` на странице).
    Page(PageStats),
}

/// Что страница присылает вместе с записью нажатий, когда у партии включён протокол.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PageStats {
    pub frames: u32,
    pub avg_ms: f32,
    pub p95_ms: f32,
    pub slow_frames: u32,
    pub wasm: String,
    /// Хеш состояния раз в секунду со страницы (`digest`): сервер сверяет со своим.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub hashes: Vec<String>,
    /// Заполняет сервер: итог страницы и сервера разошёлся.
    pub mismatch: bool,
    pub browser_work_hp: i32,
    pub server_work_hp: i32,
    /// Заполняет сервер: шаг, на котором хеш страницы впервые разошёлся с серверным.
    pub diverged_at: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Start {
    pub version: u8,
    pub seed: String,
    pub hard: bool,
    pub endless: bool,
    /// Разбор расчёта в потоке событий включён.
    pub trace: bool,
    pub waves: u8,
    pub squad: Vec<FighterSnap>,
    pub tables: Tables,
}

/// Входные числа для проверки: из `Balance`, а не из расчёта движка.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Tables {
    pub pest_armor: Vec<(PestKind, i32)>,
    pub moth_net: i32,
    pub mouse_bane: i32,
    pub sponge: i32,
    pub armor_all: i32,
    pub health_all: i32,
    pub damage_all: i32,
    pub work_armor: i32,
    pub boost_damage: i32,
    pub boost_armor: i32,
    pub boost_speed: i32,
    pub boost_reach: i32,
    pub special_percent: i32,
    pub charge_max: i32,
    pub charge_boost: i32,
    pub mending_percent: i32,
    pub rank_max: i32,
    /// Сколько добавляет каждый предмет «Магазина» (одно число из `Balance::items`).
    pub items: Vec<(Item, i32)>,
    pub reward_repair: i32,
    pub reward_health: i32,
    pub upgrades: Vec<UpInfo>,
    /// «Продать»: сколько процентов цены возвращается.
    pub sell_percent: i32,
    pub prices: Vec<(Item, i32)>,
    pub more_price: i32,
    pub more_step: i32,
    pub retake_price: i32,
    pub retake_step: i32,
    pub replace_price: i32,
    pub remove_max: i32,
    /// Свойства выстрела каждой карты (общие числа с её сборкой).
    pub shots: Vec<ShotNums>,
    /// Оружие включено: события выстрела (цепь, взрыв, возврат) могут идти от него, а не от карты.
    #[serde(default)]
    pub weapons_on: bool,
    /// Наибольший прыжок разряда оружия (первый — от карты до цели, дальше между вредителями).
    #[serde(default)]
    pub weapon_chain_reach: i32,
    /// Радиусы взрывов оружия: горшки на трёх уровнях, мины.
    #[serde(default)]
    pub weapon_blasts: Vec<i32>,
}

/// Свойства выстрела одной карты, как их считает проверка из входных чисел.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ShotNums {
    pub chain_jumps: i32,
    pub chain_radius: i32,
    pub chain_percent: i32,
    pub blast_radius: i32,
    pub blast_percent: i32,
    pub split: i32,
    pub split_percent: i32,
    pub boomerang: i32,
    pub bounces: i32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpInfo {
    pub up: Up,
    pub step: i32,
    pub unit: String,
    pub max_rank: u8,
    pub ability: Option<Action>,
    /// С какого уровня обороны открывается.
    pub unlock: u8,
    /// Что нужно взять до него (если порядок включён).
    pub requires: Option<Up>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpawnInfo {
    pub at: u32,
    pub kind: PestKind,
    pub side: Side,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FighterSnap {
    pub slot: u8,
    pub hp: i32,
    pub max_hp: i32,
    pub hit: i32,
    pub radius: i32,
    pub period: u16,
    pub speed: i32,
    pub armor: i32,
    pub spell_defence: i32,
    pub shield: i32,
    pub guard: i32,
    pub fallen: bool,
    pub x: i32,
    pub y: i32,
    pub points: u8,
    pub level: u8,
    pub actions: [Action; 3],
    pub ready: [u16; 3],
    pub ups: Vec<Up>,
    /// Улучшения, которые карте сейчас предлагают.
    #[serde(default)]
    pub menu: Vec<Up>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PestSnap {
    pub id: u32,
    pub kind: PestKind,
    pub hp: i32,
    pub max_hp: i32,
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Snap {
    /// Совместная партия: место, чья экономика в снимке (в команде места); вне команды — `None` и суммы по местам.
    #[serde(default)]
    pub seat: Option<u8>,
    #[serde(default)]
    pub coop: bool,
    pub phase: Phase,
    pub work_hp: i32,
    pub work_max: i32,
    pub work_armor: i32,
    pub work_fire: u8,
    pub dust: i32,
    pub dust_earned: i32,
    pub charge: u16,
    pub xp: u16,
    pub streak: u16,
    pub free_points: u8,
    pub land_picks: u8,
    /// Сколько раз взята награда «быстрее».
    pub quick: u8,
    pub squad: Vec<FighterSnap>,
    pub pests: Vec<PestSnap>,
    pub shots: u16,
    pub boosts: Vec<Boost>,
    pub bought: Vec<Item>,
    pub mods: Mods,
    /// Предложенные награды и предметы «Магазина» (между волнами).
    #[serde(default)]
    pub offer: Vec<crate::Reward>,
    #[serde(default)]
    pub shop: Vec<Item>,
    /// Свойства выстрела каждой карты сейчас: после «Заменить» у места другая карта и другая сборка.
    #[serde(default)]
    pub builds: Vec<ShotNums>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShotInfo {
    pub id: u32,
    pub slot: u8,
    pub x: i32,
    pub y: i32,
    pub damage: i32,
    pub area: i32,
    pub pierce: u8,
    pub left: u16,
    pub slow: u16,
    pub frag: bool,
    /// После первого попадания поворачивает назад: может попасть дважды.
    pub boomerang: bool,
}

pub fn fighter_snap(f: &crate::Fighter) -> FighterSnap {
    FighterSnap {
        slot: f.slot,
        hp: f.hp,
        max_hp: f.max_hp,
        hit: f.hit,
        radius: f.radius,
        period: f.period,
        speed: f.speed,
        armor: f.armor,
        spell_defence: f.spell_defence,
        shield: f.shield,
        guard: f.guard,
        fallen: f.fallen,
        x: f.x,
        y: f.y,
        points: f.points,
        level: f.card.level,
        actions: f.actions,
        ready: f.ready,
        ups: f.ups.clone(),
        menu: f.menu.clone(),
    }
}

/// Число экономики: в совместной партии вне команды места — сумма мест, иначе поля `State`.
fn total(s: &State, of: impl Fn(&crate::coop::Econ) -> i32, own: i32) -> i32 {
    if s.players.is_empty() || s.seat.is_some() { own } else { s.players.iter().map(of).sum() }
}

pub fn snap(s: &State) -> Snap {
    Snap {
        seat: s.seat,
        coop: !s.players.is_empty(),
        phase: s.phase,
        work_hp: s.work.hp,
        work_max: s.work.max_hp,
        work_armor: s.work.armor,
        work_fire: s.work.fire,
        dust: total(s, |e| e.dust, s.dust),
        dust_earned: total(s, |e| e.dust_earned, s.dust_earned),
        charge: s.charge,
        xp: s.xp,
        streak: s.streak,
        free_points: s.free_points,
        land_picks: s.land_picks,
        quick: s.quick,
        squad: s.squad.iter().map(fighter_snap).collect(),
        pests: s
            .pests
            .iter()
            .map(|p| PestSnap { id: p.id, kind: p.kind, hp: p.hp, max_hp: p.max_hp, x: p.x, y: p.y })
            .collect(),
        shots: s.shots.len().min(65535) as u16,
        boosts: s.boosts.clone(),
        bought: s.bought.clone(),
        mods: s.mods.clone(),
        offer: s.offer.clone(),
        shop: s.shop.clone(),
        builds: shot_nums(s),
    }
}

/// Число, которое прибавляет предмет, из чисел баланса.
fn item_values(b: &crate::balance::Balance) -> Vec<(Item, i32)> {
    let it = &b.items;
    crate::shop::ALL
        .iter()
        .map(|&i| {
            let v = match i {
                Item::ArmorAll => it.armor_all,
                Item::HealthAll => it.health_all,
                Item::DamageAll => it.damage_all,
                Item::HelperReach => it.helper_reach,
                Item::HelperArmor => it.helper_armor,
                Item::HeroSpeed => it.hero_speed,
                Item::HeroHealth => it.hero_health,
                Item::WorkShield => it.work_shield,
                Item::WorkArmor => it.work_armor,
                Item::StillGuard => it.still_guard,
                Item::ShieldLonger => it.shield_longer,
                Item::HealMore => it.heal_more,
                Item::AreaWider => it.area_wider,
                Item::SlowLonger => it.slow_longer,
                Item::Quicker => 1,
                Item::ExtraLand => it.extra_land,
                Item::MothNet => it.moth_net,
                Item::MouseBane => it.mouse_bane,
                Item::Sponge => it.sponge,
                Item::Curtain => it.curtain,
                Item::CatBell => it.cat_bell,
                Item::Thorns => it.thorns,
                Item::DustMagnet => it.dust_magnet,
                Item::Pierce => it.pierce,
            };
            (i, v)
        })
        .collect()
}

/// Свойства выстрела каждой карты отряда: общие числа способностей с её сборкой.
pub fn shot_nums(s: &State) -> Vec<ShotNums> {
    s.squad
        .iter()
        .map(|f| {
            let mut ab = s.balance.abilities.clone();
            crate::shot_build::apply(&mut ab, &f.card.shot);
            ShotNums {
                chain_jumps: ab.shot_chain_jumps,
                chain_radius: ab.shot_chain_radius,
                chain_percent: ab.shot_chain_percent,
                blast_radius: ab.shot_blast_radius,
                blast_percent: ab.shot_blast_percent,
                split: ab.shot_split,
                split_percent: ab.shot_split_percent,
                boomerang: ab.shot_boomerang,
                bounces: ab.shot_bounces,
            }
        })
        .collect()
}

pub fn tables(s: &State) -> Tables {
    let b = &s.balance;
    let kinds = [
        PestKind::Mouse,
        PestKind::Moth,
        PestKind::Damp,
        PestKind::Sunbeam,
        PestKind::Cat,
        PestKind::Thief,
        PestKind::Alpha,
        PestKind::Queen,
        PestKind::SunBoss,
        PestKind::FireBeam,
    ];
    Tables {
        pest_armor: kinds.iter().map(|&k| (k, b.pest(k).armor)).collect(),
        moth_net: b.items.moth_net,
        mouse_bane: b.items.mouse_bane,
        sponge: b.items.sponge,
        armor_all: b.items.armor_all,
        health_all: b.items.health_all,
        damage_all: b.items.damage_all,
        work_armor: b.items.work_armor,
        boost_damage: b.rewards.damage,
        boost_armor: b.rewards.armor,
        boost_speed: b.rewards.speed,
        boost_reach: b.rewards.reach,
        special_percent: crate::SPECIAL_DAMAGE_PERCENT,
        charge_max: i32::from(crate::CHARGE_MAX),
        charge_boost: i32::from(crate::CHARGE_MAX) / 2,
        mending_percent: 40,
        rank_max: b.upgrades.rank_max,
        items: item_values(b),
        reward_repair: b.rewards.repair,
        reward_health: b.rewards.health,
        upgrades: crate::upgrades::info(b)
            .into_iter()
            .map(|i| UpInfo { up: i.id, step: i.step, unit: i.unit.to_string(), max_rank: i.max_rank, ability: i.ability, unlock: i.unlock, requires: i.requires })
            .collect(),
        sell_percent: b.effects.sell_percent.clamp(0, 100),
        prices: crate::shop::ALL.iter().map(|&i| (i, b.price(i))).collect(),
        more_price: b.effects.more_price,
        more_step: b.effects.more_step,
        retake_price: b.effects.retake_price,
        retake_step: b.effects.retake_step,
        replace_price: b.economy.replace_price,
        remove_max: b.effects.remove_max,
        shots: shot_nums(s),
        weapons_on: b.weapons.on != 0,
        weapon_chain_reach: b.weapons.chain_reach.max(b.weapons.chain_radius),
        weapon_blasts: {
            let w = &b.weapons;
            let mut v: Vec<i32> = (0..3).map(|up| w.pots_radius + w.pots_radius_step * up).collect();
            v.extend([w.mines_radius, w.mines_radius * 140 / 100]);
            v
        },
    }
}

/// Короткий отпечаток состояния: одинаков у страницы и сервера, пока они играют
/// одну и ту же партию. Считается по числам, а не по тексту, чтобы не зависеть от
/// порядка полей в JSON.
pub fn digest(s: &State) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut put = |v: i64| {
        for b in v.to_le_bytes() {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
    };
    put(i64::from(s.tick));
    put(i64::from(s.work.hp));
    put(i64::from(s.work.fire));
    put(i64::from(s.dust));
    put(i64::from(s.charge));
    put(i64::from(s.xp));
    for f in &s.squad {
        for v in [f.hp, f.x, f.y, f.shield, i32::from(f.fallen)] {
            put(i64::from(v));
        }
    }
    for p in &s.pests {
        for v in [p.id as i32, p.kind as i32, p.hp, p.x, p.y] {
            put(i64::from(v));
        }
    }
    put(s.shots.len() as i64);
    put(s.drops.len() as i64);
    // Оружие входит в отпечаток, только когда оно есть: у партий без него отпечатки прежние.
    for f in &s.squad {
        for w in &f.weapons {
            for v in [w.kind as i64, i64::from(w.level), i64::from(w.charges), i64::from(w.lent), i64::from(w.wait)] {
                put(v);
            }
        }
    }
    for d in &s.weapon_drops {
        for v in [i64::from(d.id), d.kind as i64, i64::from(d.x), i64::from(d.y), i64::from(d.left)] {
            put(v);
        }
    }
    for m in &s.mines {
        for v in [i64::from(m.id), i64::from(m.x), i64::from(m.y), i64::from(m.left)] {
            put(v);
        }
    }
    for f in &s.fires {
        for v in [i64::from(f.id), i64::from(f.x), i64::from(f.y), i64::from(f.left)] {
            put(v);
        }
    }
    h
}

#[derive(Clone, Debug)]
struct ShotMemo {
    left: u16,
    pierce: u8,
    area: i32,
}

/// Пишет протокол. Живёт на одну волну или на всю партию: при смене волны
/// достаточно звать [`Recorder::wave_begin`] снова.
#[derive(Debug, Default)]
pub struct Recorder {
    pub recs: Vec<Rec>,
    wave: u8,
    shots: Vec<(u32, ShotMemo)>,
    last: Option<Input>,
    /// Отпечаток состояния каждую секунду боя, по порядку: сервер сверяет его со страницей.
    pub digests: Vec<u64>,
}

impl Recorder {
    pub fn new() -> Recorder {
        Recorder::default()
    }

    fn push(&mut self, tick: u32, body: Body) {
        self.recs.push(Rec { wave: self.wave, tick, body });
    }

    /// Начало партии: состояние сразу после `new_game`.
    pub fn start(&mut self, s: &State) {
        self.wave = s.wave;
        let st = Start {
            version: VERSION,
            seed: s.seed.to_string(),
            hard: s.hard,
            endless: s.endless,
            trace: s.trace,
            waves: s.waves,
            squad: s.squad.iter().map(fighter_snap).collect(),
            tables: tables(s),
        };
        self.push(0, Body::Start(st));
        self.push(0, Body::Snap(snap(s)));
    }

    /// Волна началась: `s` — состояние после `begin_wave`.
    pub fn wave_begin(&mut self, s: &State, ev: &[Event]) {
        self.wave = s.wave;
        self.last = None;
        self.shots.clear();
        self.digests.clear();
        let spawns = s.spawns.iter().map(|sp| SpawnInfo { at: sp.at, kind: sp.kind, side: sp.side }).collect();
        self.push(0, Body::WaveBegin { spawns, event: s.wave_event.as_ref().map(|e| format!("{:?}", e.kind)) });
        for e in ev {
            self.event(0, e);
        }
        self.push(0, Body::Snap(snap(s)));
    }

    fn event(&mut self, tick: u32, e: &Event) {
        match e {
            Event::Calc(c) => self.push(tick, Body::Calc(c.clone())),
            other => self.push(tick, Body::Ev(other.clone())),
        }
    }

    /// Шаг сыгран: `input` — что отдали движку, `s` — состояние после, `ev` — события.
    pub fn step(&mut self, input: &Input, s: &State, ev: &[Event]) {
        let tick = s.tick;
        // Мышь двигается каждый шаг: прицел пишется, когда ушёл заметно.
        let changed = self.last.is_none_or(|l| {
            l.held != input.held
                || l.auto != input.auto
                || input.pressed != 0
                || input.drop != 0
                || (l.aim_x - input.aim_x).abs() + (l.aim_y - input.aim_y).abs() > AIM_MOVE
        });
        if changed {
            self.push(tick, Body::Input { held: input.held, pressed: input.pressed, aim_x: input.aim_x, aim_y: input.aim_y, auto: input.auto, drop: input.drop });
            self.last = Some(*input);
        }
        // Появившиеся выстрелы пишутся до событий шага, пропавшие — после: так
        // попадание всегда идёт между «появился» и «пропал».
        self.shots_made(s);
        for e in ev {
            self.event(tick, e);
        }
        self.shots_gone(s, ev);
        if s.phase != Phase::Fighting {
            self.push(tick, Body::Snap(snap(s)));
            self.push(tick, Body::WaveEnd { phase: s.phase, ticks: tick });
        } else if tick.is_multiple_of(SNAPSHOT_EVERY) {
            self.digests.push(digest(s));
            self.push(tick, Body::Snap(snap(s)));
        } else if ev.iter().any(|e| matches!(e, Event::BoostTaken { .. } | Event::Fell { .. })) {
            // Раз в секунду и сразу после того, что меняет числа карт посреди секунды:
            // тогда у урона всегда есть снимок «до» и «после».
            self.push(tick, Body::Snap(snap(s)));
        }
    }

    fn shots_made(&mut self, s: &State) {
        for sh in &s.shots {
            if !self.shots.iter().any(|(id, _)| *id == sh.id) {
                let boomerang = crate::shooter_abilities(s, sh.slot as usize).shot_boomerang > 0 || crate::weapons::is_boomerang(sh);
                let info = ShotInfo { id: sh.id, slot: sh.slot, x: sh.x, y: sh.y, damage: sh.damage, area: sh.area, pierce: sh.pierce, left: sh.left, slow: sh.slow, frag: sh.frag, boomerang };
                self.push(s.tick, Body::ShotMade(info));
                self.shots.push((sh.id, ShotMemo { left: sh.left, pierce: sh.pierce, area: sh.area }));
            }
        }
    }

    fn shots_gone(&mut self, s: &State, ev: &[Event]) {
        let tick = s.tick;
        let gone: Vec<(u32, ShotMemo)> = self.shots.iter().filter(|(id, _)| !s.shots.iter().any(|x| x.id == *id)).cloned().collect();
        for (id, memo) in gone {
            let hit = ev.iter().any(|e| matches!(e, Event::Calc(c) if c.src == Some(crate::trace::Src::Shot(id))));
            let reason = if memo.area > 0 && memo.left <= 1 {
                "burst"
            } else if hit && memo.pierce == 0 {
                "hit"
            } else if memo.left <= 1 {
                "range"
            } else {
                "wall"
            };
            self.push(tick, Body::ShotGone { id, reason: reason.to_string() });
        }
        // Память о выстрелах: что осталось после шага.
        self.shots = s.shots.iter().map(|x| (x.id, ShotMemo { left: x.left, pierce: x.pierce, area: x.area })).collect();
    }

    /// Команда между волнами. `before` — состояние до неё, `after` — результат.
    pub fn command(&mut self, before: &State, cmd: &Command, after: Result<(&State, &[Event]), &str>) {
        self.wave = before.wave;
        let tick = before.tick;
        match after {
            Ok((s, ev)) => {
                for e in ev {
                    self.event(tick, e);
                }
                self.push(tick, Body::Cmd { cmd: cmd.clone(), ok: true, refusal: None, before: Box::new(snap(before)), after: Box::new(snap(s)) });
            }
            Err(why) => {
                self.push(tick, Body::Cmd { cmd: cmd.clone(), ok: false, refusal: Some(why.to_string()), before: Box::new(snap(before)), after: Box::new(snap(before)) });
            }
        }
    }

    pub fn page(&mut self, wave: u8, stats: PageStats) {
        self.wave = wave;
        self.push(0, Body::Page(stats));
    }

    pub fn take(&mut self) -> Vec<Rec> {
        std::mem::take(&mut self.recs)
    }
}

/// Сыграть партию ботом с протоколом. Те же решения, что у `bot::run_with`.
pub fn play_bot(setup: &crate::Setup, profile: crate::bot::Profile) -> (State, Vec<Rec>) {
    play_bot_with(setup, profile, |_| {})
}

/// То же, но `prep` может подготовить партию до первой волны (например, выдать
/// карте улучшение, чтобы проверить его в полной игре).
pub fn play_bot_with(setup: &crate::Setup, profile: crate::bot::Profile, prep: impl FnOnce(&mut State)) -> (State, Vec<Rec>) {
    play_bot_inner(setup, profile, false, prep)
}

/// То же, но между волнами бот ещё и нажимает необычные команды (другие варианты, убрать,
/// продать, вернуть очко, заменить, редкие земли): чтобы протокол видел и их.
pub fn play_bot_exercising(setup: &crate::Setup, profile: crate::bot::Profile) -> (State, Vec<Rec>) {
    play_bot_inner(setup, profile, true, |_| {})
}

fn play_bot_inner(setup: &crate::Setup, profile: crate::bot::Profile, exercise: bool, prep: impl FnOnce(&mut State)) -> (State, Vec<Rec>) {
    let mut setup = setup.clone();
    setup.trace = true;
    let mut s = crate::new_game(&setup);
    prep(&mut s);
    let mut rec = Recorder::new();
    rec.start(&s);
    loop {
        match s.phase {
            Phase::Ready => {
                if exercise {
                    s = crate::bot::exercise_before(s, &mut rec);
                }
                s = crate::bot::between_coop_recorded(s, profile, &mut rec);
                if exercise {
                    s = crate::bot::exercise_after(s, &mut rec);
                }
                let (next, ev) = crate::begin_wave(s);
                rec.wave_begin(&next, &ev);
                s = next;
                if s.phase != Phase::Fighting {
                    break;
                }
            }
            Phase::Fighting => {
                let (i, next, ev) = if s.players.is_empty() {
                    let i = crate::bot::input(&s);
                    let (next, ev) = crate::step(s, &i);
                    (i, next, ev)
                } else {
                    let inputs: Vec<Input> = (0..s.squad.len()).map(|k| crate::bot::input_for(&s, k)).collect();
                    let (next, ev) = crate::step_coop(s, &inputs);
                    (inputs[0], next, ev)
                };
                rec.step(&i, &next, &ev);
                s = next;
                if s.tick >= crate::replay::MAX_WAVE_STEPS {
                    break;
                }
            }
            Phase::Won | Phase::Lost => break,
        }
    }
    (s, rec.take())
}
