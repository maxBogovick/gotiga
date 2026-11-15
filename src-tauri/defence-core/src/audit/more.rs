//! Проверки второй очереди: необычные команды между волнами, свойства выстрела
//! (цепь, взрыв, раскол, возврат, рикошет), огонь и босс. Считают ожидаемое из входных
//! чисел записи (`Tables`), движок не вызывают.
//!
//! - `cmd.sell`, `cmd.retake`, `cmd.replace`, `cmd.more`, `cmd.remove` — цена, возврат,
//!   что изменилось в карте и в предложениях;
//! - `ban.*` — убранный вариант не возвращается до конца партии;
//! - `fx.*` — свойство выстрела сработало, только если оно включено, и на столько, на сколько задано;
//! - `fire.*`, `boss.*` — события огня и босса сходятся со снимком и друг с другом.

use super::{Ctx, Sev};
use crate::protocol::{Rec, ShotInfo, Snap};
use crate::trace::{Calc, Src};
use crate::{Command, Event, PestKind, ShotFxKind, Who};

/// Состояние проверок второй очереди.
#[derive(Default)]
pub(super) struct More {
    pub more_used: i32,
    pub retakes: i32,
    pub removed: i32,
    pub banned_items: Vec<crate::shop::Item>,
    pub banned_rewards: Vec<crate::Reward>,
    pub banned_ups: Vec<(u8, crate::upgrades::Up)>,
    /// База последнего попадания выстрела: номер выстрела → база урона.
    pub shot_base: std::collections::HashMap<u32, i32>,
    /// Цепь текущего попадания: номер выстрела → (ожидаемый урон без округления вверх, сколько прыжков).
    pub chain: std::collections::HashMap<u32, (i32, i32)>,
    pub frags_made: i32,
    pub splits_fx: i32,
    pub fire: u8,
    pub boss_alive: bool,
    pub boss_phase: u8,
    pub beams: u32,
    /// Фаза босса, которую снимок потребовал, а событие ещё не пришло.
    pub owed: Option<u8>,
    /// Осколки, записанные с последнего снимка: шаг и урон.
    pub frags: Vec<(u32, i32)>,
    /// Попадания выстрелов с последнего снимка: шаг и база урона.
    pub shot_hits: Vec<(u32, i32)>,
    /// Загорание объявлено, уровень огня ещё нет.
    pub burning: bool,
}

fn warn(c: &mut Ctx, code: &str, m: String) {
    c.find(code, Sev::Warn, m);
}

pub(super) fn new_wave(c: &mut Ctx) {
    c.more.boss_alive = false;
    c.more.boss_phase = 0;
    c.more.beams = 0;
    // Выстрелы прошлой волны не живут дольше неё: без этого таблицы растут на всю партию.
    c.more.shot_base.clear();
    c.more.chain.clear();
}

pub(super) fn shot_made(c: &mut Ctx, rec: &Rec, sh: &ShotInfo) {
    if sh.frag {
        c.more.frags.push((rec.tick, sh.damage));
        c.more.frags_made += 1;
        c.note("fx.frag");
        if !c.tables.shots.iter().any(|n| n.split > 0) {
            c.err("fx.unexpected", format!("осколок выстрела {}, а ни у одной карты раскол не включён", sh.id));
        }
    }
}

/// Попадание по вредителю: база урона выстрела, цепи и взрыва.
pub(super) fn shot_calc(c: &mut Ctx, k: &Calc) {
    let Who::Fighter(slot) = k.by else { return };
    let Some(nums) = c.tables.shots.get(slot as usize).cloned() else { return };
    match k.src {
        Some(Src::Shot(id)) => {
            let tick = c.tick;
            c.more.shot_hits.push((tick, k.base));
            c.more.shot_base.insert(id, k.base);
            c.more.chain.insert(id, (k.base, 0));
        }
        Some(Src::Chain(id)) => {
            c.note("fx.chain");
            if nums.chain_jumps == 0 {
                c.err("fx.unexpected", format!("цепь от выстрела {id}, а у карты {slot} цепь не включена"));
                return;
            }
            let Some((prev, n)) = c.more.chain.get(&id).copied() else {
                c.err("fx.chain", format!("цепь от выстрела {id} без самого попадания"));
                return;
            };
            let want_run = prev * nums.chain_percent / 100;
            let want = want_run.max(1);
            if k.base != want {
                c.err("fx.chain", format!("цепь выстрела {id}, прыжок {}: база {}, а должна быть {} % от {prev} = {want}", n + 1, k.base, nums.chain_percent));
            }
            if n + 1 > nums.chain_jumps {
                c.err("fx.chain", format!("цепь выстрела {id}: {} прыжков, а задано {}", n + 1, nums.chain_jumps));
            }
            c.more.chain.insert(id, (want_run, n + 1));
        }
        Some(Src::Blast(id)) => {
            c.note("fx.blast");
            if nums.blast_radius == 0 {
                c.err("fx.unexpected", format!("взрыв выстрела {id}, а у карты {slot} взрыв не включён"));
                return;
            }
            if let Some(&shot) = c.more.shot_base.get(&id) {
                let want = (shot * nums.blast_percent / 100).max(1);
                if k.base != want {
                    c.err("fx.blast", format!("взрыв выстрела {id}: база {}, а должна быть {} % от {shot} = {want}", k.base, nums.blast_percent));
                }
            } else {
                c.err("fx.blast", format!("взрыв выстрела {id} без самого попадания"));
            }
        }
        _ => {}
    }
}

