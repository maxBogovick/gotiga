//! Оружие (TASKS-DEFENCE-WEAPONS.md): подбирается с пола, стреляет само, кончается.
//!
//! Всё за числом `weapons.on` (0 — выключено): пока оно ноль, игра и золотой снимок прежние.
//!
//! Правила:
//! - оружие стреляет только у карты, которой управляет игрок; её обычный удар при этом
//!   заменён (см. `fighters_strike`);
//! - цель — вредитель, ближайший к точке мыши, если он в пределах дальности оружия;
//! - выпадение считается от хеша `(зерно, номер вредителя, шаг)`, а не от общего случая:
//!   ход волны от этого не сдвигается;
//! - снарядные оружия (арбалет, дробовик, бумеранг, посох, горшки) делают обычные `Shot`
//!   с кодом оружия в `Shot::weapon`; остальные бьют сразу (молния, лазер, огнемёт, таран)
//!   или оставляют на полу предмет (мины, лужи огня).

use serde::{Deserialize, Serialize};

use crate::{clamp_room, dist, dist2, hurt_pest, rng, Event, Input, Pest, PestKind, Shot, ShotFxKind, Src, State, Who};

/// Уровней у оружия три: обычное, улучшенное, предельное.
pub const LEVEL_MAX: u8 = 3;

/// Не больше стольких предметов оружия лежит на полу: лишнее исчезает, старое первым.
const DROPS_MAX: usize = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum WeaponKind {
    /// Быстрый болт в сторону цели, пробивает цепочку.
    Crossbow,
    /// Веер осколков: вплотную смертелен, издали слаб.
    Shotgun,
    /// Летит вперёд и возвращается, бьёт туда и обратно.
    Boomerang,
    /// Замедляющий выстрел; замороженных бьёт сильнее.
    IceStaff,
    /// Разряд перескакивает с вредителя на вредителя.
    ChainLightning,
    /// Бросок навесом: взрыв и горящая лужа на полу.
    FirePots,
    /// Луч по цели, греется на одной цели.
    Laser,
    /// Мина на полу: взрыв, когда подходит вредитель.
    Mines,
    /// Конус огня перед картой.
    Flamethrower,
    /// Рывок карты сквозь вредителей с отбрасыванием.
    Ram,
    /// Втягивает вредителей в кучу, пыль и оружие с пола тянет к карте.
    Magnet,
}

pub const KINDS: [WeaponKind; 11] = [
    WeaponKind::Crossbow,
    WeaponKind::Shotgun,
    WeaponKind::Boomerang,
    WeaponKind::IceStaff,
    WeaponKind::ChainLightning,
    WeaponKind::FirePots,
    WeaponKind::Laser,
    WeaponKind::Mines,
    WeaponKind::Flamethrower,
    WeaponKind::Ram,
    WeaponKind::Magnet,
];

impl WeaponKind {
    fn index(self) -> u8 {
        KINDS.iter().position(|k| *k == self).unwrap_or(0) as u8
    }

    fn fiery(self) -> bool {
        matches!(self, WeaponKind::FirePots | WeaponKind::Flamethrower)
    }
}

/// Код оружия и уровня для `Shot::weapon`; 0 — выстрел не из оружия.
pub fn code(kind: WeaponKind, level: u8) -> u8 {
    (kind.index() + 1) * 4 + level.min(LEVEL_MAX)
}

pub fn decode(code: u8) -> Option<(WeaponKind, u8)> {
    if code < 4 {
        return None;
    }
    KINDS.get(usize::from(code / 4 - 1)).map(|k| (*k, code % 4))
}

/// Что оружие этого вида сделало за партию: для «Итога партии».
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Tally {
    pub kind: WeaponKind,
    /// Урон вредителям (до брони не считается: сколько здоровья отнято).
    pub damage: u32,
    /// Сколько вредителей добито этим оружием.
    pub kills: u32,
    /// Сколько выстрелов.
    pub fired: u32,
    /// Сколько раз подобрано с пола.
    pub taken: u16,
}

fn tally(s: &mut State, kind: WeaponKind) -> &mut Tally {
    if let Some(i) = s.weapon_tally.iter().position(|t| t.kind == kind) {
        return &mut s.weapon_tally[i];
    }
    s.weapon_tally.push(Tally { kind, damage: 0, kills: 0, fired: 0, taken: 0 });
    s.weapon_tally.last_mut().expect("только что добавлено")
}

/// Урон оружия вредителю `j` и запись в итог: сколько здоровья отнято и добит ли он.
pub(crate) fn strike(s: &mut State, j: usize, kind: WeaponKind, slot: u8, amount: i32, src: Src, ev: &mut Vec<Event>) {
    let before = s.pests[j].hp;
    hurt_pest(&mut s.pests[j], crate::coop::owner_mods(&s.mods, &s.players, s.seat, usize::from(slot)), &s.balance, Who::Fighter(slot), amount, true, src, s.trace, ev);
    credit(s, kind, before, s.pests[j].hp);
}

/// Записать в итог урон оружия: было и стало здоровья вредителя.
pub(crate) fn credit(s: &mut State, kind: WeaponKind, before: i32, after: i32) {
    if before <= 0 {
        return;
    }
    let t = tally(s, kind);
    t.damage = t.damage.saturating_add((before - after.max(0)).max(0) as u32);
    if after <= 0 {
        t.kills += 1;
    }
}

/// Оружие в слоте карты.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Held {
    pub kind: WeaponKind,
    pub level: u8,
    /// Сколько раз ещё выстрелит. У купленного не тратится.
    pub charges: u16,
    /// Сколько зарядов у нового такого оружия: страница по нему рисует полоску.
    #[serde(default, skip_serializing_if = "is_zero16")]
    pub full: u16,
    #[serde(default, skip_serializing_if = "is_false")]
    pub bought: bool,
    /// Шагов до следующего выстрела.
    #[serde(default, skip_serializing_if = "is_zero16")]
    pub wait: u16,
    /// Лазер: сколько выстрелов подряд на одной цели.
    #[serde(default, skip_serializing_if = "is_zero16")]
    pub heat: u16,
    /// Лазер: на какой цели грелся.
    #[serde(default, skip_serializing_if = "is_zero32")]
    pub aim: u32,
    /// Сколько пыли заплачено за купленное: по нему считается возврат при продаже.
    #[serde(default, skip_serializing_if = "is_zero16")]
    pub paid: u16,
    /// Уровни на эту волну от такого же оружия с пола: купленное в слоте становится улучшенным до конца волны.
    #[serde(default, skip_serializing_if = "is_zero8")]
    pub lent: u8,
}

/// Оружие на полу.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeaponDrop {
    pub id: u32,
    pub x: i32,
    pub y: i32,
    pub kind: WeaponKind,
    pub level: u8,
    pub charges: u16,
    /// Шагов до исчезновения.
    pub left: u16,
    /// Шагов, пока подобрать нельзя (только что выброшено).
    #[serde(default, skip_serializing_if = "is_zero16")]
    pub hold: u16,
}

