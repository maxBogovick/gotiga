//! Условие партии: необязательное правило перед началом (план роста, этап 6).
//! Одно за раз, список закрыт. Условие — поправка к числам и волнам партии,
//! которую делает [`apply`] при начале; ход игры дальше идёт обычным кодом.

use serde::{Deserialize, Serialize};

use crate::balance::Balance;
use crate::waves::Group;
use crate::PestKind;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Condition {
    /// Больше мышей, но за каждого вредителя больше пыли.
    MoreMice,
    /// Лучи босса чаще, но работа крепче.
    FastBeams,
    /// Земель нет, но после каждой волны ещё очко дерева.
    NoLands,
    /// Вредителей больше во всех волнах, но за волну больше пыли.
    Swarm,
    /// Здоровья у карт меньше, а у работы больше.
    Frail,
}

pub const ALL: [Condition; 5] =
    [Condition::MoreMice, Condition::FastBeams, Condition::NoLands, Condition::Swarm, Condition::Frail];

/// Поправить числа, волны и здоровье работы под условие.
pub fn apply(c: Condition, b: &mut Balance, plan: &mut [Vec<Group>], work_health: &mut i32) {
    let e = b.effects.clone();
    let scale = |v: &mut i32, pct: i32| *v = *v * pct / 100;
    let more = |groups: &mut [Vec<Group>], only: Option<PestKind>, pct: i32| {
        for gr in groups.iter_mut().flatten().filter(|gr| only.is_none_or(|k| gr.kind == k)) {
            gr.count = (i32::from(gr.count) * pct / 100).clamp(1, 60) as u8;
        }
    };
    match c {
        Condition::MoreMice => {
            more(plan, Some(PestKind::Mouse), e.cond_mice_percent);
            let ec = &mut b.economy;
            for v in [
                &mut ec.kill_dust_mouse,
                &mut ec.kill_dust_moth,
                &mut ec.kill_dust_damp,
                &mut ec.kill_dust_sunbeam,
                &mut ec.kill_dust_cat,
                &mut ec.kill_dust_sun_boss,
            ] {
                scale(v, e.cond_mice_dust_percent);
            }
        }
        Condition::FastBeams => {
            let bo = &mut b.boss;
            for v in [&mut bo.intro, &mut bo.period_1, &mut bo.period_2, &mut bo.period_3] {
                *v = *v * 100 / e.cond_beam_rate_percent.max(1);
            }
            scale(work_health, e.cond_work_health_percent);
        }
        Condition::NoLands => {
            let l = &mut b.lands;
            l.picks_start = 0;
            l.picks_per_wave = 0;
            l.picks_boss_bonus = 0;
        }
        Condition::Swarm => {
            more(plan, None, e.cond_swarm_percent);
            scale(&mut b.economy.wave_dust_base, e.cond_swarm_dust_percent);
            scale(&mut b.economy.wave_dust_step, e.cond_swarm_dust_percent);
        }
        Condition::Frail => {
            scale(&mut b.heroes.health_per_point, e.cond_frail_card_percent);
            scale(work_health, e.cond_frail_work_percent);
        }
    }
}

/// Сколько очков дерева ещё после волны.
pub fn extra_points(c: Option<Condition>, b: &Balance) -> u8 {
    match c {
        Some(Condition::NoLands) => b.effects.cond_extra_points.clamp(0, 255) as u8,
        _ => 0,
    }
}