pub(super) fn event(c: &mut Ctx, e: &Event) {
    match e {
        Event::ShotFx { kind, x, y, x2, y2 } => {
            c.note("fx.event");
            let any = |f: &dyn Fn(&crate::protocol::ShotNums) -> bool| c.tables.shots.iter().any(f);
            let on = match kind {
                ShotFxKind::Chain => any(&|n| n.chain_jumps > 0),
                ShotFxKind::Blast => any(&|n| n.blast_radius > 0),
                ShotFxKind::Split => any(&|n| n.split > 0),
                ShotFxKind::Return => any(&|n| n.boomerang > 0),
                ShotFxKind::Ricochet => any(&|n| n.bounces > 0),
            };
            // Оружие тоже даёт цепь, взрыв и возврат; чьё именно, по событию не видно.
            if !(on || c.tables.weapons_on && matches!(kind, ShotFxKind::Chain | ShotFxKind::Blast | ShotFxKind::Return)) {
                c.err("fx.unexpected", format!("{kind:?}: событие есть, а ни у одной карты свойство не включено"));
            }
            match kind {
                ShotFxKind::Chain => {
                    let max = c.tables.shots.iter().map(|n| n.chain_radius).max().unwrap_or(0).max(c.tables.weapon_chain_reach);
                    let d = crate::dist(*x, *y, *x2, *y2);
                    if d > max + 1 {
                        c.err("fx.chain", format!("прыжок цепи на {d}, а радиус не больше {max}"));
                    }
                }
                ShotFxKind::Blast => {
                    if !(c.tables.shots.iter().any(|n| n.blast_radius == *x2) || c.tables.weapons_on && c.tables.weapon_blasts.contains(x2)) {
                        c.err("fx.blast", format!("радиус взрыва {x2}, а у карт: {:?}", c.tables.shots.iter().map(|n| n.blast_radius).collect::<Vec<_>>()));
                    }
                }
                ShotFxKind::Split => c.more.splits_fx += 1,
                _ => {}
            }
        }
        Event::WaveCleared { .. } => {
            c.more.more_used = 0;
        }
        Event::FireLevel { level } => {
            c.note("fire.level");
            if *level > 3 || *level == c.more.fire {
                c.err("fire.level", format!("уровень огня {} → {level}: вне предела или без изменения", c.more.fire));
            }
            if c.more.fire == 0 && *level > 0 && !c.more.burning {
                c.err("fire.burning", format!("огонь 0 → {level} без события «работа загорелась»"));
            }
            c.more.burning = false;
            c.more.fire = *level;
        }
        Event::WorkBurning => {
            c.note("fire.burning");
            if c.more.fire != 0 {
                c.err("fire.burning", format!("работа загорелась при уровне огня {}", c.more.fire));
            }
            c.more.burning = true;
        }
        Event::WorkExtinguished => {
            c.note("fire.out");
            if c.more.fire != 0 {
                c.err("fire.out", format!("огонь погас, а уровень по событиям {}", c.more.fire));
            }
        }
        Event::BossAppears { .. } => {
            c.note("boss.appears");
            if c.more.boss_alive {
                c.err("boss.appears", "босс вышел второй раз за волну".to_string());
            }
            c.more.boss_alive = true;
            c.more.boss_phase = 0;
        }
        Event::BossPhase { phase } => {
            c.note("boss.phase");
            if !c.more.boss_alive || *phase != c.more.boss_phase + 1 || *phase > 2 {
                c.err("boss.phase", format!("фаза босса {phase} после {}, босс жив: {}", c.more.boss_phase, c.more.boss_alive));
            }
            c.more.boss_phase = *phase;
        }
        Event::BossBeam { .. } => {
            c.note("boss.beam");
            if !c.more.boss_alive {
                c.err("boss.beam", "луч босса без босса".to_string());
            }
            c.more.beams += 1;
        }
        Event::Reflected { .. } => {
            c.note("boss.reflect");
            if !c.more.boss_alive || c.more.beams == 0 {
                c.err("boss.reflect", format!("карта отразила луч, а босс жив: {}, лучей было {}", c.more.boss_alive, c.more.beams));
            }
        }
        _ => {}
    }
}