/// Горящая лужа от огненных горшков.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Fire {
    pub id: u32,
    pub x: i32,
    pub y: i32,
    pub r: i32,
    pub left: u16,
    pub every: u16,
    pub damage: i32,
    pub slot: u8,
}

/// Мина на полу.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Mine {
    pub id: u32,
    pub x: i32,
    pub y: i32,
    pub left: u16,
    pub damage: i32,
    pub area: i32,
    pub slot: u8,
}

fn is_false(v: &bool) -> bool {
    !*v
}

fn is_zero16(v: &u16) -> bool {
    *v == 0
}

fn is_zero32(v: &u32) -> bool {
    *v == 0
}

fn is_zero8(v: &u8) -> bool {
    *v == 0
}

/// Уровень, по которому оружие стреляет сейчас: свой плюс данный на волну.
fn level_of(h: &Held) -> u8 {
    (h.level + h.lent).min(LEVEL_MAX)
}

fn on(s: &State) -> bool {
    s.balance.weapons.on != 0
}

/// Слотов оружия у карты `c`: свои, если заданы у карты, иначе общее число.
pub fn slots(s: &State, c: usize) -> usize {
    let own = s.squad.get(c).map_or(0, |f| f.card.weapon_slots);
    let n = if own > 0 { i32::from(own) } else { s.balance.weapons.slots };
    n.clamp(1, 4) as usize
}

/// С какой волны вид может выпасть.
fn from_wave(s: &State, kind: WeaponKind) -> i32 {
    let w = &s.balance.weapons;
    match kind {
        WeaponKind::Crossbow => w.crossbow_from,
        WeaponKind::Shotgun => w.shotgun_from,
        WeaponKind::Boomerang => w.boomerang_from,
        WeaponKind::IceStaff => w.ice_from,
        WeaponKind::ChainLightning => w.chain_from,
        WeaponKind::FirePots => w.pots_from,
        WeaponKind::Laser => w.laser_from,
        WeaponKind::Mines => w.mines_from,
        WeaponKind::Flamethrower => w.flame_from,
        WeaponKind::Ram => w.ram_from,
        WeaponKind::Magnet => w.magnet_from,
    }
}

/// Какие виды сейчас могут выпасть: у каждого есть своя волна, с которой он в игре.
fn pool(s: &State) -> Vec<WeaponKind> {
    let wave = i32::from(s.wave);
    KINDS.into_iter().filter(|k| wave >= from_wave(s, *k)).collect()
}

/// Заряды нового оружия этого вида.
pub fn full_charges(s: &State, kind: WeaponKind) -> u16 {
    let w = &s.balance.weapons;
    match kind {
        WeaponKind::Crossbow => w.crossbow_charges,
        WeaponKind::Shotgun => w.shotgun_charges,
        WeaponKind::Boomerang => w.boomerang_charges,
        WeaponKind::IceStaff => w.ice_charges,
        WeaponKind::ChainLightning => w.chain_charges,
        WeaponKind::FirePots => w.pots_charges,
        WeaponKind::Laser => w.laser_charges,
        WeaponKind::Mines => w.mines_charges,
        WeaponKind::Flamethrower => w.flame_charges,
        WeaponKind::Ram => w.ram_charges,
        WeaponKind::Magnet => w.magnet_charges,
    }
    .clamp(1, 65535) as u16
}

fn period(s: &State, kind: WeaponKind) -> u16 {
    let w = &s.balance.weapons;
    match kind {
        WeaponKind::Crossbow => w.crossbow_period,
        WeaponKind::Shotgun => w.shotgun_period,
        WeaponKind::Boomerang => w.boomerang_period,
        WeaponKind::IceStaff => w.ice_period,
        WeaponKind::ChainLightning => w.chain_period,
        WeaponKind::FirePots => w.pots_period,
        WeaponKind::Laser => w.laser_period,
        WeaponKind::Mines => w.mines_period,
        WeaponKind::Flamethrower => w.flame_period,
        WeaponKind::Ram => w.ram_period,
        WeaponKind::Magnet => w.magnet_period,
    }
    .clamp(1, 65535) as u16
}

/// Урон одного удара оружия: удар карты × процент оружия × прибавка за уровень × доля купленного.
/// Одна формула для боя (`fire`) и для чисел в «Подготовке» (`numbers`).
fn strike_damage(w: &crate::balance::WeaponsBalance, hit: i32, pct: i32, level: u8, bought: bool) -> i32 {
    let up = i32::from(level.clamp(1, LEVEL_MAX)) - 1;
    // Купленное бьёт слабее найденного: оно не кончается и всегда под рукой.
    let own = if bought { w.bought_percent } else { 100 };
    (hit * (pct * (100 + w.level_damage * up) / 100) / 100 * own / 100).max(1)
}

/// Сколько снарядов даёт один выстрел: осколки дробовика, два бумеранга на предельном уровне, две мины со второго.
fn copies(w: &crate::balance::WeaponsBalance, kind: WeaponKind, level: u8) -> i32 {
    let up = i32::from(level.clamp(1, LEVEL_MAX)) - 1;
    match kind {
        WeaponKind::Shotgun => (w.shotgun_pellets + w.shotgun_pellets_step * up).clamp(1, 24),
        WeaponKind::Boomerang if level >= LEVEL_MAX => 2,
        WeaponKind::Mines if level >= 2 => 2,
        _ => 1,
    }
}

/// Процент удара карты, которым бьёт оружие; у магнита урона нет.
fn damage_percent(w: &crate::balance::WeaponsBalance, kind: WeaponKind) -> i32 {
    match kind {
        WeaponKind::Crossbow => w.crossbow_damage,
        WeaponKind::Shotgun => w.shotgun_damage,
        WeaponKind::Boomerang => w.boomerang_damage,
        WeaponKind::IceStaff => w.ice_damage,
        WeaponKind::ChainLightning => w.chain_damage,
        WeaponKind::FirePots => w.pots_damage,
        WeaponKind::Laser => w.laser_damage,
        WeaponKind::Mines => w.mines_damage,
        WeaponKind::Flamethrower => w.flame_damage,
        WeaponKind::Ram => w.ram_damage,
        WeaponKind::Magnet => 0,
    }
}

/// Числа оружия для показа в «Подготовке»: считаются для одной карты, потому что урон идёт от её удара.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Numbers {
    pub kind: WeaponKind,
    /// Урон одного удара по одной цели; 0 — оружие урона не наносит (магнит).
    pub hit: i32,
    /// Ударов за один выстрел (осколки, два бумеранга, две мины).
    pub count: i32,
    /// Шагов между выстрелами.
    pub period: u16,
    /// Урон в секунду по одной цели, если попадают все удары выстрела; без пробивания, прыжков, лужи и нагрева.
    pub per_second: i32,
}

/// Числа оружия для карты `slot`: `offers` — купленное первого уровня по списку `KINDS`, `held` — то, что в слотах.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CardNumbers {
    pub offers: Vec<Numbers>,
    pub held: Vec<Numbers>,
}

