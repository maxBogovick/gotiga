//! Пакетный прогон: бот играет много партий с протоколом, каждая проходит
//! проверку, из партий собирается сводка (какие улучшения брали, как они
//! выигрывали, где падает работа). Используют бинарь `defence-audit`, вкладка
//! админки и тесты.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::audit::{self, Finding, Report};
use crate::balance::Balance;
use crate::bot::{self, Profile};
use crate::card::CardStats;
use crate::protocol::{self, Body, Rec};
use crate::ground::LandKind;
use crate::shop::Item;
use crate::upgrades::Up;
use crate::{Event, Material, Member, Phase, Setup, State, WorkSpec};

/// Один прогон: как называется, с чем играли, как кончилось.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameResult {
    pub name: String,
    pub seed: u64,
    pub profile: Profile,
    pub level: u8,
    pub hard: bool,
    pub won: bool,
    pub waves: u8,
    pub records: u32,
    pub errors: u32,
    pub warns: u32,
    pub taken: Vec<Up>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpStat {
    pub up: Up,
    /// В скольких партиях взято.
    pub games: u32,
    pub wins: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    pub games: u32,
    pub wins: u32,
    pub records: u64,
    /// Сколько находок каждого кода по всем партиям.
    pub totals: Vec<(String, u32)>,
    /// Сколько записей каждого вида проверено по всем партиям.
    pub checked: Vec<(String, u32)>,
    /// Первые находки (для чтения человеком): не больше `audit::KEEP` на код.
    pub findings: Vec<(String, Finding)>,
    pub results: Vec<GameResult>,
    /// По улучшениям: в скольких партиях взято и сколько из них выиграно.
    pub upgrades: Vec<UpStat>,
    /// Улучшения, которые ни разу не взяли ни в одной партии.
    pub never_taken: Vec<Up>,
    /// Предметы «Магазина», которые ни разу не купили.
    pub never_bought: Vec<Item>,
}

impl Summary {
    pub fn errors(&self) -> u32 {
        self.results.iter().map(|r| r.errors).sum()
    }
}

fn card(power: i32, health: i32, armor: i32, reach: i32, verb: &str) -> CardStats {
    CardStats { power, health, armor, ward: 1, reach, step: 1, verbs: if verb.is_empty() { vec![] } else { vec![verb.into()] }, race: String::new() }
}

/// Отряд из трёх карт: состав зависит от `variant`, чтобы встречались все способности.
pub fn squad(variant: u64, level: u8) -> Vec<Member> {
    let sets: [[CardStats; 3]; 4] = [
        [card(5, 6, 2, 1, ""), card(4, 5, 0, 3, "slow"), card(3, 7, 0, 2, "heal")],
        [card(4, 6, 1, 2, "shield"), card(6, 5, 0, 1, ""), card(3, 6, 0, 3, "damage")],
        [card(3, 7, 1, 3, "heal"), card(5, 5, 1, 1, "shield"), card(4, 6, 0, 2, "slow")],
        [card(6, 6, 2, 1, "slow"), card(4, 6, 0, 3, "heal"), card(5, 5, 1, 2, "shield")],
    ];
    let races = ["people", "gnomes", "witches", "mages", "undead", "water"];
    sets[(variant % 4) as usize]
        .iter()
        .cloned()
        .enumerate()
        .map(|(i, mut stats)| {
            stats.step = [1, 3, 6][i];
            if variant.is_multiple_of(2) {
                stats.race = races[(variant as usize + i * 2) % 6].to_string();
            }
            Member { stats, level, ..Default::default() }
        })
        .collect()
}

/// Сборки выстрела для прогонов: каждое свойство выстрела отдельно и всё вместе.
const SHOT_BUILDS: [&[(&str, i32)]; 9] = [
    &[("shotChainJumps", 3), ("shotChainRadius", 2500), ("shotChainPercent", 70)],
    &[("shotBlastRadius", 1500), ("shotBlastPercent", 50)],
    &[("shotSplit", 2), ("shotSplitPercent", 50)],
    &[("shotBoomerang", 1)],
    &[("shotBounces", 2)],
    &[("shotKnock", 800)],
    &[("shotAccel", 20), ("shotSpeed", 600), ("shotLife", 40)],
    &[("shotPierce", 2), ("shotVolley", 1), ("shotSlowSteps", 40), ("shotDamage", 120)],
    &[("shotChainJumps", 2), ("shotChainRadius", 2000), ("shotChainPercent", 60), ("shotBlastRadius", 1000), ("shotBlastPercent", 40), ("shotSplit", 1), ("shotSplitPercent", 40), ("shotBounces", 1), ("shotBoomerang", 1), ("shotKnock", 500)],
];

/// Настройки партии для прогона номер `i`: уровни, хард, бесконечные волны, расы.
pub fn config(i: u64) -> (String, Setup, Profile) {
    config_with(i, &Balance::default())
}

