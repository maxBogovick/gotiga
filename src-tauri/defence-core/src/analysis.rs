//! Разбор записанной партии для человека: что произошло и где дефекты.
//!
//! Читает те же записи, что и проверка ([`crate::audit`]), но ничего не проверяет
//! сам: складывает их в понятные таблицы (волны, карты, вредители, ход здоровья,
//! покупки и улучшения) и добавляет «выводы» и расшифровку находок обычными словами.
//! Вердикт берёт у проверки: ошибка значит расхождение с правилами, замечание —
//! подозрение.

use std::collections::{BTreeMap, HashMap};

use serde::{Deserialize, Serialize};

use crate::audit::{Report, Sev};
use crate::protocol::{Body, PageStats, Rec, Snap};
use crate::trace::{CalcKind, Src};
use crate::{Event, PestKind, Phase, Who};

/// Не больше стольких точек на графике: дальше линия всё равно сливается.
const POINTS_MAX: usize = 900;
/// Волна, где здоровье работы упало на столько и больше, попадает в выводы.
const HURT_SHARE: i32 = 25;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Level {
    /// Дефектов не найдено.
    Ok,
    /// Есть замечания: подозрения без доказанного расхождения.
    Warn,
    /// Есть ошибки: расхождения с правилами.
    Bad,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Verdict {
    pub level: Level,
    pub errors: u32,
    pub warns: u32,
    pub records: u32,
    /// `won`, `lost` или `unfinished`.
    pub outcome: String,
    pub waves_played: u8,
    pub checks: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KindCount {
    pub kind: String,
    pub count: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KindAmount {
    pub kind: String,
    pub amount: i32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WaveStat {
    pub wave: u8,
    pub seconds: u32,
    pub work_start: i32,
    pub work_end: i32,
    pub work_max: i32,
    /// Сколько здоровья потеряла работа за волну и от чего.
    pub work_damage: i32,
    pub work_damage_by: Vec<KindAmount>,
    pub spawned: u32,
    pub killed: u32,
    pub killed_by: Vec<KindCount>,
    pub dust: i32,
    pub falls: u32,
    pub stars: Option<u8>,
    /// `cleared`, `lost` или пусто (волна не дошла до конца записи).
    pub result: String,
    pub boss: bool,
    pub fire_peak: u8,
    pub reflections: u32,
    pub event: Option<String>,
    pub boosts: Vec<String>,
    pub boosts_lapsed: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CardStat {
    pub slot: u8,
    pub level: u8,
    pub damage_blows: i32,
    pub damage_abilities: i32,
    pub damage_shots: i32,
    pub damage_special: i32,
    /// Урон, который нанёс не сам удар: шипы, отражённый щитом, зеркало, земля.
    pub damage_other: i32,
    pub damage_taken: i32,
    pub healed: i32,
    pub falls: u32,
    /// Доля карты в общем уроне отряда, %.
    pub share: i32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PestStat {
    pub kind: String,
    pub spawned: u32,
    pub killed: u32,
    /// Урон работе от этого вида.
    pub work_damage: i32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Point {
    pub wave: u8,
    pub tick: u32,
    pub work: i32,
    pub work_max: i32,
    pub dust: i32,
    pub pests: u16,
    pub squad: Vec<i32>,
    pub fire: u8,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Step {
    pub wave: u8,
    /// `pick`, `bought`, `sold`, `reward`, `boost`, `retake`, `replace`, `repair`, `heal`, `more`, `remove`, `land`.
    pub kind: String,
    /// Название в виде идентификатора (`armorAll`, `Hit`…): страница переводит его сама.
    pub name: String,
    pub slot: Option<u8>,
    pub rank: Option<u8>,
    pub price: Option<i32>,
}

/// Вывод простыми словами: страница собирает фразу по `code` и числам.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Insight {
    pub code: String,
    /// `bad`, `warn` или `info`.
    pub tone: String,
    pub wave: Option<u8>,
    pub slot: Option<u8>,
    pub kind: Option<String>,
    pub n: i32,
    pub m: i32,
}

/// Находка с расшифровкой: что это значит и чем грозит.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Explained {
    pub code: String,
    pub sev: Sev,
    pub count: u32,
    pub title_ru: String,
    pub title_en: String,
    pub meaning_ru: String,
    pub meaning_en: String,
    /// Первая находка этого кода: где и что именно.
    pub wave: u8,
    pub tick: u32,
    pub message: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Analysis {
    pub verdict: Verdict,
    pub insights: Vec<Insight>,
    pub waves: Vec<WaveStat>,
    pub cards: Vec<CardStat>,
    pub pests: Vec<PestStat>,
    pub timeline: Vec<Point>,
    pub steps: Vec<Step>,
    pub explained: Vec<Explained>,
    pub page: Option<PageStats>,
}

/// Идентификатор перечисления в том виде, как он лежит в данных: `ArmorAll` → `armorAll`.
fn id_of<T: std::fmt::Debug>(v: &T) -> String {
    let d = format!("{v:?}");
    let mut c = d.chars();
    c.next().map_or(String::new(), |f| f.to_lowercase().chain(c).collect())
}

fn kind_name(k: PestKind) -> String {
    id_of(&k)
}

fn who_kind(who: Who, kinds: &HashMap<u32, PestKind>, seen: &HashMap<u32, PestKind>) -> String {
    match who {
        // Лучи босса не имеют записи «вышел»: их вид известен только из снимков состояния.
        Who::Pest(id) => kinds.get(&id).or_else(|| seen.get(&id)).map_or_else(|| "other".to_string(), |&k| kind_name(k)),
        Who::Puddle => "puddles".to_string(),
        Who::Work => "fire".to_string(),
        Who::Land(_) => "land".to_string(),
        Who::Fighter(_) => "card".to_string(),
    }
}

fn add_amount(list: &mut Vec<KindAmount>, kind: &str, amount: i32) {
    match list.iter_mut().find(|k| k.kind == kind) {
        Some(k) => k.amount += amount,
        None => list.push(KindAmount { kind: kind.to_string(), amount }),
    }
}

fn add_count(list: &mut Vec<KindCount>, kind: &str) {
    match list.iter_mut().find(|k| k.kind == kind) {
        Some(k) => k.count += 1,
        None => list.push(KindCount { kind: kind.to_string(), count: 1 }),
    }
}

/// Вредитель вышел на поле: считается один раз, откуда бы о нём ни узнали
/// (расписание, босс и его лучи, мотыльки матки, которым записи «вышел» нет).
fn came(id: u32, pest: PestKind, kinds: &mut HashMap<u32, PestKind>, w: &mut WaveStat, pests: &mut BTreeMap<String, PestStat>) {
    if kinds.insert(id, pest).is_none() {
        w.spawned += 1;
        let kind = kind_name(pest);
        pests.entry(kind.clone()).or_insert_with(|| PestStat { kind, ..Default::default() }).spawned += 1;
    }
}

/// Ходит по записям один раз и собирает таблицы.
pub fn analyze(recs: &[Rec], report: &Report) -> Analysis {
    let mut kinds: HashMap<u32, PestKind> = HashMap::new();
    let seen: HashMap<u32, PestKind> = recs
        .iter()
        .filter_map(|r| if let Body::Snap(s) = &r.body { Some(s) } else { None })
        .flat_map(|s| s.pests.iter().map(|p| (p.id, p.kind)))
        .collect();
    let mut waves: BTreeMap<u8, WaveStat> = BTreeMap::new();
    let mut cards: BTreeMap<u8, CardStat> = BTreeMap::new();
    let mut pests: BTreeMap<String, PestStat> = BTreeMap::new();
    let mut points: Vec<Point> = Vec::new();
    let mut steps: Vec<Step> = Vec::new();
    let mut page = None;
    let mut outcome = "unfinished".to_string();
    let mut insights: Vec<Insight> = Vec::new();

    for r in recs {
        match &r.body {
            Body::Start(s) => {
                for f in &s.squad {
                    cards.entry(f.slot).or_insert_with(|| CardStat { slot: f.slot, level: f.level, ..Default::default() });
                }
            }
            Body::WaveBegin { event, .. } => {
                let w = waves.entry(r.wave).or_insert_with(|| WaveStat { wave: r.wave, ..Default::default() });
                w.event = event.clone();
            }
            Body::Snap(s) => {
                let w = waves.entry(r.wave).or_insert_with(|| WaveStat { wave: r.wave, ..Default::default() });
                if w.work_max == 0 {
                    w.work_start = s.work_hp;
                }
                w.work_end = s.work_hp;
                w.work_max = s.work_max;
                points.push(point(r.wave, r.tick, s));
            }
            Body::WaveEnd { phase, ticks } => {
                let w = waves.entry(r.wave).or_insert_with(|| WaveStat { wave: r.wave, ..Default::default() });
                w.seconds = ticks / crate::STEPS_PER_SECOND;
                match phase {
                    Phase::Won => outcome = "won".to_string(),
                    Phase::Lost => outcome = "lost".to_string(),
                    _ => {}
                }
            }
            Body::Page(p) => page = Some(p.clone()),
            Body::Calc(k) => {
                let w = waves.entry(r.wave).or_insert_with(|| WaveStat { wave: r.wave, ..Default::default() });
                match (k.kind, k.to) {
                    (CalcKind::Damage, Who::Work) if k.hp_before > k.hp_after => {
                        // Сколько здоровья работа потеряла на самом деле: добивающий удар
                        // сверх остатка не считается, иначе потеря выходит больше максимума.
                        let lost = k.hp_before - k.hp_after;
                        w.work_damage += lost;
                        let kind = who_kind(k.by, &kinds, &seen);
                        add_amount(&mut w.work_damage_by, &kind, lost);
                        let e = pests.entry(kind.clone()).or_insert_with(|| PestStat { kind, ..Default::default() });
                        e.work_damage += lost;
                    }
                    (CalcKind::Damage, Who::Fighter(slot)) => {
                        cards.entry(slot).or_insert_with(|| CardStat { slot, ..Default::default() }).damage_taken += k.dealt;
                    }
                    (CalcKind::Damage, Who::Pest(_)) => {
                        if let Who::Fighter(slot) = k.by {
                            let c = cards.entry(slot).or_insert_with(|| CardStat { slot, ..Default::default() });
                            match k.src {
                                Some(Src::Blow) => c.damage_blows += k.dealt,
                                Some(Src::Ability) => c.damage_abilities += k.dealt,
                                Some(Src::Shot(_) | Src::Chain(_) | Src::Blast(_)) => c.damage_shots += k.dealt,
                                Some(Src::Special) => c.damage_special += k.dealt,
                                _ => c.damage_other += k.dealt,
                            }
                        }
                    }
                    (CalcKind::Heal, _) => {
                        if let Who::Fighter(slot) = k.by {
                            cards.entry(slot).or_insert_with(|| CardStat { slot, ..Default::default() }).healed += k.dealt;
                        }
                    }
                    _ => {}
                }
            }
            Body::Ev(e) => event(e, r.wave, &mut kinds, &mut waves, &mut cards, &mut pests, &mut steps),
            Body::Cmd { cmd: crate::Command::Place { land, .. }, ok: true, .. } => {
                steps.push(Step { wave: r.wave, kind: "land".into(), name: id_of(land), slot: None, rank: None, price: None });
            }
            _ => {}
        }
    }

    // Доля карт в уроне отряда.
    let total: i32 = cards.values().map(|c| c.damage_blows + c.damage_abilities + c.damage_shots + c.damage_special + c.damage_other).sum();
    for c in cards.values_mut() {
        let mine = c.damage_blows + c.damage_abilities + c.damage_shots + c.damage_special + c.damage_other;
        c.share = if total > 0 { mine * 100 / total } else { 0 };
    }

    let wave_list: Vec<WaveStat> = waves.into_values().collect();
    let card_list: Vec<CardStat> = cards.into_values().collect();
    insights_of(&wave_list, &card_list, page.as_ref(), &outcome, &mut insights);

    let waves_played = wave_list.iter().filter(|w| w.seconds > 0 || w.result == "cleared" || w.result == "lost").count() as u8;
    let (errors, warns) = (report.errors(), report.warns());
    let level = if errors > 0 {
        Level::Bad
    } else if warns > 0 {
        Level::Warn
    } else {
        Level::Ok
    };
    Analysis {
        verdict: Verdict {
            level,
            errors,
            warns,
            records: recs.len() as u32,
            outcome,
            waves_played,
            checks: report.checked.iter().map(|(_, n)| *n).sum(),
        },
        insights,
        waves: wave_list,
        cards: card_list,
        pests: pests.into_values().filter(|p| p.spawned > 0 || p.work_damage > 0).collect(),
        timeline: thin(points),
        steps,
        explained: explain(report),
        page,
    }
}

fn point(wave: u8, tick: u32, s: &Snap) -> Point {
    Point {
        wave,
        tick,
        work: s.work_hp,
        work_max: s.work_max,
        dust: s.dust,
        pests: s.pests.len().min(65535) as u16,
        squad: s.squad.iter().map(|f| f.hp).collect(),
        fire: s.work_fire,
    }
}

/// Оставляет каждую n-ю точку, но границы волн (первая и последняя точка волны) не теряет.
fn thin(points: Vec<Point>) -> Vec<Point> {
    if points.len() <= POINTS_MAX {
        return points;
    }
    let step = points.len().div_ceil(POINTS_MAX);
    let last = points.len() - 1;
    points
        .into_iter()
        .enumerate()
        .filter(|(i, _)| i % step == 0 || *i == last)
        .map(|(_, p)| p)
        .collect()
}

#[allow(clippy::too_many_arguments)]
fn event(
    e: &Event,
    wave: u8,
    kinds: &mut HashMap<u32, PestKind>,
    waves: &mut BTreeMap<u8, WaveStat>,
    cards: &mut BTreeMap<u8, CardStat>,
    pests: &mut BTreeMap<String, PestStat>,
    steps: &mut Vec<Step>,
) {
    let w = waves.entry(wave).or_insert_with(|| WaveStat { wave, ..Default::default() });
    let mut step = |kind: &str, name: String, slot: Option<u8>, rank: Option<u8>, price: Option<i32>| {
        steps.push(Step { wave, kind: kind.into(), name, slot, rank, price });
    };
    match e {
        Event::Spawned { id, pest, .. } => came(*id, *pest, kinds, w, pests),
        Event::PestDown { id, pest, .. } => {
            w.killed += 1;
            let kind = kind_name(*pest);
            came(*id, *pest, kinds, w, pests);
            add_count(&mut w.killed_by, &kind);
            pests.entry(kind.clone()).or_insert_with(|| PestStat { kind, ..Default::default() }).killed += 1;
        }
        Event::Collected { amount, .. } => w.dust += *amount,
        Event::WaveCleared { dust, .. } => {
            w.dust += *dust;
            w.result = "cleared".into();
        }
        Event::Lost => w.result = "lost".into(),
        Event::Fell { slot } => {
            w.falls += 1;
            cards.entry(*slot).or_insert_with(|| CardStat { slot: *slot, ..Default::default() }).falls += 1;
        }
        Event::WaveRated { stars, .. } => w.stars = Some(*stars),
        Event::BossAppears { id, .. } => {
            w.boss = true;
            came(*id, PestKind::SunBoss, kinds, w, pests);
        }
        Event::BossBeam { id, .. } => came(*id, PestKind::FireBeam, kinds, w, pests),
        Event::FireLevel { level } => w.fire_peak = w.fire_peak.max(*level),
        Event::Reflected { .. } => w.reflections += 1,
        Event::BoostTaken { boost } => {
            w.boosts.push(id_of(boost));
            step("boost", id_of(boost), None, None, None);
        }
        Event::BoostLapsed { count, .. } => w.boosts_lapsed += u32::from(*count),
        Event::Picked { slot, up, rank } => step("pick", id_of(up), Some(*slot), Some(*rank), None),
        Event::Bought { item, price } => step("bought", id_of(item), None, None, Some(*price)),
        Event::Sold { item, refund } => step("sold", id_of(item), None, None, Some(*refund)),
        Event::RewardTaken { reward } => step("reward", id_of(reward), None, None, None),
        Event::Retaken { slot, price } => step("retake", String::new(), Some(*slot), None, Some(*price)),
        Event::Replaced { slot, price } => step("replace", String::new(), Some(*slot), None, Some(*price)),
        Event::Repaired { price, .. } => step("repair", String::new(), None, None, Some(*price)),
        Event::SquadHealed { price } => step("heal", String::new(), None, None, Some(*price)),
        Event::MoreOptions { of, price } => step("more", id_of(of), None, None, Some(*price)),
        Event::Removed { of, .. } => step("remove", id_of(of), None, None, None),
        Event::RemovedUpgrade { slot, up } => step("remove", id_of(up), Some(*slot), None, None),
        _ => {}
    }
}

/// Выводы простыми словами: самая тяжёлая волна, упавшие и слабые карты, провалы кадров.
fn insights_of(waves: &[WaveStat], cards: &[CardStat], page: Option<&PageStats>, outcome: &str, out: &mut Vec<Insight>) {
    let ins = |code: &str, tone: &str, wave: Option<u8>, slot: Option<u8>, kind: Option<String>, n: i32, m: i32| Insight {
        code: code.to_string(),
        tone: tone.to_string(),
        wave,
        slot,
        kind,
        n,
        m,
    };
    match outcome {
        "won" => out.push(ins("won", "info", None, None, None, waves.len() as i32, 0)),
        "lost" => {
            let last = waves.iter().rev().find(|w| w.result == "lost").or(waves.last());
            if let Some(w) = last {
                let main = w.work_damage_by.iter().max_by_key(|k| k.amount).map(|k| k.kind.clone());
                out.push(ins("lost", "bad", Some(w.wave), None, main, w.work_damage, 0));
            }
        }
        _ => {}
    }
    // Волна, где работа потеряла больше всего.
    if let Some(w) = waves.iter().filter(|w| w.work_max > 0).max_by_key(|w| w.work_damage) {
        let share = w.work_damage * 100 / w.work_max.max(1);
        if share >= HURT_SHARE {
            let main = w.work_damage_by.iter().max_by_key(|k| k.amount).map(|k| k.kind.clone());
            out.push(ins("workHurt", if share >= 60 { "bad" } else { "warn" }, Some(w.wave), None, main, w.work_damage, share));
        }
    }
    for w in waves.iter().filter(|w| w.falls > 0) {
        out.push(ins("cardsFell", "warn", Some(w.wave), None, None, w.falls as i32, 0));
    }
    // Карта, которая почти ничего не сделала (когда урон у отряда вообще был).
    let total: i32 = cards.iter().map(|c| c.damage_blows + c.damage_abilities + c.damage_shots + c.damage_special + c.damage_other).sum();
    if total > 0 && cards.len() > 1 {
        for c in cards.iter().filter(|c| c.share < 10) {
            out.push(ins("weakCard", "warn", None, Some(c.slot), None, c.share, 0));
        }
    }
    let lapsed: u32 = waves.iter().map(|w| w.boosts_lapsed).sum();
    if lapsed > 0 {
        out.push(ins("boostsLapsed", "warn", None, None, None, lapsed as i32, 0));
    }
    if let Some(w) = waves.iter().find(|w| w.fire_peak >= 2) {
        out.push(ins("fire", "warn", Some(w.wave), None, None, i32::from(w.fire_peak), 0));
    }
    if let Some(p) = page {
        if p.mismatch {
            out.push(ins("pageMismatch", "bad", None, None, None, p.browser_work_hp, p.server_work_hp));
        } else if p.p95_ms > 50.0 {
            out.push(ins("pageSlow", "warn", None, None, None, p.p95_ms as i32, p.slow_frames as i32));
        }
    }
}

/// Расшифровка находок: код проверки → простыми словами.
fn explain(report: &Report) -> Vec<Explained> {
    let mut out: Vec<Explained> = Vec::new();
    for (code, count) in &report.totals {
        let Some(first) = report.findings.iter().find(|f| &f.code == code) else { continue };
        let (title_ru, title_en, meaning_ru, meaning_en) = dictionary(code);
        out.push(Explained {
            code: code.clone(),
            sev: first.sev,
            count: *count,
            title_ru: title_ru.to_string(),
            title_en: title_en.to_string(),
            meaning_ru: meaning_ru.to_string(),
            meaning_en: meaning_en.to_string(),
            wave: first.wave,
            tick: first.tick,
            message: first.msg.clone(),
        });
    }
    out.sort_by(|a, b| b.sev.cmp(&a.sev).then(b.count.cmp(&a.count)));
    out
}

/// (заголовок ru, заголовок en, что это значит ru, что это значит en).
fn dictionary(code: &str) -> (&'static str, &'static str, &'static str, &'static str) {
    let family = code.split('.').next().unwrap_or(code);
    match code {
        "hp.unlogged" => (
            "Здоровье изменилось без записи об уроне",
            "Health changed with no damage record",
            "Здоровье вредителя, карты или работы стало другим, а расчёта урона или лечения в записи нет. Либо урон наносится мимо общего расчёта, либо запись неполная.",
            "Health of a pest, card or the work changed but no damage or heal calculation was recorded. Either damage bypasses the common calculation or the record is incomplete.",
        ),
        "calc.armor" | "calc.versus" | "calc.chain" | "calc.step" | "calc.total" | "calc.hp" => (
            "Расчёт урона не сходится",
            "Damage calculation does not add up",
            "Итог урона не равен тому, что получается из базы и поправок (броня, прибавка против вида, щит). Значит, число урона в игре отличается от задуманного.",
            "The damage result differs from what the base and the adjustments (armour, bonus against a kind, shield) give. The damage in the game differs from the intended one.",
        ),
        "blow.base" => (
            "Удар бьёт не с тем уроном, что у карты",
            "A blow hits with a different damage than the card has",
            "База удара не равна урону карты в её показателях. Улучшение или усиление не доходит до удара либо доходит дважды.",
            "The blow base differs from the card's damage. An upgrade or boost does not reach the blow, or reaches it twice.",
        ),
        "hit.dead" | "hit.fallen" => (
            "Урон по уже павшему",
            "Damage dealt to a fallen target",
            "Вредитель или карта получили урон после гибели. Лишний урон может учитываться в статистике и пыли.",
            "A pest or card took damage after it fell. Extra damage may skew stats and dust.",
        ),
        "hit.mismatch" | "hit.nocalc" | "hit.nohit" => (
            "Событие удара и его расчёт расходятся",
            "A hit event and its calculation disagree",
            "Для удара нет расчёта, расчёт без удара или суммы разные. Страница может показать не тот урон, что был.",
            "A hit has no calculation, a calculation has no hit, or the amounts differ. The page may show a different damage from the real one.",
        ),
        "shot.count" | "shot.gone" | "shot.hit" | "shot.made" | "shot.pierce" => (
            "Выстрелы ведут себя не так, как записано",
            "Shots behave differently from the record",
            "Выстрел попал больше раз, чем даёт пробитие, бьёт после гибели, пропал дважды или число выстрелов в воздухе не сходится.",
            "A shot hit more times than its pierce allows, hit after it ended, vanished twice, or the number of shots in the air does not match.",
        ),
        "fx.chain" | "fx.blast" | "fx.split" | "fx.frag.damage" | "fx.unexpected" => (
            "Цепь, взрыв или раскол считаются неверно",
            "Chain, blast or split is calculated wrong",
            "Урон цепи, взрыва или осколков не равен проценту от урона выстрела, прыжков больше заданного либо свойство сработало там, где его нет.",
            "Chain, blast or fragment damage differs from the shot's percentage, there are more jumps than set, or the property fired where it is not set.",
        ),
        "pick.effect" | "pick.ability" | "pick.level" | "pick.list" | "pick.max" | "pick.points" | "pick.rank" | "pick.requires" | "pick.slot" => (
            "Улучшение не сделало то, что обещает",
            "An upgrade did not do what it promises",
            "После взятия улучшения числа карты поменялись не на столько, на сколько обещает описание, либо улучшение взято вопреки правилам (ранг, очки, порядок).",
            "After taking an upgrade the card numbers changed by a different amount than the description promises, or it was taken against the rules (rank, points, order).",
        ),
        "boost.effect" | "boost.expiry" => (
            "Временное усиление работает неверно",
            "A temporary boost works wrong",
            "Усиление не изменило числа на обещанную величину либо осталось после конца волны.",
            "The boost did not change the numbers by the promised amount or stayed after the wave ended.",
        ),
        "buy.effect" | "buy.dead" | "reward.effect" | "reward.dead" => (
            "Покупка или награда не работает",
            "A purchase or reward does nothing",
            "Купленный предмет или взятая награда не изменили то, что обещают. Игрок заплатил зря.",
            "A purchased item or taken reward did not change what it promises. The player paid for nothing.",
        ),
        "dust.cmd" | "dust.flow" => (
            "Пыль не сходится",
            "Dust does not add up",
            "Изменение пыли не равно сумме подобранного, награды и цен. Пыль могла появиться или пропасть без причины.",
            "A change in dust differs from the sum of pickups, rewards and prices. Dust may have appeared or vanished for no reason.",
        ),
        "cmd.sell" | "cmd.retake" | "cmd.replace" | "cmd.more" | "cmd.remove" | "cmd.heal" | "cmd.repair" => (
            "Команда между волнами сработала неверно",
            "A between-waves command worked wrong",
            "Цена, возврат или последствия команды (продать, вернуть очко, заменить, убрать, другие варианты, лечение, починка) не те, что по правилам.",
            "The price, refund or result of a command (sell, take a point back, replace, remove, other options, heal, repair) is not what the rules say.",
        ),
        "ban.item" | "ban.reward" | "ban.upgrade" => (
            "Убранный вариант вернулся",
            "A removed option came back",
            "Вариант, который игрок убрал до конца партии, снова показан в предложениях.",
            "An option the player removed for the rest of the run is offered again.",
        ),
        "fire.burning" | "fire.level" | "fire.out" | "fire.snap" => (
            "Огонь на работе ведёт себя не по правилам",
            "Fire on the work behaves wrongly",
            "События загорания и уровня огня не сходятся со снимком состояния или между собой.",
            "Ignition and fire level events disagree with the state snapshot or with each other.",
        ),
        "boss.appears" | "boss.beam" | "boss.phase" | "boss.reflect" => (
            "Босс ведёт себя не по правилам",
            "The boss behaves wrongly",
            "Босс вышел дважды, луч или отражение без босса, фаза объявлена не вовремя.",
            "The boss appeared twice, a beam or reflection without a boss, or a phase was announced at the wrong time.",
        ),
        "snap.bounds" | "snap.fallen" => (
            "Состояние выходит за границы",
            "State out of bounds",
            "Здоровье выше предела, ниже нуля, пыль отрицательная или карта «упала» не по здоровью.",
            "Health above the maximum, below zero, negative dust, or a card marked fallen not matching its health.",
        ),
        "pest.vanished" | "wave.spawns" | "wave.rating" => (
            "Вредители или оценка волны не сходятся",
            "Pests or wave rating do not add up",
            "Вредитель пропал без события гибели, вышли не те, что в расписании, либо звёзды волны посчитаны неверно.",
            "A pest vanished with no death event, different pests came than scheduled, or the wave stars are wrong.",
        ),
        "page.mismatch" | "page.diverged" => (
            "Страница и сервер разошлись",
            "Page and server disagree",
            "Состояние партии на странице отличается от серверного. Игрок видит не то, что засчитает сервер.",
            "The run state on the page differs from the server's. The player sees something other than what the server counts.",
        ),
        "page.slow" => (
            "Страница тормозила",
            "The page was slow",
            "Заметная часть кадров заняла больше 50 мс: игра рывками.",
            "A noticeable share of frames took over 50 ms: the game stutters.",
        ),
        _ => match family {
            "calc" | "hit" | "hp" => ("Ошибка расчёта", "Calculation error", "Расхождение в расчёте урона или здоровья.", "A mismatch in damage or health calculation."),
            _ => ("Расхождение с правилами", "Mismatch with the rules", "Подробности в тексте находки.", "See the finding text for details."),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_known_code_has_a_dictionary_entry() {
        for code in ["hp.unlogged", "calc.armor", "blow.base", "fx.chain", "pick.effect", "dust.flow", "cmd.sell", "ban.upgrade", "fire.snap", "boss.phase", "page.slow"] {
            let (ru, en, mr, me) = dictionary(code);
            assert!(!ru.is_empty() && !en.is_empty() && !mr.is_empty() && !me.is_empty(), "{code}");
            assert!(!ru.starts_with("Расхождение с правилами"), "{code} попал в запасной текст");
        }
    }

    #[test]
    fn thinning_keeps_the_ends_and_stays_small() {
        let pts: Vec<Point> = (0..5000).map(|i| Point { wave: 0, tick: i, work: 1, work_max: 1, dust: 0, pests: 0, squad: vec![], fire: 0 }).collect();
        let t = thin(pts);
        assert!(t.len() <= POINTS_MAX + 1);
        assert_eq!(t.first().map(|p| p.tick), Some(0));
        assert_eq!(t.last().map(|p| p.tick), Some(4999));
    }
}