pub fn numbers(s: &State, slot: u8) -> CardNumbers {
    let Some(f) = s.squad.get(usize::from(slot)) else { return CardNumbers::default() };
    let w = &s.balance.weapons;
    let magnet = f.weapons.iter().any(|h| h.kind == WeaponKind::Magnet);
    let one = |kind: WeaponKind, level: u8, bought: bool| {
        let pct = damage_percent(w, kind);
        let period = period(s, kind);
        let count = copies(w, kind, level);
        let mut hit = if pct > 0 { strike_damage(w, f.hit, pct, level, bought) } else { 0 };
        // Магнит в слотах усиливает горшки, молнию и мины — как в `fire`.
        if magnet && matches!(kind, WeaponKind::FirePots | WeaponKind::ChainLightning | WeaponKind::Mines) {
            hit = hit * (100 + w.magnet_synergy) / 100;
        }
        let steps = crate::STEPS_PER_SECOND as i32;
        let per_second = (hit * count * steps + i32::from(period) / 2) / i32::from(period);
        Numbers { kind, hit, count, period, per_second }
    };
    CardNumbers {
        offers: KINDS.iter().map(|&k| one(k, 1, true)).collect(),
        held: f.weapons.iter().map(|h| one(h.kind, level_of(h), h.bought)).collect(),
    }
}

/// Дальность, на которой оружие берёт цель.
fn reach(s: &State, kind: WeaponKind, level: u8) -> i64 {
    let w = &s.balance.weapons;
    let up = i32::from(level.clamp(1, LEVEL_MAX)) - 1;
    i64::from(match kind {
        WeaponKind::Crossbow => w.crossbow_speed * w.crossbow_life,
        WeaponKind::Shotgun => w.shotgun_speed * w.shotgun_life,
        WeaponKind::Boomerang => w.boomerang_speed * w.boomerang_life,
        WeaponKind::IceStaff => w.ice_speed * w.ice_life,
        WeaponKind::ChainLightning => w.chain_reach,
        WeaponKind::FirePots => w.pots_range,
        WeaponKind::Laser => w.laser_reach + w.laser_reach_step * up,
        WeaponKind::Mines => w.mines_sight,
        WeaponKind::Flamethrower => w.flame_reach + w.flame_reach_step * up,
        // Рывок идёт к цели не дальше своей длины: издали таран не срывается с места.
        WeaponKind::Ram => w.ram_range.min(w.ram_length + w.ram_length_step * up + 900),
        WeaponKind::Magnet => w.magnet_radius + w.magnet_radius_step * up,
    })
}

/// Огонь вдвое сильнее бьёт сырость.
fn versus(s: &State, kind: WeaponKind, p: &Pest, damage: i32) -> i32 {
    if kind.fiery() && p.kind == PestKind::Damp {
        damage * s.balance.weapons.fire_vs_damp / 100
    } else {
        damage
    }
}

#[allow(clippy::too_many_arguments)]
fn shot(s: &mut State, c: usize, kind: WeaponKind, level: u8, from: (i32, i32), v: (i32, i32), life: u16, damage: i32, pierce: u8, slow: u16, area: i32, assist: u32) {
    let id = s.next_id;
    s.next_id += 1;
    s.shots.push(Shot {
        id,
        slot: c as u8,
        x: from.0,
        y: from.1,
        vx: v.0,
        vy: v.1,
        left: life,
        damage,
        area,
        pierce,
        last: 0,
        last2: 0,
        slow,
        assist,
        bounces: 0,
        frag: false,
        back: false,
        span: life,
        weapon: code(kind, level),
    });
}