/// Снимок: огонь сошёлся с событиями, убранные варианты не вернулись, босс и его фазы.
pub(super) fn snapshot(c: &mut Ctx, s: &Snap) {
    if c.prev.is_some() {
        c.note("fire.snap");
        if s.work_fire != c.more.fire {
            c.err("fire.snap", format!("огонь в снимке {}, а по событиям {}", s.work_fire, c.more.fire));
            c.more.fire = s.work_fire;
        }
    } else {
        c.more.fire = s.work_fire;
    }
    for it in &s.shop {
        if c.more.banned_items.contains(it) {
            c.err("ban.item", format!("убранный предмет {it:?} снова в предложении"));
        }
    }
    for r in &s.offer {
        if c.more.banned_rewards.contains(r) {
            c.err("ban.reward", format!("убранная награда {r:?} снова в предложении"));
        }
    }
    for (slot, up) in c.more.banned_ups.clone() {
        if s.squad.get(slot as usize).is_some_and(|f| f.menu.contains(&up)) {
            c.err("ban.upgrade", format!("убранное улучшение {up:?} снова в предложении карты {slot}"));
        }
    }
    c.note("ban.snap");
    // Осколков не больше, чем раскол разрешает: часть могла родиться и пропасть в том же шаге.
    // Сравнение здесь, а не в событии: запись выстрела идёт раньше событий своего шага.
    let most = c.tables.shots.iter().map(|n| n.split).max().unwrap_or(0);
    c.note("fx.split");
    // Урон осколка равен проценту от урона выстрела, который раскололся (в том же шаге).
    let frags = std::mem::take(&mut c.more.frags);
    let hits = std::mem::take(&mut c.more.shot_hits);
    let pcts: Vec<i32> = c.tables.shots.iter().filter(|n| n.split > 0).map(|n| n.split_percent).collect();
    for (tick, dmg) in frags {
        c.note("fx.frag.damage");
        let ok = hits.iter().any(|&(t, base)| t == tick && pcts.iter().any(|&p| (base * p / 100).max(1) == dmg));
        if !ok {
            c.err("fx.frag.damage", format!("шаг {tick}: осколок с уроном {dmg}, а ни один выстрел этого шага не даёт такого при проценте {pcts:?}"));
        }
    }
    if c.more.frags_made > c.more.splits_fx * most {
        let m = format!("осколков {}, а расколов {} по {most} не даёт столько", c.more.frags_made, c.more.splits_fx);
        c.err("fx.split", m);
    }
    // Босс и его здоровье: фаза объявляется в шаге после того, как здоровье упало ниже порога,
    // поэтому долг по фазе должен закрыться к следующему снимку.
    if let Some(b) = s.pests.iter().find(|p| p.kind == PestKind::SunBoss) {
        c.note("boss.phase.hp");
        let (hp, max) = (i64::from(b.hp), i64::from(b.max_hp));
        let need: u8 = if hp * 3 > max * 2 {
            0
        } else if hp * 3 > max {
            1
        } else {
            2
        };
        if need > c.more.boss_phase {
            if c.more.owed == Some(need) {
                c.err("boss.phase", format!("босс на {hp}/{max}, нужна фаза {need}, а объявлена {} уже секунду", c.more.boss_phase));
            }
            c.more.owed = Some(need);
        } else {
            c.more.owed = None;
        }
    } else {
        c.more.owed = None;
    }
}

