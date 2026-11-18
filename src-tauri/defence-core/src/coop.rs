//! Совместная партия: несколько мест в одной партии (`TASKS-DEFENCE-MULTIPLAYER.md`).
//!
//! У места одна карта (карта места `i` стоит в отряде под номером `i`) и своя
//! экономика: пыль, «Магазин», награды, очки улучшений, купленное. Работа, земли,
//! вредители, босс, шкала особой способности и бонусы состава общие.
//!
//! Одиночная партия этого модуля не знает: у неё `State::players` пуст, и все
//! числа лежат в прежних полях `State`. Совместная хранит экономику места в
//! `State::players[место]`. Правила команд и расчёта между волнами написаны для
//! «текущего» набора полей `State`, поэтому команда места выполняется так:
//! запись места **подставляется** в поля `State` ([`with_seat`]), команда идёт
//! прежним кодом, запись возвращается назад. Побитовая эквивалентность
//! одиночной игры держится на этом: ветвление в одиночном пути не появляется.

use serde::{Deserialize, Serialize};

use crate::shop::{Item, Mods};
use crate::{Event, Input, Reward, State};

/// Больше трёх мест в партии нет.
pub const SEATS_MAX: usize = 3;

/// Экономика одного места: то, что в одиночной партии лежит в полях `State`.
/// Список полей совпадает с [`swap`] — новое поле добавляется в оба места.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Econ {
    pub dust: i32,
    pub dust_earned: i32,
    pub mods: Mods,
    pub quick: u8,
    pub bought: Vec<Item>,
    pub shop: Vec<Item>,
    pub offer: Vec<Reward>,
    pub rewards: Vec<Reward>,
    pub repairs: u8,
    pub retakes: u8,
    pub more_used: u8,
    pub banned_rewards: Vec<Reward>,
    pub banned_items: Vec<Item>,
    pub extra_points: u8,
    pub free_points: u8,
    /// Сколько пыли передано другим местам за эту паузу и за партию.
    pub gifted_wave: i32,
    pub gifted_total: i32,
    #[serde(with = "crate::seed_text")]
    pub offer_seed: u64,
    /// Игрок на связи. Места без связи ведёт помощник-ИИ (этап C плана).
    pub connected: bool,
}

/// Меняет местами поля экономики `State` и запись места. Дважды — как было.
fn swap(s: &mut State, e: &mut Econ) {
    use std::mem::swap;
    swap(&mut s.dust, &mut e.dust);
    swap(&mut s.dust_earned, &mut e.dust_earned);
    swap(&mut s.mods, &mut e.mods);
    swap(&mut s.quick, &mut e.quick);
    swap(&mut s.bought, &mut e.bought);
    swap(&mut s.shop, &mut e.shop);
    swap(&mut s.offer, &mut e.offer);
    swap(&mut s.rewards, &mut e.rewards);
    swap(&mut s.repairs, &mut e.repairs);
    swap(&mut s.retakes, &mut e.retakes);
    swap(&mut s.more_used, &mut e.more_used);
    swap(&mut s.banned_rewards, &mut e.banned_rewards);
    swap(&mut s.banned_items, &mut e.banned_items);
    swap(&mut s.extra_points, &mut e.extra_points);
    swap(&mut s.free_points, &mut e.free_points);
    swap(&mut s.offer_seed, &mut e.offer_seed);
}

/// Выполнить `f` с экономикой места в полях `State`. Пока `f` работает,
/// `State::seat` — это место, а `players[место]` пуст (запись лежит в полях).
/// Вне совместной партии или для чужого номера — просто `f(s)`.
pub fn with_seat<T>(s: &mut State, seat: usize, f: impl FnOnce(&mut State) -> T) -> T {
    if seat >= s.players.len() {
        return f(s);
    }
    let mut e = std::mem::take(&mut s.players[seat]);
    swap(s, &mut e);
    let before = s.seat;
    s.seat = Some(seat as u8);
    let out = f(s);
    s.seat = before;
    swap(s, &mut e);
    s.players[seat] = e;
    out
}

/// Числа предметов места `slot`. Вне совместной партии — общие `solo`. Поля
/// передаются по отдельности, чтобы вызов не занимал весь `State`, пока
/// вредители изменяются. `seat` — место, чья экономика сейчас подставлена в
/// поля `State` ([`with_seat`]).
pub fn owner_mods<'a>(solo: &'a Mods, players: &'a [Econ], seat: Option<u8>, slot: usize) -> &'a Mods {
    if players.is_empty() || seat == Some(slot as u8) {
        return solo;
    }
    players.get(slot).map_or(solo, |e| &e.mods)
}

/// «Быстрее» места `slot` (то же правило, что и у [`owner_mods`]).
pub fn owner_quick(solo: u8, players: &[Econ], seat: Option<u8>, slot: usize) -> u8 {
    if players.is_empty() || seat == Some(slot as u8) {
        return solo;
    }
    players.get(slot).map_or(solo, |e| e.quick)
}