/// Выстрелы всех слотов карты, которой управляет игрок. Зовётся раз в шаг после ввода.
pub(crate) fn fire(s: &mut State, ax: i32, ay: i32, ev: &mut Vec<Event>) {
    if !on(s) {
        return;
    }
    let c = s.control as usize;
    let Some(f) = s.squad.get(c) else { return };
    if f.fallen || f.weapons.is_empty() {
        return;
    }
    let (ax, ay) = clamp_room(s.room, ax, ay);
    // Магнит тянет пыль и оружие с пола к карте весь бой, пока он в руках.
    if let Some(h) = s.squad[c].weapons.iter().find(|h| h.kind == WeaponKind::Magnet).cloned() {
        pull_loot(s, c, level_of(&h));
    }
    for i in 0..s.squad[c].weapons.len() {
        let (kind, level, bought) = {
            let h = &mut s.squad[c].weapons[i];
            h.wait = h.wait.saturating_sub(1);
            if h.wait > 0 {
                continue;
            }
            (h.kind, level_of(h), h.bought)
        };
        let (fx, fy, hit) = (s.squad[c].x, s.squad[c].y, s.squad[c].hit);
        let range = reach(s, kind, level);
        // Цель — вредитель, ближайший к мыши, в пределах дальности оружия от карты.
        let Some((tid, tx, ty)) = s
            .pests
            .iter()
            .filter(|p| p.hp > 0 && p.kind.targetable() && dist2(p.x, p.y, fx, fy) <= range * range)
            .min_by_key(|p| dist2(p.x, p.y, ax, ay))
            .map(|p| (p.id, p.x, p.y))
        else {
            // Лазер без цели остывает.
            s.squad[c].weapons[i].heat = 0;
            continue;
        };
        let synergy = if s.squad[c].weapons.iter().any(|h| h.kind == WeaponKind::Magnet) { 100 + s.balance.weapons.magnet_synergy } else { 100 };
        let w = s.balance.weapons.clone();
        let up = i32::from(level) - 1;
        let dmg = |pct: i32| strike_damage(&w, hit, pct, level, bought);
        let aim = |speed: i32| {
            let (vx, vy) = crate::toward(fx, fy, tx, ty, speed);
            if vx == 0 && vy == 0 { (0, -speed) } else { (vx, vy) }
        };
        match kind {
            WeaponKind::Crossbow => {
                let (vx, vy) = aim(w.crossbow_speed);
                let pierce = (w.crossbow_pierce + w.crossbow_pierce_step * up).clamp(0, 255) as u8;
                shot(s, c, kind, level, (fx, fy), (vx, vy), w.crossbow_life.clamp(1, 65535) as u16, dmg(w.crossbow_damage), pierce, 0, 0, tid);
            }
            WeaponKind::Shotgun => {
                let (vx, vy) = aim(w.shotgun_speed);
                let pellets = copies(&w, kind, level);
                for n in 0..pellets {
                    // Веер: осколки расходятся поровну в обе стороны от прицела.
                    let tilt = if pellets > 1 { w.shotgun_spread * (2 * n - (pellets - 1)) / (pellets - 1) } else { 0 };
                    let v = (vx - vy * tilt / 100, vy + vx * tilt / 100);
                    shot(s, c, kind, level, (fx, fy), v, w.shotgun_life.clamp(1, 65535) as u16, dmg(w.shotgun_damage), 0, 0, 0, tid);
                }
            }
            WeaponKind::Boomerang => {
                let (vx, vy) = aim(w.boomerang_speed);
                let copies = copies(&w, kind, level);
                for n in 0..copies {
                    let tilt = if copies > 1 { (2 * n - 1) * 12 } else { 0 };
                    let v = (vx - vy * tilt / 100, vy + vx * tilt / 100);
                    shot(s, c, kind, level, (fx, fy), v, w.boomerang_life.clamp(1, 65535) as u16, dmg(w.boomerang_damage), w.boomerang_pierce.clamp(0, 255) as u8, 0, 0, tid);
                }
            }
            WeaponKind::IceStaff => {
                let (vx, vy) = aim(w.ice_speed);
                let slow = (w.ice_slow + w.ice_slow_step * up).clamp(1, 65535) as u16;
                shot(s, c, kind, level, (fx, fy), (vx, vy), w.ice_life.clamp(1, 65535) as u16, dmg(w.ice_damage), 0, slow, 0, tid);
            }
            WeaponKind::FirePots => {
                // Бросок навесом в самую густую кучу вокруг цели: взрыв там, где он упал.
                let (bx, by) = densest(s, tx, ty, (w.pots_radius + w.pots_radius_step * up) * 2);
                let d = dist(fx, fy, bx, by).min(w.pots_range).max(1);
                let steps = (d / w.pots_speed.max(1)).clamp(1, 120) as u16;
                let (vx, vy) = crate::toward(fx, fy, bx, by, d / i32::from(steps));
                let area = w.pots_radius + w.pots_radius_step * up;
                shot(s, c, kind, level, (fx, fy), (vx, vy), steps, dmg(w.pots_damage) * synergy / 100, 0, 0, area, 0);
            }
            WeaponKind::ChainLightning => {
                let jumps = (w.chain_jumps + w.chain_jumps_step * up).clamp(0, 30);
                let mut damage = dmg(w.chain_damage) * synergy / 100;
                let (mut cx, mut cy) = (fx, fy);
                let mut seen: Vec<u32> = Vec::new();
                let mut next = Some(tid);
                for _ in 0..=jumps {
                    let Some(pid) = next else { break };
                    let Some(j) = s.pests.iter().position(|p| p.id == pid) else { break };
                    let (qx, qy) = (s.pests[j].x, s.pests[j].y);
                    strike(s, j, WeaponKind::ChainLightning, c as u8, damage.max(1), Src::Ability, ev);
                    ev.push(Event::ShotFx { kind: ShotFxKind::Chain, x: cx, y: cy, x2: qx, y2: qy });
                    seen.push(pid);
                    (cx, cy) = (qx, qy);
                    damage = damage * w.chain_falloff / 100;
                    let r2 = i64::from(w.chain_radius) * i64::from(w.chain_radius);
                    next = s
                        .pests
                        .iter()
                        .filter(|p| p.hp > 0 && p.kind.targetable() && !seen.contains(&p.id) && dist2(p.x, p.y, cx, cy) <= r2)
                        .min_by_key(|p| (dist2(p.x, p.y, cx, cy), p.id))
                        .map(|p| p.id);
                }
            }
            WeaponKind::Laser => {
                let h = &mut s.squad[c].weapons[i];
                // Греется на одной цели; на предельном уровне жар переходит на следующую.
                if h.aim == tid || (h.aim != 0 && level >= LEVEL_MAX) {
                    h.heat = h.heat.saturating_add(1);
                } else {
                    h.heat = 0;
                }
                h.aim = tid;
                let heat = i32::from(h.heat).min(w.laser_heat_max);
                let damage = dmg(w.laser_damage) * (100 + w.laser_heat_step * heat) / 100;
                if let Some(j) = s.pests.iter().position(|p| p.id == tid) {
                    strike(s, j, WeaponKind::Laser, c as u8, damage.max(1), Src::Ability, ev);
                }
            }
            WeaponKind::Mines => {
                let copies = copies(&w, kind, level) as u32;
                for n in 0..copies {
                    let side = if n == 0 { 0 } else { 700 };
                    let (dx, dy) = crate::toward(fx, fy, tx, ty, w.mines_range.min(dist(fx, fy, tx, ty)).max(300));
                    let (mx, my) = clamp_room(s.room, fx + dx - dy * side / 1000, fy + dy + dx * side / 1000);
                    let id = (s.tick << 6) + 50 + n;
                    let wide = if level >= LEVEL_MAX { 140 } else { 100 };
                    s.mines.push(Mine {
                        id,
                        x: mx,
                        y: my,
                        left: w.mines_life.clamp(1, 65535) as u16,
                        damage: dmg(w.mines_damage) * synergy / 100,
                        area: w.mines_radius * wide / 100,
                        slot: c as u8,
                    });
                    while s.mines.len() > w.mines_max.clamp(1, 20) as usize {
                        s.mines.remove(0);
                    }
                }
            }
            WeaponKind::Flamethrower => {
                let len = (w.flame_reach + w.flame_reach_step * up) as i64;
                let (ux, uy) = (i64::from(tx - fx), i64::from(ty - fy));
                let ulen = i64::from(dist(fx, fy, tx, ty)).max(1);
                // Ширина конуса растёт с уровнем: косинус угла уменьшается.
                let cone = i64::from((w.flame_cone - 4 * up).max(50));
                let damage = dmg(w.flame_damage);
                let ids: Vec<usize> = (0..s.pests.len())
                    .filter(|&j| {
                        let p = &s.pests[j];
                        let (vx, vy) = (i64::from(p.x - fx), i64::from(p.y - fy));
                        let vlen = i64::from(dist(fx, fy, p.x, p.y));
                        p.hp > 0 && p.kind.targetable() && vlen <= len && (vlen == 0 || (vx * ux + vy * uy) * 100 >= cone * vlen * ulen)
                    })
                    .collect();
                for j in ids {
                    let d = versus(s, kind, &s.pests[j], damage);
                    strike(s, j, kind, c as u8, d.max(1), Src::Ability, ev);
                }
            }
            WeaponKind::Ram => {
                let length = w.ram_length + w.ram_length_step * up;
                let d = dist(fx, fy, tx, ty);
                let go = length.min(d + 900).max(600);
                let (dx, dy) = crate::toward(fx, fy, tx, ty, go);
                let (ex, ey) = clamp_room(s.room, fx + dx, fy + dy);
                let (ex, ey) = crate::off_work(s.room, ex, ey);
                let damage = dmg(w.ram_damage);
                let width2 = i64::from(w.ram_width) * i64::from(w.ram_width);
                for j in 0..s.pests.len() {
                    let p = &s.pests[j];
                    if p.hp <= 0 || !p.kind.targetable() || crate::segment_dist2(p.x, p.y, fx, fy, ex, ey) > width2 {
                        continue;
                    }
                    strike(s, j, kind, c as u8, damage, Src::Ability, ev);
                    let p = &mut s.pests[j];
                    if !p.kind.flies() && p.kind != PestKind::SunBoss {
                        let (kx, ky) = crate::toward(0, 0, dx, dy, w.ram_knock);
                        p.kx += kx / 3;
                        p.ky += ky / 3;
                    }
                    // Предельный таран оглушает: тот, кого задели, надолго замедлен.
                    if level >= LEVEL_MAX {
                        p.slow_left = p.slow_left.max(60);
                        p.deep = p.deep.max(3);
                    }
                }
                let f = &mut s.squad[c];
                (f.x, f.y) = (ex, ey);
                (f.vx, f.vy) = (0, 0);
                f.shield = f.shield.max(w.ram_shield);
                f.shield_left = f.shield_left.max(w.ram_guard.clamp(0, 65535) as u16);
            }
            WeaponKind::Magnet => {
                let radius = w.magnet_radius + w.magnet_radius_step * up;
                let (hx, hy) = {
                    let (dx, dy) = crate::toward(fx, fy, tx, ty, 1500.min(dist(fx, fy, tx, ty)));
                    (fx + dx, fy + dy)
                };
                crate::pull_in(s, hx, hy, radius, w.magnet_pull);
                if level >= LEVEL_MAX {
                    let r2 = i64::from(radius) * i64::from(radius);
                    for p in s.pests.iter_mut().filter(|p| p.hp > 0 && p.kind.targetable() && dist2(p.x, p.y, hx, hy) <= r2) {
                        p.slow_left = p.slow_left.max(w.magnet_hold.clamp(0, 65535) as u16);
                    }
                }
            }
        }
        tally(s, kind).fired += 1;
        ev.push(Event::WeaponFired { slot: c as u8, kind, level, x: fx, y: fy, tx, ty });
        let wait = period(s, kind);
        let h = &mut s.squad[c].weapons[i];
        h.wait = wait;
        if !h.bought {
            h.charges = h.charges.saturating_sub(1);
        }
    }
    // Кончившееся исчезает из слота.
    let gone: Vec<WeaponKind> = s.squad[c].weapons.iter().filter(|h| h.charges == 0 && !h.bought).map(|h| h.kind).collect();
    if !gone.is_empty() {
        s.squad[c].weapons.retain(|h| h.charges > 0 || h.bought);
        for kind in gone {
            ev.push(Event::WeaponSpent { slot: c as u8, kind });
        }
    }
}

