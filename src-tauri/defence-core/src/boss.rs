//! Боссы волн (TASKS-WORK-DEFENCE.md § 9). Босс выходит, когда в волне не
//! осталось вредителей, и волна кончается его гибелью.
//!
//! Первая волна — солнечный босс: медленно едет по периметру комнаты и пускает
//! лучи из того места, где стоит. Луч идёт к работе и поджигает её. Карта на
//! линии луча отражает его в босса (зеркала есть у всех трёх карт); пока карта
//! на линии, луч стоит.

use serde::{Deserialize, Serialize};

use crate::ground::CELL;
use crate::*;

// Числа босса лежат в `State::balance.boss` (значения по умолчанию — в `balance.rs`).

const BOSS_Y: i32 = EDGE + 700;

/// Поправка на размер отряда, в процентах: босс рассчитан на трёх карт (одна
/// тушит, две стоят на линиях лучей), поэтому у отряда меньше трёх лучи реже и
/// медленнее, а здоровья у босса меньше.
pub(crate) fn pace(s: &State) -> i32 {
    let b = &s.balance.boss;
    match s.squad.len() {
        0 | 1 => b.pace_solo,
        2 => b.pace_pair,
        _ => b.pace_trio,
    }
}

fn hp_share(s: &State) -> i32 {
    let b = &s.balance.boss;
    match s.squad.len() {
        0 | 1 => b.hp_share_solo,
        2 => b.hp_share_pair,
        _ => b.hp_share_trio,
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Boss {
    /// Номер вредителя-босса в `State::pests`.
    pub id: u32,
    pub kind: PestKind,
    /// 0 — больше двух третей здоровья, 1 — больше трети, 2 — меньше.
    pub phase: u8,
    /// Шагов до ближайшего луча.
    pub next_beam: u16,
    /// Шагов до вызова вредителей.
    pub next_summon: u16,
    /// Сколько тысячных прошёл босс по периметру от верхней середины.
    #[serde(default)]
    pub walk: i32,
}

/// Отступ пути босса от стен комнаты.
const BOSS_INSET: i32 = BOSS_Y;
/// Хард: путь не опускается ближе этого к работе, чтобы у луча была длина для зеркала.
const BOSS_WORK_GAP: i32 = 5500;

/// Прямоугольник пути босса: левый, верхний, правый, нижний края.
fn track(room: Room) -> (i32, i32, i32, i32) {
    let bottom = (room.h() - BOSS_INSET).min(room.cy() - BOSS_WORK_GAP).max(BOSS_INSET + CELL);
    (BOSS_INSET, BOSS_INSET, room.w() - BOSS_INSET, bottom)
}

fn track_len(room: Room) -> i32 {
    let (l, t, r, b) = track(room);
    2 * ((r - l) + (b - t))
}

/// Точка пути на расстоянии `walk` по часовой стрелке от верхней середины.
fn track_at(room: Room, walk: i32) -> (i32, i32) {
    let (l, t, r, b) = track(room);
    let len = track_len(room);
    let mut d = (walk + (room.cx() - l)).rem_euclid(len);
    let w = r - l;
    let h = b - t;
    if d <= w {
        return (l + d, t);
    }
    d -= w;
    if d <= h {
        return (r, t + d);
    }
    d -= h;
    if d <= w {
        return (r - d, b);
    }
    d -= w;
    (l, b - d)
}

/// У какой стены сейчас босс: нужно событию луча.
fn side_of(room: Room, x: i32, y: i32) -> Side {
    let (l, t, r, b) = track(room);
    let near = [(Side::Top, (y - t).abs()), (Side::Right, (r - x).abs()), (Side::Bottom, (b - y).abs()), (Side::Left, (x - l).abs())];
    near.into_iter().min_by_key(|&(_, d)| d).map_or(Side::Top, |(s, _)| s)
}

/// Какой босс в конце волны `wave` (с нуля). Пока готов только первый.
pub fn kind_for(wave: u8) -> Option<PestKind> {
    match wave {
        0 => Some(PestKind::SunBoss),
        _ => None,
    }
}

/// Какой босс в конце волны `wave` в этой партии. Хард: солнечный босс в каждой
/// `boss_every`-й волне (по умолчанию шестой и двенадцатой).
pub fn kind_in(s: &State, wave: u8) -> Option<PestKind> {
    if s.timed() {
        let every = s.balance.hard.boss_every.clamp(1, 255) as u8;
        return (wave % every == every - 1).then_some(PestKind::SunBoss);
    }
    kind_for(wave)
}

/// Босс этой волны ещё не выходил: волна не может кончиться.
pub fn pending(s: &State) -> bool {
    kind_in(s, s.wave).is_some() && !s.boss_called
}

/// Сторона окна. Хард: нижнего окна нет — оно у самой работы, лучу не от чего отражаться.
fn pick_side(seed: &mut u64, hard: bool) -> Side {
    match rng::next(seed) % 4 {
        0 => Side::Top,
        1 => Side::Right,
        2 if hard => Side::Top,
        2 => Side::Bottom,
        _ => Side::Left,
    }
}

/// Карта на линии «окно — работа»: она отражает луч.
pub(crate) fn covering(s: &State, ox: i32, oy: i32) -> Option<u8> {
    let r2 = (i64::from(s.balance.pests.sunbeam_block) + FIGHTER_RADIUS as i64).pow(2);
    s.squad
        .iter()
        .find(|f| !f.fallen && segment_dist2(f.x, f.y, ox, oy, s.room.cx(), s.room.cy()) <= r2)
        .map(|f| f.slot)
}

/// Выход босса: когда все вредители волны побиты и больше не выйдут.
pub fn call(s: &mut State, ev: &mut Vec<Event>) {
    let Some(kind) = kind_in(s, s.wave) else { return };
    if s.boss_called {
        return;
    }
    // Спокойный: босс выходит, когда вредители волны побиты. Хард: через `boss_at` шагов,
    // вредители при этом продолжают выходить.
    let ready = if s.timed() { s.tick >= s.boss_at } else { s.spawns.is_empty() && s.pests.is_empty() };
    if !ready {
        return;
    }
    s.boss_called = true;
    let hp = scaled_hp(s, kind) * hp_share(s) / 100;
    let start = track_at(s.room, 0);
    let id = s.next_id;
    s.next_id += 1;
    s.pests.push(Pest {
        id,
        kind,
        x: start.0,
        y: start.1,
        hp,
        max_hp: hp,
        cooldown: 0,
        target: Target::Work,
        slow_left: 0,
        deep: 0,
        wx: start.0,
        wy: start.1,
        blocked: 0,
        drip: 0,
        life: 0,
        speed: waves::FULL,
        variant: 0,
        windup: 0,
        loot: 0,
        kx: 0,
        ky: 0,
    });
    let bb = s.balance.boss.clone();
    let first = ((bb.intro + bb.period_1) * pace(s) / 100).clamp(1, 65535) as u16;
    s.boss = Some(Boss { id, kind, phase: 0, next_beam: first, next_summon: bb.summon_every.clamp(1, 65535) as u16, walk: 0 });
    ev.push(Event::BossAppears { id, x: start.0, y: start.1 });
}

/// Один шаг босса: отражения, фаза, лучи, вызов вредителей.
pub fn act(s: &mut State, ev: &mut Vec<Event>) {
    let Some(mut b) = s.boss.take() else { return };
    let bal = s.balance.clone();
    let bb = &bal.boss;
    let alive = s.pests.iter().find(|p| p.id == b.id).filter(|p| p.hp > 0).map(|p| (p.hp, p.max_hp));
    let Some((hp, max)) = alive else {
        // Босс пал: его лучи гаснут. Боссом это поле больше не занято.
        for p in s.pests.iter_mut().filter(|p| p.kind == PestKind::FireBeam) {
            p.hp = 0;
        }
        return;
    };

    // Босс едет по периметру: полный круг за `boss.lap` шагов.
    let len = track_len(s.room);
    b.walk = (b.walk + (i64::from(len) / i64::from(bb.lap.max(1))).max(1) as i32).rem_euclid(len);
    let (bx, by) = track_at(s.room, b.walk);
    if let Some(p) = s.pests.iter_mut().find(|p| p.id == b.id) {
        (p.x, p.y, p.wx, p.wy) = (bx, by, bx, by);
    }

    if s.tick.is_multiple_of(bb.reflect_every.max(1) as u32) {
        let hits: Vec<(u8, i32, i32)> = s
            .pests
            .iter()
            .filter(|p| p.kind == PestKind::FireBeam && p.hp > 0)
            .filter_map(|p| covering(s, p.wx, p.wy))
            .filter_map(|slot| s.squad.get(slot as usize).map(|f| (slot, f.x, f.y)))
            .collect();
        for (slot, x, y) in hits {
            // Отражённый луч бьёт босса числами владельца карты, а не общими.
            let m = crate::coop::owner_mods(&s.mods, &s.players, s.seat, usize::from(slot)).clone();
            if let Some(p) = s.pests.iter_mut().find(|p| p.id == b.id) {
                hurt_pest(p, &m, &bal, Who::Fighter(slot), bb.reflect_hit, true, Src::Mirror, s.trace, ev);
                ev.push(Event::Reflected { slot, x, y, bx: p.x, by: p.y });
            }
        }
    }

    let phase = if hp * 3 > max * 2 {
        0
    } else if hp * 3 > max {
        1
    } else {
        2
    };
    if phase != b.phase {
        b.phase = phase;
        ev.push(Event::BossPhase { phase });
    }

    b.next_beam = b.next_beam.saturating_sub(1);
    if b.next_beam == 0 {
        // Первая волна — по одному лучу; позже в последней фазе по два.
        let count = if phase >= 2 && s.wave > 0 { bb.last_phase_beams.max(1) } else { 1 };
        for _ in 0..count {
            fire(s, b.id, ev);
        }
        let period = [bb.period_1, bb.period_2, bb.period_3][phase as usize];
        b.next_beam = (period * pace(s) / 100).clamp(1, 65535) as u16;
    }

    b.next_summon = b.next_summon.saturating_sub(1);
    if b.next_summon == 0 {
        b.next_summon = bb.summon_every.clamp(1, 65535) as u16;
        let crowd = s.pests.iter().filter(|p| !p.kind.is_beam() && p.kind != PestKind::SunBoss).count();
        if phase >= 1 && crowd + s.spawns.len() < bb.summon_cap.max(0) as usize {
            summon(s, phase);
        }
    }
    s.boss = Some(b);
}

fn fire(s: &mut State, boss_id: u32, ev: &mut Vec<Event>) {
    let Some((x, y)) = s.pests.iter().find(|p| p.id == boss_id).map(|p| (p.x, p.y)) else { return };
    let side = side_of(s.room, x, y);
    let id = s.next_id;
    s.next_id += 1;
    s.pests.push(Pest {
        id,
        kind: PestKind::FireBeam,
        x,
        y,
        hp: 1,
        max_hp: 1,
        cooldown: 0,
        target: Target::Work,
        slow_left: 0,
        deep: 0,
        wx: x,
        wy: y,
        blocked: 0,
        drip: 0,
        life: s.balance.boss.beam_life.clamp(0, 65535) as u16,
        speed: waves::FULL,
        variant: 0,
        windup: 0,
        loot: 0,
        kx: 0,
        ky: 0,
    });
    ev.push(Event::BossBeam { id: boss_id, side, x, y });
}

fn summon(s: &mut State, phase: u8) {
    let at = s.tick + 1;
    let timed = s.timed();
    let side = pick_side(&mut s.seed, timed);
    let bb = &s.balance.boss;
    let mut kinds = vec![PestKind::Mouse; bb.summon_mice.max(0) as usize];
    if phase >= 2 {
        kinds.extend(vec![PestKind::Moth; bb.summon_moths.max(0) as usize]);
    }
    for (i, kind) in kinds.into_iter().enumerate() {
        s.spawns.push(Spawn::edge(at + i as u32 * waves::GAP, kind, side, waves::FULL));
    }
    s.spawns.sort_by_key(|sp| sp.at);
}

/// Луч босса идёт от босса к работе. Пока на линии стоит карта, луч стоит и
/// отражается в босса; ширма гасит его сразу. Дойдя, жжёт работу и поджигает её.
pub fn beam_act(s: &mut State, j: usize, ev: &mut Vec<Event>) {
    let bal = s.balance.clone();
    let n = bal.pest(PestKind::FireBeam);
    let (px, py) = (s.pests[j].x, s.pests[j].y);
    let (ox, oy) = (s.pests[j].wx, s.pests[j].wy);
    let screened = ground::screen_between(s.room, &s.lands, ox, oy, s.room.cx(), s.room.cy());
    let reflected = covering(s, ox, oy).is_some();
    let first = if s.wave == 0 { bal.boss.first_wave_speed } else { bal.boss.beam_speed };
    let speed = (n.speed * first / 100 * 100 / pace(s) / (1 + crate::coop::room_mods(s).beam_slow)).max(1);
    let p = &mut s.pests[j];
    p.life = p.life.saturating_sub(1);
    if screened || p.life == 0 {
        p.hp = 0;
        return;
    }
    if reflected {
        return;
    }
    p.cooldown = p.cooldown.saturating_sub(1);
    let reach = n.range + WORK_RADIUS;
    let d = dist(px, py, s.room.cx(), s.room.cy());
    if d > reach + ARRIVED {
        let (dx, dy) = toward(px, py, s.room.cx(), s.room.cy(), speed.min(d - reach));
        (p.x, p.y) = (px + dx, py + dy);
        return;
    }
    if p.cooldown > 0 {
        return;
    }
    p.cooldown = n.period;
    let id = p.id;
    hurt_work(s, n.hit * bal.against(PestKind::FireBeam, s.work.material) / 100, Who::Pest(id), px, py, ev);
    // Каждый луч поджигает один раз: `blocked` — уже поджёг.
    if s.work_shield == 0 && s.pests[j].blocked == 0 {
        s.pests[j].blocked = 1;
        let before = s.work.fire;
        s.work.fire = (before + 1).min(bal.boss.fire_max.clamp(0, 255) as u8);
        if s.work.fire != before {
            if before == 0 {
                ev.push(Event::WorkBurning);
            }
            ev.push(Event::FireLevel { level: s.work.fire });
        }
    }
}

/// Горящая работа теряет здоровье. Сухая соль рядом гасит огонь сразу;
/// управляемая карта у работы с мышью на работе гасит его по ступени за
/// `QUENCH_STEPS`, без неё прогресс медленно убывает.
pub fn burn(s: &mut State, input: &Input, ev: &mut Vec<Event>) {
    let bal = s.balance.clone();
    let bb = &bal.boss;
    if s.work.fire == 0 {
        s.work.quench = 0;
        return;
    }
    let salted = s.lands.iter().any(|l| {
        let (x, y) = l.center();
        l.kind == LandKind::Salt && dist(x, y, s.room.cx(), s.room.cy()) <= WORK_RADIUS + bb.salt_reach
    });
    if salted {
        s.work.fire = 0;
        s.work.quench = 0;
        ev.push(Event::FireLevel { level: 0 });
        ev.push(Event::WorkExtinguished);
        return;
    }
    let (ax, ay) = clamp_room(s.room, input.aim_x, input.aim_y);
    let at_work = s
        .squad
        .get(s.control as usize)
        .is_some_and(|f| !f.fallen && dist(f.x, f.y, s.room.cx(), s.room.cy()) <= WORK_RADIUS + FIGHTER_RADIUS + bb.quench_reach);
    let aimed = dist(ax, ay, s.room.cx(), s.room.cy()) <= WORK_RADIUS + bb.quench_aim;
    if at_work && aimed {
        s.work.quench += 1;
        if i32::from(s.work.quench) >= bb.quench_steps {
            s.work.quench = 0;
            s.work.fire -= 1;
            ev.push(Event::FireLevel { level: s.work.fire });
            if s.work.fire == 0 {
                ev.push(Event::WorkExtinguished);
                return;
            }
        }
    } else {
        s.work.quench = s.work.quench.saturating_sub(1);
    }
    if s.tick.is_multiple_of(bb.burn_every.max(1) as u32) {
        hurt_work(s, bb.burn_hit * i32::from(s.work.fire), Who::Work, s.room.cx(), s.room.cy(), ev);
    }
}
