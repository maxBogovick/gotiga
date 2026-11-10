//! Итог партии: что сделала каждая карта и откуда пришёл урон. Считается из
//! событий шага в одном месте ([`tally`]), а не по местам нанесения урона:
//! так число не расходится с тем, что видел игрок. В снимок состояния для
//! золотого теста не входит; на ход игры не влияет.

use serde::{Deserialize, Serialize};

use crate::{Action, Event, PestKind, State, Who};

/// Сколько способностей в закрытом списке (`Action`).
pub const ACTIONS: usize = 7;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Tally {
    /// По местам отряда: урон обычными ударами.
    pub blows: Vec<i32>,
    /// По местам отряда: урон способностями.
    pub abilities: Vec<i32>,
    /// По местам отряда: сколько вредителей добито.
    pub kills: Vec<u32>,
    /// По местам отряда: урон, полученный картой.
    pub taken: Vec<i32>,
    /// По местам отряда: сколько раз сработала каждая способность
    /// (порядок — `Action::index`).
    pub used: Vec<[u32; ACTIONS]>,
    /// Урон вредителям от земель (мышеловки).
    pub land: i32,
    /// Сколько побито вредителей каждого вида (лучи не считаются).
    pub killed: Vec<(PestKind, u32)>,
    /// Вылечено здоровья у карт.
    pub healed: i32,
    /// Урон, полученный работой за партию.
    pub work_lost: i32,
    /// Сколько раз карты отразили луч босса.
    pub reflections: u32,
}

impl Tally {
    pub fn new(squad: usize) -> Self {
        let mut t = Tally::default();
        t.fit(squad);
        t
    }

    /// Нет ни одной записи (старая партия): в запись не пишется.
    pub fn is_empty(&self) -> bool {
        self.blows.is_empty()
    }

    fn fit(&mut self, squad: usize) {
        self.blows.resize(squad, 0);
        self.abilities.resize(squad, 0);
        self.kills.resize(squad, 0);
        self.taken.resize(squad, 0);
        self.used.resize(squad, [0; ACTIONS]);
    }
}

impl Action {
    /// Номер способности в списке: порядок объявления.
    pub fn index(self) -> usize {
        match self {
            Action::Shot => 0,
            Action::Area => 1,
            Action::Throw => 2,
            Action::Shield => 3,
            Action::Heal => 4,
            Action::Slow => 5,
            Action::Dash => 6,
        }
    }
}

/// Добавить в итог события одного шага.
pub fn tally(s: &mut State, ev: &[Event]) {
    let n = s.squad.len();
    let t = &mut s.stats;
    t.fit(n);
    // Кто нанёс последний удар вредителю в этом шаге: добивший получает убийство.
    let mut last: Vec<(u32, Who)> = Vec::new();
    for e in ev {
        match e {
            Event::Hit { by, to, amount, ability, .. } => match (*by, *to) {
                (Who::Fighter(i), Who::Pest(id)) => {
                    let i = i as usize;
                    if i < n {
                        if *ability {
                            t.abilities[i] += amount;
                        } else {
                            t.blows[i] += amount;
                        }
                    }
                    last.push((id, *by));
                }
                (Who::Land(_), Who::Pest(id)) => {
                    t.land += amount;
                    last.push((id, *by));
                }
                (_, Who::Work) => t.work_lost += amount,
                (_, Who::Fighter(i)) if (i as usize) < n => t.taken[i as usize] += amount,
                _ => {}
            },
            Event::Acted { slot, action, .. } => {
                if let Some(u) = t.used.get_mut(*slot as usize) {
                    u[action.index()] += 1;
                }
            }
            Event::Healed { amount, .. } => t.healed += amount,
            Event::Reflected { .. } => t.reflections += 1,
            Event::PestDown { id, pest, .. } if !pest.is_beam() => {
                match t.killed.iter_mut().find(|(k, _)| k == pest) {
                    Some(k) => k.1 += 1,
                    None => t.killed.push((*pest, 1)),
                }
                if let Some((_, Who::Fighter(i))) = last.iter().rev().find(|(p, _)| p == id)
                    && let Some(k) = t.kills.get_mut(*i as usize)
                {
                    *k += 1;
                }
            }
            _ => {}
        }
    }
}