/// Самая густая точка вокруг цели: вредитель, рядом с которым больше всего других.
fn densest(s: &State, tx: i32, ty: i32, r: i32) -> (i32, i32) {
    let r2 = i64::from(r) * i64::from(r);
    s.pests
        .iter()
        .filter(|p| p.hp > 0 && p.kind.targetable() && dist2(p.x, p.y, tx, ty) <= r2)
        .map(|p| {
            let n = s.pests.iter().filter(|q| q.hp > 0 && q.kind.targetable() && dist2(q.x, q.y, p.x, p.y) <= r2 / 4).count();
            (std::cmp::Reverse(n), p.id, p.x, p.y)
        })
        .min()
        .map_or((tx, ty), |(_, _, x, y)| (x, y))
}

/// Магнит: пыль и оружие с пола подъезжают к карте.
fn pull_loot(s: &mut State, c: usize, level: u8) {
    let w = &s.balance.weapons;
    let radius = i64::from(w.magnet_radius + w.magnet_radius_step * (i32::from(level) - 1));
    let pull = w.magnet_loot_pull;
    let (fx, fy) = (s.squad[c].x, s.squad[c].y);
    for d in s.drops.iter_mut().filter(|d| dist2(d.x, d.y, fx, fy) <= radius * radius) {
        let (dx, dy) = crate::toward(d.x, d.y, fx, fy, pull.min(dist(d.x, d.y, fx, fy)));
        d.x += dx;
        d.y += dy;
    }
    for d in s.weapon_drops.iter_mut().filter(|d| dist2(d.x, d.y, fx, fy) <= radius * radius) {
        let (dx, dy) = crate::toward(d.x, d.y, fx, fy, pull.min(dist(d.x, d.y, fx, fy)));
        d.x += dx;
        d.y += dy;
    }
}

/// Урон попавшего снаряда оружия: огонь сильнее бьёт сырость, лёд — замороженных.
pub(crate) fn hit_damage(s: &State, sh: &Shot, p: &Pest) -> i32 {
    let Some((kind, _)) = decode(sh.weapon) else { return sh.damage };
    let mut d = versus(s, kind, p, sh.damage);
    if kind == WeaponKind::IceStaff && p.deep >= 3 && p.slow_left > 0 {
        d = d * (100 + s.balance.weapons.ice_frozen) / 100;
    }
    d
}

/// Бумеранг ли этот снаряд.
pub(crate) fn is_boomerang(sh: &Shot) -> bool {
    matches!(decode(sh.weapon), Some((WeaponKind::Boomerang, _)))
}

/// Снаряд оружия попал: предельный посох замораживает.
pub(crate) fn on_hit(sh: &Shot, p: &mut Pest) {
    if let Some((WeaponKind::IceStaff, LEVEL_MAX)) = decode(sh.weapon) {
        p.deep = p.deep.max(3);
    }
}

/// Бросок упал: взрыв по площади и на полу горящая лужа. Зовётся из `move_shots`.
pub(crate) fn blast(s: &mut State, sh: &Shot, ev: &mut Vec<Event>) {
    let Some((kind, level)) = decode(sh.weapon) else { return };
    let r2 = i64::from(sh.area) * i64::from(sh.area);
    for j in 0..s.pests.len() {
        if s.pests[j].hp > 0 && s.pests[j].kind.targetable() && dist2(s.pests[j].x, s.pests[j].y, sh.x, sh.y) <= r2 {
            let d = versus(s, kind, &s.pests[j], sh.damage);
            strike(s, j, kind, sh.slot, d.max(1), Src::Shot(sh.id), ev);
        }
    }
    ev.push(Event::ShotFx { kind: ShotFxKind::Blast, x: sh.x, y: sh.y, x2: sh.area, y2: 0 });
    if kind == WeaponKind::FirePots {
        let up = i32::from(level) - 1;
        let b = s.balance.clone();
        let w = &b.weapons;
        let hit = s.squad.get(sh.slot as usize).map_or(1, |f| f.hit);
        s.fires.push(Fire {
            id: (s.tick << 6) + 60,
            x: sh.x,
            y: sh.y,
            r: w.pots_fire_radius,
            left: (w.pots_fire_life + w.pots_fire_life_step * up).clamp(1, 65535) as u16,
            every: w.pots_fire_every.clamp(1, 600) as u16,
            damage: (hit * w.pots_fire_damage / 100).max(1),
            slot: sh.slot,
        });
        while s.fires.len() > 8 {
            s.fires.remove(0);
        }
    }
}

