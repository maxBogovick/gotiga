//! Разбор расчёта для протокола боя (`TASKS-DEFENCE-PROTOCOL.md`).
//!
//! Когда у партии включён `State::trace`, каждое место, где меняется здоровье,
//! кладёт в поток событий запись [`Calc`]: с чего начался расчёт, какие
//! поправки его меняли и что вышло. Без флага записей нет, ход игры не
//! меняется и в золотой снимок записи не входят.

use serde::{Deserialize, Serialize};

use crate::Who;

/// Откуда взялся урон по вредителю.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "kind", content = "id")]
pub enum Src {
    /// Обычный удар карты.
    Blow,
    /// Выстрел с этим номером попал в цель.
    Shot(u32),
    /// Цепь от выстрела: урон перескочил на соседа.
    Chain(u32),
    /// Взрыв в точке попадания выстрела.
    Blast(u32),
    /// Удар по площади, бросок, рывок, замедление с уроном.
    Ability,
    /// Особая способность (клавиша Q).
    Special,
    /// Щит с отражением.
    Reflect,
    /// Шипы: ответ на удар по карте.
    Thorns,
    /// Земля: мышеловка, сухая соль.
    Land,
    /// Луч босса, отражённый зеркалом.
    Mirror,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CalcKind {
    /// Урон: `to` теряет здоровье.
    Damage,
    /// Лечение: `to` получает здоровье.
    Heal,
    /// Урон не прошёл (щит работы): `dealt` равен нулю.
    Blocked,
}

/// Одна поправка расчёта: `arg` — число, которое применили (процент,
/// броня, сколько впитал щит), `before` и `after` — сумма до и после.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Step {
    pub what: String,
    pub arg: i32,
    pub before: i32,
    pub after: i32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Calc {
    pub kind: CalcKind,
    /// Откуда урон по вредителю; у остального `None`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub src: Option<Src>,
    pub by: Who,
    pub to: Who,
    /// Сумма до всех поправок.
    pub base: i32,
    pub steps: Vec<Step>,
    /// Итог: на столько изменилось здоровье `to` (по модулю).
    pub dealt: i32,
    pub hp_before: i32,
    pub hp_after: i32,
}

impl Step {
    pub fn new(what: &str, arg: i32, before: i32, after: i32) -> Step {
        Step { what: what.to_string(), arg, before, after }
    }
}