/// То же при числах `balance` (например, сохранённых в админке).
pub fn config_with(i: u64, balance: &Balance) -> (String, Setup, Profile) {
    let profile = bot::PROFILES[(i % bot::PROFILES.len() as u64) as usize];
    let level = 1 + ((i / 5) % 6) as u8;
    let hard = i % 7 == 3;
    let endless = i % 11 == 5;
    let seed = 1000 + i;
    let materials = [Material::Cloth, Material::Wood, Material::Ceramic, Material::Resin, Material::Metal];
    let mut squad = squad(i, level);
    // Две партии из трёх играют со сборкой выстрела: иначе цепь, взрыв, раскол, возврат,
    // рикошет и отбрасывание не встретились бы ни разу.
    if !i.is_multiple_of(3) {
        let build = SHOT_BUILDS[((i / 3) % SHOT_BUILDS.len() as u64) as usize];
        for m in &mut squad {
            m.shot = build.iter().map(|(k, v)| ((*k).to_string(), *v)).collect();
        }
    }
    let setup = Setup {
        seed,
        work: WorkSpec { health: 100, armor: 1, material: materials[(i % 5) as usize] },
        squad,
        hard,
        endless,
        unlocked_items: vec![Item::CatBell, Item::Thorns, Item::DustMagnet, Item::Pierce],
        unlocked_lands: vec![LandKind::Mousetrap, LandKind::Rug],
        trace: true,
        balance: balance.clone(),
        ..Default::default()
    };
    (format!("#{i} {profile:?} уровень {level}{}{}", if hard { " хард" } else { "" }, if endless { " бесконечные" } else { "" }), setup, profile)
}

/// Сыграть и проверить одну партию.
pub fn play(i: u64) -> (GameResult, Vec<Rec>, Report, State) {
    play_with(i, &Balance::default())
}

pub fn play_with(i: u64, balance: &Balance) -> (GameResult, Vec<Rec>, Report, State) {
    let (name, setup, profile) = config_with(i, balance);
    let (end, recs) = protocol::play_bot_exercising(&setup, profile);
    let report = audit::audit(&recs);
    let taken = recs
        .iter()
        .filter_map(|r| match &r.body {
            Body::Ev(Event::Picked { up, .. }) => Some(*up),
            _ => None,
        })
        .collect();
    let res = GameResult {
        name,
        seed: setup.seed,
        profile,
        level: setup.squad.first().map_or(1, |m| m.level),
        hard: setup.hard,
        won: end.phase == Phase::Won,
        waves: end.wave,
        records: recs.len() as u32,
        errors: report.errors(),
        warns: report.warns(),
        taken,
    };
    (res, recs, report, end)
}

/// Сыграть `n` партий, начиная с номера `from`; `keep` получает записи каждой партии
/// (например, чтобы записать их в файл).
pub fn run(from: u64, n: u64, keep: impl FnMut(&GameResult, &[Rec], &Report)) -> Summary {
    run_with(&Balance::default(), from, n, keep)
}

/// То же при числах `balance`.
pub fn run_with(balance: &Balance, from: u64, n: u64, mut keep: impl FnMut(&GameResult, &[Rec], &Report)) -> Summary {
    let mut sum = Summary::default();
    let mut totals: BTreeMap<String, u32> = BTreeMap::new();
    let mut checked: BTreeMap<String, u32> = BTreeMap::new();
    let mut ups: BTreeMap<String, UpStat> = BTreeMap::new();
    let mut bought: Vec<Item> = Vec::new();
    for i in from..from + n {
        let (res, recs, report, _) = play_with(i, balance);
        keep(&res, &recs, &report);
        sum.games += 1;
        sum.wins += u32::from(res.won);
        sum.records += recs.len() as u64;
        for (c, k) in &report.totals {
            *totals.entry(c.clone()).or_default() += k;
        }
        for (c, k) in &report.checked {
            *checked.entry(c.clone()).or_default() += k;
        }
        for f in &report.findings {
            if sum.findings.iter().filter(|(_, x)| x.code == f.code).count() < audit::KEEP {
                sum.findings.push((res.name.clone(), f.clone()));
            }
        }
        let mut seen: Vec<Up> = res.taken.clone();
        seen.sort_by_key(|u| format!("{u:?}"));
        seen.dedup();
        for u in seen {
            let e = ups.entry(format!("{u:?}")).or_insert(UpStat { up: u, games: 0, wins: 0 });
            e.games += 1;
            e.wins += u32::from(res.won);
        }
        for r in &recs {
            if let Body::Ev(Event::Bought { item, .. }) = &r.body {
                bought.push(*item);
            }
        }
        sum.results.push(res);
    }
    sum.totals = totals.into_iter().collect();
    sum.checked = checked.into_iter().collect();
    sum.upgrades = ups.into_values().collect();
    sum.never_taken = crate::upgrades::ALL.iter().copied().filter(|u| !sum.upgrades.iter().any(|s| s.up == *u)).collect();
    sum.never_bought = crate::shop::ALL.iter().copied().filter(|i| !bought.contains(i)).collect();
    sum
}