/// Лужи огня и мины: раз в шаг после выстрелов.
pub(crate) fn zones(s: &mut State, ev: &mut Vec<Event>) {
    if s.fires.is_empty() && s.mines.is_empty() {
        return;
    }
    for fire in std::mem::take(&mut s.fires) {
        let mut fire = fire;
        fire.left = fire.left.saturating_sub(1);
        if fire.left == 0 {
            continue;
        }
        if fire.left % fire.every == 0 {
            let r2 = i64::from(fire.r) * i64::from(fire.r);
            for j in 0..s.pests.len() {
                if s.pests[j].hp > 0 && s.pests[j].kind.targetable() && dist2(s.pests[j].x, s.pests[j].y, fire.x, fire.y) <= r2 {
                    let d = versus(s, WeaponKind::FirePots, &s.pests[j], fire.damage);
                    strike(s, j, WeaponKind::FirePots, fire.slot, d.max(1), Src::Ability, ev);
                }
            }
        }
        s.fires.push(fire);
    }
    let trigger = i64::from(s.balance.weapons.mines_trigger);
    let trigger2 = trigger * trigger;
    for mine in std::mem::take(&mut s.mines) {
        let mut mine = mine;
        mine.left = mine.left.saturating_sub(1);
        if mine.left == 0 {
            continue;
        }
        let near = s.pests.iter().any(|p| p.hp > 0 && p.kind.targetable() && !p.kind.flies() && dist2(p.x, p.y, mine.x, mine.y) <= trigger2);
        if !near {
            s.mines.push(mine);
            continue;
        }
        let r2 = i64::from(mine.area) * i64::from(mine.area);
        for j in 0..s.pests.len() {
            if s.pests[j].hp > 0 && s.pests[j].kind.targetable() && dist2(s.pests[j].x, s.pests[j].y, mine.x, mine.y) <= r2 {
                strike(s, j, WeaponKind::Mines, mine.slot, mine.damage.max(1), Src::Ability, ev);
            }
        }
        ev.push(Event::ShotFx { kind: ShotFxKind::Blast, x: mine.x, y: mine.y, x2: mine.area, y2: 0 });
    }
}

/// Клавиша `R`: выбросить оружие. `Input::drop`: 1 — последнее занятое, 2 и дальше — слот (номер минус два).
pub(crate) fn drop_pressed(s: &mut State, input: &Input, ev: &mut Vec<Event>) {
    if !on(s) || input.drop == 0 {
        return;
    }
    let c = s.control as usize;
    let Some(f) = s.squad.get(c) else { return };
    if f.fallen {
        return;
    }
    let index = if input.drop == 1 {
        f.weapons.iter().rposition(|h| !h.bought)
    } else {
        let i = usize::from(input.drop) - 2;
        f.weapons.get(i).filter(|h| !h.bought).map(|_| i)
    };
    let Some(i) = index else { return };
    let (fx, fy) = (f.x, f.y);
    let h = s.squad[c].weapons.remove(i);
    // Рядом с картой, а не под ней: иначе оружие подобралось бы тут же снова.
    let (x, y) = clamp_room(s.room, fx, fy + 1500);
    let id = next_id(s);
    let w = &s.balance.weapons;
    s.weapon_drops.push(WeaponDrop {
        id,
        x,
        y,
        kind: h.kind,
        level: h.level,
        charges: h.charges,
        left: w.drop_life.clamp(1, 65535) as u16,
        hold: w.drop_hold.clamp(0, 65535) as u16,
    });
    ev.push(Event::WeaponDropped { id, kind: h.kind, level: h.level, x, y });
    trim(s, ev);
}

fn trim(s: &mut State, ev: &mut Vec<Event>) {
    while s.weapon_drops.len() > DROPS_MAX {
        let d = s.weapon_drops.remove(0);
        ev.push(Event::WeaponLost { id: d.id });
    }
}

/// Ступень оружия: чем выше, тем реже выпадает и дороже стоит.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Tier {
    /// Обычное: падает часто, просто.
    Common,
    /// Редкое: сильнее в своей ситуации.
    Rare,
    /// Сильное: падает от сильных врагов и босса, закрыто печатью в магазине (лазер, мины).
    Strong,
}

/// Ступень вида (решение владельца, 15 ноября 2026).
pub fn tier(kind: WeaponKind) -> Tier {
    match kind {
        WeaponKind::Crossbow | WeaponKind::Shotgun | WeaponKind::Boomerang | WeaponKind::IceStaff => Tier::Common,
        WeaponKind::ChainLightning | WeaponKind::FirePots | WeaponKind::Flamethrower | WeaponKind::Magnet => Tier::Rare,
        WeaponKind::Laser | WeaponKind::Mines | WeaponKind::Ram => Tier::Strong,
    }
}

/// Откуда выпало: от этого зависит, какой ступени оружие.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Source {
    Small,
    Big,
    Boss,
}

fn source(kind: PestKind) -> Option<Source> {
    match kind {
        PestKind::Mouse | PestKind::Moth | PestKind::Damp => Some(Source::Small),
        PestKind::Thief | PestKind::Alpha | PestKind::Queen | PestKind::Cat => Some(Source::Big),
        PestKind::SunBoss => Some(Source::Boss),
        PestKind::Sunbeam | PestKind::FireBeam => None,
    }
}

/// Ступень по случаю: веса в процентах от источника (остальное — обычная; у босса остальное — редкая).
fn roll_tier(w: &crate::balance::WeaponsBalance, from: Source, roll: i32) -> Tier {
    let (rare, strong) = match from {
        Source::Small => (w.small_rare, w.small_strong),
        Source::Big => (w.big_rare, w.big_strong),
        Source::Boss => (0, w.boss_strong),
    };
    if roll < strong {
        Tier::Strong
    } else if roll < strong + rare || from == Source::Boss {
        Tier::Rare
    } else {
        Tier::Common
    }
}

/// Побит вредитель: может уронить оружие. Случай — отдельный от общего.
/// Мелкие роняют редко (с жалостью), сильные почти всегда, босс — два оружия редкой или сильной ступени.
pub(crate) fn roll_drop(s: &mut State, id: u32, kind: PestKind, x: i32, y: i32, ev: &mut Vec<Event>) {
    if !on(s) {
        return;
    }
    let Some(from) = source(kind) else { return };
    let mut z = s.seed ^ (u64::from(id) << 21) ^ u64::from(s.tick) ^ 0x57EA_90A5;
    let w = s.balance.weapons.clone();
    let pool = pool(s);
    if pool.is_empty() {
        return;
    }
    let (base, copies) = match from {
        Source::Small => (w.drop_small, 1),
        Source::Big => (w.drop_big, 1),
        Source::Boss => (1000, 2),
    };
    // Жалость только у мелких: каждый без выпадения прибавляет шанс, выпадение обнуляет счёт.
    let pity = if from == Source::Small { (i32::from(s.weapon_pity) * w.drop_pity).min(w.drop_pity_max) } else { 0 };
    if (rng::next(&mut z) % 1000) as i32 >= (base + pity).min(1000) {
        if from == Source::Small {
            s.weapon_pity = s.weapon_pity.saturating_add(1);
        }
        return;
    }
    if from == Source::Small {
        s.weapon_pity = 0;
    }
    for copy in 0..copies {
        let want = roll_tier(&w, from, (rng::next(&mut z) % 100) as i32);
        // Нужной ступени в пуле волны ещё нет — берётся ближайшая ниже, потом любая.
        let mut tiers: Vec<WeaponKind> = pool.iter().copied().filter(|k| tier(*k) == want).collect();
        if tiers.is_empty() {
            tiers = pool.iter().copied().filter(|k| tier(*k) < want).collect();
        }
        if tiers.is_empty() {
            tiers = pool.clone();
        }
        let weapon = tiers[(rng::next(&mut z) % tiers.len() as u64) as usize];
        let drop_id = next_id(s);
        // Второе оружие босса падает рядом.
        let (dx, dy) = if copy == 0 { (0, 0) } else { (900, 300) };
        let (px, py) = clamp_room(s.room, x + dx, y + dy);
        let life = w.drop_life.clamp(1, 65535) as u16;
        s.weapon_drops.push(WeaponDrop { id: drop_id, x: px, y: py, kind: weapon, level: 1, charges: full_charges(s, weapon), left: life, hold: 0 });
        ev.push(Event::WeaponDropped { id: drop_id, kind: weapon, level: 1, x: px, y: py });
        trim(s, ev);
    }
}