impl Mods {
    /// Поэлементный максимум: числа, которые действуют на всю комнату (кот,
    /// луч, пыль за убийство), берутся лучшие из мест.
    pub fn best(&self, o: &Mods) -> Mods {
        Mods {
            all_hit: self.all_hit.max(o.all_hit),
            all_armor: self.all_armor.max(o.all_armor),
            all_health: self.all_health.max(o.all_health),
            all_reach: self.all_reach.max(o.all_reach),
            all_speed: self.all_speed.max(o.all_speed),
            helper_reach: self.helper_reach.max(o.helper_reach),
            helper_armor: self.helper_armor.max(o.helper_armor),
            hero_speed: self.hero_speed.max(o.hero_speed),
            hero_health: self.hero_health.max(o.hero_health),
            work_shield: self.work_shield.max(o.work_shield),
            still_guard: self.still_guard.max(o.still_guard),
            shield_extra: self.shield_extra.max(o.shield_extra),
            heal_percent: self.heal_percent.max(o.heal_percent),
            area_extra: self.area_extra.max(o.area_extra),
            slow_extra: self.slow_extra.max(o.slow_extra),
            quick_items: self.quick_items.max(o.quick_items),
            dust_per_kill: self.dust_per_kill.max(o.dust_per_kill),
            extra_lands: self.extra_lands.max(o.extra_lands),
            vs_moth: self.vs_moth.max(o.vs_moth),
            vs_mouse: self.vs_mouse.max(o.vs_mouse),
            vs_damp: self.vs_damp.max(o.vs_damp),
            beam_slow: self.beam_slow.max(o.beam_slow),
            cat_slow: self.cat_slow.max(o.cat_slow),
            thorns: self.thorns.max(o.thorns),
            pierce: self.pierce.max(o.pierce),
        }
    }
}

/// Числа всей комнаты: у одиночной партии — её `mods`, у совместной — лучшие из
/// мест (с учётом подставленной экономики).
pub fn room_mods(s: &State) -> Mods {
    if s.players.is_empty() {
        return s.mods.clone();
    }
    let mut out = Mods::default();
    for (i, e) in s.players.iter().enumerate() {
        let m = if s.seat == Some(i as u8) { &s.mods } else { &e.mods };
        out = out.best(m);
    }
    out
}

/// Кто из мест получает пыль, поднятую в точке: ближайшая стоящая карта.
pub fn nearest_seat(s: &State, x: i32, y: i32) -> usize {
    s.squad
        .iter()
        .enumerate()
        .filter(|(_, f)| !f.fallen)
        .min_by_key(|(_, f)| crate::dist2(x, y, f.x, f.y))
        .map_or(0, |(i, _)| i)
}

/// Записать пыль месту: в совместной партии — в его запись (или в поля, если она
/// сейчас подставлена), иначе в общие поля.
pub fn credit(s: &mut State, seat: usize, amount: i32) {
    if s.players.is_empty() || s.seat == Some(seat as u8) {
        s.dust += amount;
        s.dust_earned += amount;
    } else if let Some(e) = s.players.get_mut(seat) {
        e.dust += amount;
        e.dust_earned += amount;
    }
}

/// Волновая пыль и подобное: каждому месту поровну (в одиночной — общие поля).
pub fn credit_each(s: &mut State, amount: i32) {
    if s.players.is_empty() {
        s.dust += amount;
        s.dust_earned += amount;
        return;
    }
    for k in 0..s.players.len() {
        credit(s, k, amount);
    }
}

/// Команда места между волнами. Чужую карту трогать нельзя, замена помощника в
/// совместной партии закрыта (помощников нет). Остальное — прежний код команды
/// на экономике места. Отказ оставляет у вызывающего его прежнюю копию состояния.
pub fn command_seat(mut s: State, seat: usize, cmd: &crate::Command) -> Result<(State, Vec<crate::Event>), crate::Refusal> {
    use crate::Command as C;
    if s.players.is_empty() {
        return Err("notCoop");
    }
    if seat >= s.players.len() {
        return Err("noSuchSeat");
    }
    if let C::Gift { to, amount } = cmd {
        return gift(s, seat, *to, *amount);
    }
    let slot = match cmd {
        C::Pick { slot, .. } | C::Take { slot, .. } | C::Free { slot, .. } | C::MoreUpgrades { slot } | C::RemoveUpgrade { slot, .. } | C::Retake { slot }
        | C::BuyWeapon { slot, .. } | C::DiscardWeapon { slot, .. } | C::SellWeapon { slot, .. } => Some(*slot),
        C::Replace { .. } => return Err("coopNoReplace"),
        _ => None,
    };
    if slot.is_some_and(|k| usize::from(k) != seat) {
        return Err("notYourCard");
    }
    let mut e = std::mem::take(&mut s.players[seat]);
    swap(&mut s, &mut e);
    s.seat = Some(seat as u8);
    let (mut s, ev) = crate::command(s, cmd)?;
    s.seat = None;
    swap(&mut s, &mut e);
    s.players[seat] = e;
    Ok((s, ev))
}