pub(super) fn command(c: &mut Ctx, cmd: &Command, events: &[Event], before: &Snap, after: &Snap) {
    // Починка и награда «Починка работы» гасят огонь без события: между волнами это не нужно показывать.
    c.more.fire = after.work_fire;
    for e in events {
        match e {
            Event::Sold { item, refund } => {
                c.note("cmd.sell");
                let price = c.tables.prices.iter().find(|(i, _)| i == item).map_or(0, |(_, p)| *p);
                let want = price * c.tables.sell_percent / 100;
                if *refund != want {
                    c.err("cmd.sell", format!("продан {item:?}: возвращено {refund}, а {} % от {price} = {want}", c.tables.sell_percent));
                }
                let (nb, na) = (before.bought.iter().filter(|i| *i == item).count(), after.bought.iter().filter(|i| *i == item).count());
                if na + 1 != nb || after.bought.len() + 1 != before.bought.len() {
                    c.err("cmd.sell", format!("после продажи {item:?} в купленных {nb} → {na} (всего {} → {})", before.bought.len(), after.bought.len()));
                }
            }
            Event::Retaken { slot, price } => {
                c.note("cmd.retake");
                let want = c.tables.retake_price + c.tables.retake_step * c.more.retakes;
                if *price != want {
                    c.err("cmd.retake", format!("«Вернуть очко»: цена {price}, а должна быть {} + {} × {} = {want}", c.tables.retake_price, c.tables.retake_step, c.more.retakes));
                }
                c.more.retakes += 1;
                if let (Some(b), Some(a)) = (before.squad.get(*slot as usize), after.squad.get(*slot as usize)) {
                    let ok = a.ups.len() + 1 == b.ups.len() && a.ups[..] == b.ups[..a.ups.len()] && a.points == b.points + 1;
                    if !ok {
                        c.err("cmd.retake", format!("карта {slot}: улучшений {} → {}, очков {} → {}; вернуться должно последнее", b.ups.len(), a.ups.len(), b.points, a.points));
                    }
                }
            }
            Event::Replaced { slot, price } => {
                c.note("cmd.replace");
                if *price != c.tables.replace_price {
                    c.err("cmd.replace", format!("замена: цена {price}, а по числам {}", c.tables.replace_price));
                }
                if *slot == 0 {
                    c.err("cmd.replace", "заменён герой: заменять можно только помощников".to_string());
                }
                if let (Some(b), Some(a)) = (before.squad.get(*slot as usize), after.squad.get(*slot as usize))
                    && a.points != b.points
                {
                    c.err("cmd.replace", format!("замена потеряла очки улучшений карты {slot}: {} → {}", b.points, a.points));
                }
            }
            Event::MoreOptions { of, price } => {
                c.note("cmd.more");
                let want = c.tables.more_price + c.tables.more_step * c.more.more_used;
                if *price != want {
                    c.err("cmd.more", format!("«Другие варианты»: цена {price}, а должна быть {} + {} × {} = {want}", c.tables.more_price, c.tables.more_step, c.more.more_used));
                }
                c.more.more_used += 1;
                let same = match of {
                    crate::OfferKind::Rewards if !matches!(cmd, Command::MoreUpgrades { .. }) => !before.offer.is_empty() && before.offer == after.offer,
                    crate::OfferKind::Shop => !before.shop.is_empty() && before.shop == after.shop,
                    _ => false,
                };
                if same {
                    warn(c, "cmd.more.same", format!("«Другие варианты» ({of:?}) оставили те же варианты"));
                }
            }
            Event::Removed { of, index } => {
                c.note("cmd.remove");
                c.more.removed += 1;
                if c.more.removed > c.tables.remove_max {
                    c.err("cmd.remove", format!("убрано вариантов {}, а можно не больше {}", c.more.removed, c.tables.remove_max));
                }
                match of {
                    crate::OfferKind::Rewards => {
                        if let Some(r) = before.offer.get(*index as usize) {
                            c.more.banned_rewards.push(*r);
                            if after.offer.contains(r) {
                                c.err("cmd.remove", format!("убранная награда {r:?} осталась в предложении"));
                            }
                        }
                    }
                    crate::OfferKind::Shop => {
                        if let Some(i) = before.shop.get(*index as usize) {
                            c.more.banned_items.push(*i);
                            if after.shop.contains(i) {
                                c.err("cmd.remove", format!("убранный предмет {i:?} остался в предложении"));
                            }
                        }
                    }
                }
            }
            Event::RemovedUpgrade { slot, up } => {
                c.note("cmd.remove");
                c.more.removed += 1;
                if c.more.removed > c.tables.remove_max {
                    c.err("cmd.remove", format!("убрано вариантов {}, а можно не больше {}", c.more.removed, c.tables.remove_max));
                }
                c.more.banned_ups.push((*slot, *up));
                if after.squad.get(*slot as usize).is_some_and(|f| f.menu.contains(up)) {
                    c.err("cmd.remove", format!("убранное улучшение {up:?} осталось в предложении карты {slot}"));
                }
            }
            _ => {}
        }
    }
}