/// Подбор и исчезновение: карта касается — берёт, если есть слот или такое же оружие (тогда оно растёт).
/// В одиночной партии берёт карта под управлением, в совместной — любое место; ближайшее к оружию первым,
/// а если ему нечего взять (слотов нет, уровень предельный), — следующее. Зовётся раз в шаг.
pub(crate) fn collect(s: &mut State, ev: &mut Vec<Event>) {
    if s.weapon_drops.is_empty() {
        return;
    }
    let reach = s.balance.weapons.pickup_reach.max(1);
    let seats: Vec<usize> = if s.players.is_empty() { vec![s.control as usize] } else { (0..s.squad.len()).collect() };
    let mut kept = Vec::new();
    let mut took: Vec<WeaponKind> = Vec::new();
    for mut d in std::mem::take(&mut s.weapon_drops) {
        d.left = d.left.saturating_sub(1);
        d.hold = d.hold.saturating_sub(1);
        if d.left == 0 {
            ev.push(Event::WeaponLost { id: d.id });
            continue;
        }
        let mut near: Vec<(i32, usize)> = if d.hold == 0 {
            seats.iter().filter_map(|&c| s.squad.get(c).filter(|f| !f.fallen).map(|f| (dist(d.x, d.y, f.x, f.y), c))).filter(|&(r, _)| r <= reach).collect()
        } else {
            Vec::new()
        };
        near.sort();
        if near.iter().any(|&(_, c)| take(s, c, &d, ev, &mut took)) {
            continue;
        }
        kept.push(d);
    }
    s.weapon_drops = kept;
    for kind in took {
        tally(s, kind).taken += 1;
    }
}

/// Карта `c` берёт оружие с пола, если может; `true` — взяла.
fn take(s: &mut State, c: usize, d: &WeaponDrop, ev: &mut Vec<Event>, took: &mut Vec<WeaponKind>) -> bool {
    let full = full_charges(s, d.kind);
    let max_slots = slots(s, c);
    let held = &mut s.squad[c].weapons;
    if let Some(h) = held.iter_mut().find(|h| h.kind == d.kind) {
        // Такое же оружие: уровень растёт, заряды полные. На предельном и с полными зарядами — не берётся.
        if h.bought {
            // Купленное не растёт навсегда: подобранное такое же усиливает его до конца волны.
            if h.level + h.lent < LEVEL_MAX {
                h.lent += 1;
                let level = level_of(h);
                ev.push(Event::WeaponTaken { slot: c as u8, kind: d.kind, level, id: d.id });
                took.push(d.kind);
                return true;
            }
        } else if h.level < LEVEL_MAX || h.charges < full {
            h.level = (h.level + 1).min(LEVEL_MAX);
            h.charges = full;
            let level = h.level;
            ev.push(Event::WeaponTaken { slot: c as u8, kind: d.kind, level, id: d.id });
            took.push(d.kind);
            return true;
        }
    } else if held.len() < max_slots {
        held.push(Held { kind: d.kind, level: d.level, charges: d.charges, full, bought: false, wait: 0, heat: 0, aim: 0, paid: 0, lent: 0 });
        ev.push(Event::WeaponTaken { slot: c as u8, kind: d.kind, level: d.level, id: d.id });
        took.push(d.kind);
        return true;
    }
    false
}

/// Вор дошёл до оружия на полу: уносит его. Побитый вор роняет унесённое (`return_loot`).
pub(crate) fn steal(s: &mut State, thief: u32, drop: u32, ev: &mut Vec<Event>) {
    if let Some(i) = s.weapon_drops.iter().position(|d| d.id == drop) {
        let d = s.weapon_drops.remove(i);
        s.weapon_loot.push((thief, d.kind, d.level, d.charges));
        ev.push(Event::WeaponStolen { id: thief, kind: d.kind, x: d.x, y: d.y });
    }
}

/// Побит вредитель `id`: унесённое им оружие падает рядом, и срок на полу у него полный.
pub(crate) fn return_loot(s: &mut State, id: u32, x: i32, y: i32, ev: &mut Vec<Event>) {
    let Some(i) = s.weapon_loot.iter().position(|l| l.0 == id) else { return };
    let (_, kind, level, charges) = s.weapon_loot.remove(i);
    let drop_id = next_id(s);
    let life = s.balance.weapons.drop_life.clamp(1, 65535) as u16;
    s.weapon_drops.push(WeaponDrop { id: drop_id, x: x - 300, y, kind, level, charges, left: life, hold: 0 });
    ev.push(Event::WeaponDropped { id: drop_id, kind, level, x: x - 300, y });
    trim(s, ev);
}

// ── «Магазин» ───────────────────────────────────────────────────────────

/// Виды, закрытые печатью: пока она не открыта, их не купить.
pub fn sealed(kind: WeaponKind) -> bool {
    matches!(kind, WeaponKind::Laser | WeaponKind::Mines)
}

/// Можно ли этот вид купить сейчас: не закрыт печатью и дорос до своей волны.
pub fn on_sale(s: &State, kind: WeaponKind) -> bool {
    (!sealed(kind) || s.unlocked_weapons.contains(&kind)) && i32::from(s.wave) >= from_wave(s, kind)
}

/// Цена оружия в пыли партии. «Тяжёлый» уже учтён в числах партии (`for_play`).
pub fn price(b: &crate::balance::Balance, kind: WeaponKind) -> i32 {
    let w = &b.weapons;
    match kind {
        WeaponKind::Crossbow => w.price_crossbow,
        WeaponKind::Shotgun => w.price_shotgun,
        WeaponKind::Boomerang => w.price_boomerang,
        WeaponKind::IceStaff => w.price_ice,
        WeaponKind::ChainLightning => w.price_chain,
        WeaponKind::FirePots => w.price_pots,
        WeaponKind::Laser => w.price_laser,
        WeaponKind::Mines => w.price_mines,
        WeaponKind::Flamethrower => w.price_flame,
        WeaponKind::Ram => w.price_ram,
        WeaponKind::Magnet => w.price_magnet,
    }
}

