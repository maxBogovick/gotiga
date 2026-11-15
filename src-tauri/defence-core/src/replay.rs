//! Запись нажатий волны и её переигровка (TASKS-WORK-DEFENCE.md § 3.2, § 3.3).
//!
//! Браузер пишет только изменения: «с шага 412 зажато W, мышь там-то». Нажатие
//! (`pressed`) действует только в свой шаг, остальное держится до следующего
//! изменения. Сервер берёт состояние до волны, начинает её и проходит запись тем
//! же движком; его итог — единственный.

use serde::{Deserialize, Serialize};

use crate::{begin_wave, step, Event, Input, Phase, State};

/// Волна не длиннее этого (4 минуты): запись длиннее не принимается.
pub const MAX_WAVE_STEPS: u32 = 4 * 60 * crate::STEPS_PER_SECOND;
/// Изменений в записи не больше этого.
pub const MAX_CHANGES: usize = 20_000;

/// С шага `at` (номер шага волны, с единицы) ввод такой.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Change {
    pub at: u32,
    pub held: u8,
    pub pressed: u8,
    pub aim_x: i32,
    pub aim_y: i32,
    pub auto: bool,
    /// Клавиша `R` в этот шаг (см. `Input::drop`).
    pub drop: u8,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct WaveLog {
    pub changes: Vec<Change>,
    /// Сколько шагов шла волна.
    pub steps: u32,
}

/// Пишет запись, пока волна идёт: страница зовёт [`Recorder::note`] с тем же
/// вводом, что отдаёт в [`step`], и номером шага после него.
#[derive(Clone, Debug, Default)]
pub struct Recorder {
    pub log: WaveLog,
    last: Option<Input>,
}

impl Recorder {
    pub fn note(&mut self, at: u32, input: &Input) {
        let held_same = self.last.is_some_and(|l| {
            l.held == input.held && l.aim_x == input.aim_x && l.aim_y == input.aim_y && l.auto == input.auto
        });
        if !held_same || input.pressed != 0 || input.drop != 0 {
            self.log.changes.push(Change {
                at,
                held: input.held,
                pressed: input.pressed,
                aim_x: input.aim_x,
                aim_y: input.aim_y,
                auto: input.auto,
                drop: input.drop,
            });
        }
        self.last = Some(*input);
        self.log.steps = at;
    }
}

/// Переиграть волну: состояние до неё (фаза `Ready`) и запись. Волна должна
/// кончиться не позже последнего шага записи; лишние шаги после конца не
/// играются.
pub fn play_wave(s: State, log: &WaveLog) -> Result<(State, Vec<Event>), &'static str> {
    play_wave_with(s, log, None)
}

/// То же, но с записью протокола боя (`protocol.rs`): записывающий видит начало
/// волны и каждый шаг. Ход игры от этого не меняется.
pub fn play_wave_with(s: State, log: &WaveLog, mut rec: Option<&mut crate::protocol::Recorder>) -> Result<(State, Vec<Event>), &'static str> {
    if s.phase != Phase::Ready {
        return Err("notBetweenWaves");
    }
    if log.steps == 0 || log.steps > MAX_WAVE_STEPS || log.changes.len() > MAX_CHANGES {
        return Err("badLog");
    }
    if log.changes.windows(2).any(|w| w[0].at >= w[1].at) || log.changes.iter().any(|c| c.at == 0 || c.at > log.steps) {
        return Err("badLog");
    }
    let (mut s, mut events) = begin_wave(s);
    if s.phase != Phase::Fighting {
        return Err("waveWillNotBegin");
    }
    if let Some(r) = rec.as_deref_mut() {
        r.wave_begin(&s, &events);
    }
    let mut held = Input::default();
    let mut next = 0;
    for at in 1..=log.steps {
        let mut input = Input { pressed: 0, drop: 0, ..held };
        if let Some(c) = log.changes.get(next).filter(|c| c.at == at) {
            held = Input { held: c.held, pressed: 0, aim_x: c.aim_x, aim_y: c.aim_y, auto: c.auto, drop: 0 };
            input = Input { pressed: c.pressed, drop: c.drop, ..held };
            next += 1;
        }
        let (n, ev) = step(s, &input);
        s = n;
        if let Some(r) = rec.as_deref_mut() {
            r.step(&input, &s, &ev);
        }
        events.extend(ev);
        if s.phase != Phase::Fighting {
            return Ok((s, events));
        }
    }
    Err("unfinished")
}