// ── Масштаб по числу мест ───────────────────────────────────────────────

/// На сколько процентов больше вредителей в группе: 100 для одного места и одиночной партии.
pub fn count_percent(s: &State) -> i32 {
    match s.players.len() {
        0 | 1 => 100,
        2 => s.balance.coop.count_pair,
        _ => s.balance.coop.count_trio,
    }
}

/// Здоровье вредителей, %.
pub fn hp_percent(s: &State) -> i32 {
    let c = &s.balance.coop;
    match s.players.len() {
        0 | 1 => 100,
        2 => c.hp_pair * if s.hard { c.hard_hp_pair } else { 100 } / 100,
        _ => c.hp_trio * if s.hard { c.hard_hp_trio } else { 100 } / 100,
    }
}

// ── Возрождение, передача пыли, отвал ───────────────────────────────────

/// Павшую карту возрождает союзник: стоит рядом `coop.reviveSteps` шагов подряд
/// (без него ход убывает на `coop.reviveDecay` в шаг). Карта встаёт с долей здоровья.
pub fn revive(s: &mut State, ev: &mut Vec<Event>) {
    let c = s.balance.coop.clone();
    let range2 = i64::from(c.revive_range) * i64::from(c.revive_range);
    for j in 0..s.squad.len() {
        if !s.squad[j].fallen {
            s.squad[j].revive = 0;
            continue;
        }
        let (x, y) = (s.squad[j].x, s.squad[j].y);
        let helper = s
            .squad
            .iter()
            .enumerate()
            .filter(|(i, f)| *i != j && !f.fallen && crate::dist2(x, y, f.x, f.y) <= range2)
            .map(|(i, _)| i)
            .next();
        let f = &mut s.squad[j];
        match helper {
            Some(by) => {
                f.revive = f.revive.saturating_add(1);
                if i32::from(f.revive) >= c.revive_steps {
                    f.revive = 0;
                    f.fallen = false;
                    f.hp = (f.max_hp * c.revive_percent / 100).max(1);
                    ev.push(Event::Revived { slot: j as u8, by: by as u8, hp: f.hp });
                }
            }
            None => f.revive = f.revive.saturating_sub(c.revive_decay.max(0) as u16),
        }
    }
}

/// Передать пыль: между волнами, не себе, в пределах своей пыли и пределов за паузу и за партию.
fn gift(mut s: State, seat: usize, to: u8, amount: i32) -> Result<(State, Vec<Event>), crate::Refusal> {
    if s.phase != crate::Phase::Ready {
        return Err("notBetweenWaves");
    }
    let to = usize::from(to);
    if to >= s.players.len() || to == seat {
        return Err("noSuchSeat");
    }
    if amount <= 0 {
        return Err("badAmount");
    }
    let c = s.balance.coop.clone();
    let from = &s.players[seat];
    if from.dust < amount {
        return Err("noDust");
    }
    if from.gifted_wave + amount > c.gift_wave || from.gifted_total + amount > c.gift_game {
        return Err("giftLimit");
    }
    let from = &mut s.players[seat];
    from.dust -= amount;
    from.gifted_wave += amount;
    from.gifted_total += amount;
    s.players[to].dust += amount;
    Ok((s, vec![Event::Gifted { from: seat as u8, to: to as u8, amount }]))
}

/// Связь места появилась или пропала. Без связи карту ведёт помощник-ИИ.
pub fn set_connected(s: &mut State, seat: usize, connected: bool) {
    if let Some(e) = s.players.get_mut(seat) {
        e.connected = connected;
    }
}

/// Ввод помощника-ИИ для места без связи: целится в ближайшего вредителя, способности срабатывают сами, карта стоит.
pub fn ai_input(s: &State, seat: usize) -> Input {
    let Some(f) = s.squad.get(seat) else { return Input::default() };
    let nearest = s.pests.iter().filter(|p| p.hp > 0 && p.kind.targetable()).min_by_key(|p| crate::dist2(p.x, p.y, f.x, f.y));
    let (ax, ay) = nearest.map_or((f.x, f.y), |p| (p.x, p.y));
    Input { aim_x: ax, aim_y: ay, auto: true, ..Input::default() }
}

/// Выполнить `f` над состоянием с экономикой места в полях (для бота и проверок).
pub fn run_seat(mut s: State, seat: usize, f: impl FnOnce(State) -> State) -> State {
    if seat >= s.players.len() {
        return f(s);
    }
    let mut e = std::mem::take(&mut s.players[seat]);
    swap(&mut s, &mut e);
    s.seat = Some(seat as u8);
    let mut s = f(s);
    s.seat = None;
    swap(&mut s, &mut e);
    s.players[seat] = e;
    s
}