/// Сколько пыли даст продажа оружия из слота: купленное — долю уплаченного, найденное — долю цены вида
/// по остатку зарядов и уровню (хоть одна пылинка, пока заряды есть).
pub fn sell_value(s: &State, slot: u8, index: u8) -> i32 {
    let Some(h) = s.squad.get(usize::from(slot)).and_then(|f| f.weapons.get(usize::from(index))) else { return 0 };
    let e = &s.balance.effects;
    if h.bought {
        return i32::from(h.paid) * e.sell_percent.clamp(0, 100) / 100;
    }
    let w = &s.balance.weapons;
    let full = i32::from(full_charges(s, h.kind)).max(1);
    let left = i32::from(h.charges).min(full);
    let up = i32::from(h.level.clamp(1, LEVEL_MAX)) - 1;
    let v = price(&s.balance, h.kind) * w.sell_found_percent / 100 * (100 + w.sell_found_level * up) / 100 * left / full;
    if h.charges > 0 { v.max(1) } else { 0 }
}

/// Купить оружие картой `slot`: в свободный слот, навсегда в этой партии. `replace` — номер найденного оружия,
/// которое продаётся ради покупки (слотов нет или такое же уже найдено).
pub(crate) fn buy(s: &mut State, kind: WeaponKind, slot: u8, replace: Option<u8>) -> Result<Vec<Event>, crate::Refusal> {
    if !on(s) {
        return Err("weaponsOff");
    }
    let c = usize::from(slot);
    if s.squad.get(c).is_none() {
        return Err("noSuchCard");
    }
    if !on_sale(s, kind) {
        return Err("notOnSale");
    }
    let mut ev = Vec::new();
    // Проверки до любых изменений: отказ не должен оставить проданное.
    if let Some(i) = replace {
        match s.squad[c].weapons.get(usize::from(i)) {
            None => return Err("noSuchWeapon"),
            Some(h) if h.bought => return Err("cannotReplaceBought"),
            Some(_) => {}
        }
    }
    let left: Vec<WeaponKind> = s.squad[c].weapons.iter().enumerate().filter(|(i, _)| replace != Some(*i as u8)).map(|(_, h)| h.kind).collect();
    if left.contains(&kind) {
        return Err("haveWeapon");
    }
    if left.len() >= slots(s, c) {
        return Err("noSlot");
    }
    let cost = price(&s.balance, kind);
    let refund = replace.map_or(0, |i| sell_value(s, slot, i));
    if s.dust + refund < cost {
        return Err("noDust");
    }
    if let Some(i) = replace {
        ev.extend(sell(s, slot, i)?);
    }
    s.dust -= cost;
    let full = full_charges(s, kind);
    s.squad[c].weapons.push(Held { kind, level: 1, charges: full, full, bought: true, wait: 0, heat: 0, aim: 0, paid: cost.clamp(0, 65535) as u16, lent: 0 });
    ev.push(Event::WeaponBought { slot, kind, price: cost });
    Ok(ev)
}

/// Продать оружие из слота (номер в слотах карты): купленное — часть уплаченного, найденное — по `sell_value`.
pub(crate) fn sell(s: &mut State, slot: u8, index: u8) -> Result<Vec<Event>, crate::Refusal> {
    let Some(h) = s.squad.get(usize::from(slot)).and_then(|f| f.weapons.get(usize::from(index))) else {
        return Err(if s.squad.get(usize::from(slot)).is_none() { "noSuchCard" } else { "noSuchWeapon" });
    };
    let kind = h.kind;
    let refund = sell_value(s, slot, index);
    s.squad[usize::from(slot)].weapons.remove(usize::from(index));
    s.dust += refund;
    Ok(vec![Event::WeaponSold { slot, kind, refund }])
}

/// Выбросить найденное оружие между волнами: слот свободен, пыль не возвращается. Купленное не выбрасывается, а продаётся.
pub(crate) fn discard(s: &mut State, slot: u8, index: u8) -> Result<Vec<Event>, crate::Refusal> {
    let Some(f) = s.squad.get_mut(usize::from(slot)) else { return Err("noSuchCard") };
    let Some(h) = f.weapons.get(usize::from(index)) else { return Err("noSuchWeapon") };
    if h.bought {
        return Err("cannotDiscardBought");
    }
    let kind = h.kind;
    f.weapons.remove(usize::from(index));
    Ok(vec![Event::WeaponDiscarded { slot, kind }])
}

/// Конец волны: данное на волну уходит.
pub(crate) fn end_wave(s: &mut State) {
    for f in &mut s.squad {
        for h in &mut f.weapons {
            h.lent = 0;
        }
    }
}

/// Строка каталога: вид, цена, закрыт ли печатью, с какой волны.
pub fn offer(b: &crate::balance::Balance, kind: WeaponKind) -> (WeaponKind, i32, bool, i32) {
    let w = &b.weapons;
    let from = match kind {
        WeaponKind::Crossbow => w.crossbow_from,
        WeaponKind::Shotgun => w.shotgun_from,
        WeaponKind::Boomerang => w.boomerang_from,
        WeaponKind::IceStaff => w.ice_from,
        WeaponKind::ChainLightning => w.chain_from,
        WeaponKind::FirePots => w.pots_from,
        WeaponKind::Laser => w.laser_from,
        WeaponKind::Mines => w.mines_from,
        WeaponKind::Flamethrower => w.flame_from,
        WeaponKind::Ram => w.ram_from,
        WeaponKind::Magnet => w.magnet_from,
    };
    (kind, price(b, kind), sealed(kind), from)
}

/// Номер нового оружия на полу: растёт, не повторяется и не зависит от шага и числа павших.
fn next_id(s: &mut State) -> u32 {
    s.weapon_seq = s.weapon_seq.wrapping_add(1);
    s.weapon_seq
}

/// Заменяет ли оружие в руках обычный удар карты: магнит ничего не бьёт, с одним им карта осталась бы безоружной.
pub(crate) fn replaces_blow(held: &[Held]) -> bool {
    held.iter().any(|h| h.kind != WeaponKind::Magnet)
}

/// После замены помощника слотов у новой карты может быть меньше: лишнее найденное пропадает, лишнее купленное продаётся.
pub(crate) fn fit_slots(s: &mut State, slot: u8) {
    let c = usize::from(slot);
    let keep = slots(s, c);
    while s.squad[c].weapons.len() > keep {
        let i = s.squad[c].weapons.iter().rposition(|h| !h.bought).unwrap_or(s.squad[c].weapons.len() - 1);
        if s.squad[c].weapons[i].bought {
            let refund = sell_value(s, slot, i as u8);
            s.dust += refund;
        }
        s.squad[c].weapons.remove(i);
    }
}
