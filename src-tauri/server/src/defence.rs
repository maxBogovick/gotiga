//! «Оборона работы»: типы и расчёты без базы (TASKS-WORK-DEFENCE.md § 3.3).
//!
//! Правила партии — в крейте `defence-core`; сервер держит состояние между
//! волнами, переигрывает присланную запись нажатий тем же движком и сам
//! считает итог, пыль и опыт. Читает и пишет базу служба
//! (`services/defence.rs`).

use defence_core::card::CardStats;
use defence_core::ground::LandKind;
use defence_core::shop::Item;
use defence_core::tree::Tree;
use defence_core::{Material, Member};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::models::BattleCardDto;

pub const STATUS_ACTIVE: &str = "active";
pub const STATUS_WON: &str = "won";
pub const STATUS_LOST: &str = "lost";
pub const SQUAD: usize = 3;

// ── Записи базы ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct DefenceRun {
    pub id: Uuid,
    pub user_id: Uuid,
    pub figurine_id: Uuid,
    pub hard: bool,
    pub guest: bool,
    pub seed: i64,
    pub status: String,
    pub wave_no: i16,
    pub state: String,
    pub squad: String,
    pub paid_dust: Option<i32>,
    pub version: i32,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct DefenceWorkRow {
    pub figurine_id: Uuid,
    pub enabled: bool,
    pub health: i32,
    pub armor: i32,
    pub material: String,
}

/// Место отряда в `defence_runs.squad`. Выданная карта хранит свой номер так
/// же, как своя: по нему страница берёт картинку, имя и движения.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SquadSlot {
    pub card_id: Option<Uuid>,
    #[serde(default)]
    pub loaned: bool,
}

/// Отряд из базы. Партии, начатые до `SquadSlot`, хранят номер своей карты
/// или `null` у выданной — читаются тоже.
pub fn read_squad(raw: &str) -> Vec<SquadSlot> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Stored {
        Slot(SquadSlot),
        Old(Option<Uuid>),
    }
    serde_json::from_str::<Vec<Stored>>(raw)
        .unwrap_or_default()
        .into_iter()
        .map(|x| match x {
            Stored::Slot(slot) => slot,
            Stored::Old(id) => SquadSlot { card_id: id, loaned: id.is_none() },
        })
        .collect()
}

impl SquadSlot {
    /// Своя карта: ей идёт опыт, её видно в ответе номером.
    pub fn own(&self) -> Option<Uuid> {
        if self.loaned { None } else { self.card_id }
    }
}

// ── Настройки ────────────────────────────────────────────────────────────────

/// Настройки режима: лежат в `settings` под ключом `battle_defence`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DefenceSettings {
    /// Рубильник: выключен — партии не начинаются, пункта в полосе режимов нет.
    pub enabled: bool,
    /// Сколько пыли режим может дать одному человеку за сутки (UTC). Свой
    /// предел, отдельно от забега (решение владельца, 7 ноября 2026).
    pub daily_dust_cap: i32,
    /// Сколько волн играет гость.
    pub guest_waves: u8,
    /// Отряд гостя: слаги трёх карт. Пусто — три карты первого ранга с разной
    /// дальностью ([`guest_squad`]).
    pub guest_cards: Vec<String>,
    /// Волны автора. Пусто — волны движка по умолчанию.
    pub waves: Vec<Vec<defence_core::waves::Group>>,
    /// Картинки: вредители (`mouse`, `moth`, `damp`, `sunbeam`, `cat`), комната
    /// (`room`) и следы (`marks_ceramic` и т. п.). Нет картинки — заглушка.
    pub images: std::collections::BTreeMap<String, String>,
    /// Дерево улучшений версии 2 для карт без дерева, исправленного автором:
    /// эффекты способностей, выбор финала, свои пороги ступеней. Выключено —
    /// как раньше. Идущие партии не меняются: дерево лежит в их состоянии.
    pub tree_v2: bool,
    /// Улучшения версии 3 (пул вместо дерева) для всех карт, в том числе с деревом,
    /// исправленным автором; важнее `tree_v2`. Выключено — как раньше.
    pub tree_v3: bool,
}

impl Default for DefenceSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            daily_dust_cap: 60,
            guest_waves: 3,
            guest_cards: Vec::new(),
            waves: Vec::new(),
            images: Default::default(),
            tree_v2: false,
            tree_v3: false,
        }
    }
}

impl DefenceSettings {
    /// Приводит числа к границам, чтобы опечатка не сломала режим.
    pub fn clamped(mut self) -> Self {
        self.daily_dust_cap = self.daily_dust_cap.clamp(0, 10_000);
        self.guest_waves = self.guest_waves.clamp(1, 5);
        self.guest_cards.truncate(SQUAD);
        self.waves.truncate(20);
        for w in &mut self.waves {
            w.truncate(30);
            for g in w.iter_mut() {
                g.count = g.count.clamp(1, 40);
                g.speed = g.speed.clamp(20, 500);
                g.at = g.at.min(defence_core::replay::MAX_WAVE_STEPS / 2);
            }
            w.sort_by_key(|g| g.at);
        }
        self.waves.retain(|w| !w.is_empty());
        self.images.retain(|k, v| {
            const KEYS: [&str; 11] = [
                "mouse",
                "moth",
                "damp",
                "sunbeam",
                "cat",
                "room",
                "marks_ceramic",
                "marks_cloth",
                "marks_metal",
                "marks_wood",
                "marks_resin",
            ];
            KEYS.contains(&k.as_str()) && v.len() <= 500 && (v.starts_with('/') || v.starts_with("https://"))
        });
        self
    }
}

// ── Работа ───────────────────────────────────────────────────────────────────

pub fn material_word(m: Material) -> &'static str {
    match m {
        Material::Ceramic => "ceramic",
        Material::Cloth => "cloth",
        Material::Metal => "metal",
        Material::Wood => "wood",
        Material::Resin => "resin",
    }
}

pub fn read_material(word: &str) -> Option<Material> {
    Some(match word {
        "ceramic" => Material::Ceramic,
        "cloth" => Material::Cloth,
        "metal" => Material::Metal,
        "wood" => Material::Wood,
        "resin" => Material::Resin,
        _ => return None,
    })
}

/// Материал по свободному тексту поля `material`: первое совпадение по
/// списку, ткань первой — её первой портят вредители. То же правило, что
/// `materialOf` на странице пробы.
pub fn guess_material(text: Option<&str>) -> Material {
    let s = text.unwrap_or("").to_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| s.contains(w));
    if has(&["fabric", "cloth", "textile", "wool", "felt", "ткан", "шерст", "войлок"]) {
        Material::Cloth
    } else if has(&["ceramic", "porcelain", "керам", "фарфор"]) {
        Material::Ceramic
    } else if has(&["resin", "смол"]) {
        Material::Resin
    } else if has(&["wood", "дерев"]) {
        Material::Wood
    } else if has(&["metal", "brass", "bronze", "металл", "латун", "бронз"]) {
        Material::Metal
    } else {
        Material::Ceramic
    }
}

/// Предложение сервера по полям работы; автор правит. Здоровье — от самой
/// большой цифры размера в сантиметрах (крупную работу дольше портить),
/// броня — от материала.
pub fn suggest_numbers(material: Option<&str>, dimensions: Option<&str>) -> (i32, i32, Material) {
    let m = guess_material(material);
    let biggest = dimensions
        .unwrap_or("")
        .split(|c: char| !c.is_ascii_digit())
        .filter_map(|n| n.parse::<i32>().ok())
        .max()
        .unwrap_or(20);
    let health = (80 + biggest.clamp(0, 60)).clamp(80, 140) / 10 * 10;
    let armor = match m {
        Material::Metal => 2,
        Material::Ceramic | Material::Wood => 1,
        Material::Cloth | Material::Resin => 0,
    };
    (health, armor, m)
}

// ── Карты ────────────────────────────────────────────────────────────────────

/// Показатели карты полки для движка.
pub fn card_stats(c: &BattleCardDto) -> CardStats {
    CardStats {
        power: c.power as i32,
        health: c.health as i32,
        armor: c.armor as i32,
        ward: c.ward as i32,
        reach: c.reach as i32,
        step: c.step as i32,
        verbs: c.abilities.iter().map(|a| a.verb.clone()).collect(),
        race: race_slug(c),
    }
}

/// Раса карты для свойства расы: в данных карты есть номер расы и её английское
/// название, а не слаг, поэтому слаг читается по названию (`tools/card_set/cards.py`).
/// Другое название — пусто, свойства расы нет.
fn race_slug(c: &BattleCardDto) -> String {
    let name = c.race_name_en.as_deref().unwrap_or("").trim().to_lowercase();
    let slug = match name.as_str() {
        "people" => "people",
        "gnomes" => "gnomes",
        "witches" => "witches",
        "mages" => "mages",
        "undead" => "undead",
        "water folk" | "water" => "water",
        _ => "",
    };
    slug.to_string()
}

/// Карта отряда. При `v3` — улучшения версии 3, дерево автора не используется
/// (остаётся в базе и действует при выключенном флажке). Иначе дерево, исправленное
/// автором, остаётся деревом версии 1; без него при `v2` — черновик версии 2.
pub fn member(c: &BattleCardDto, xp: u32, tree: Option<Tree>, v2: bool, v3: bool) -> Member {
    let level = defence_core::tree::level_for(xp);
    match tree {
        _ if v3 => Member::v3(card_stats(c), level),
        Some(tree) => Member { stats: card_stats(c), level, tree: Some(tree), finishes: None, pool: false },
        None if v2 => Member::v2(card_stats(c), level),
        None => Member { stats: card_stats(c), level, tree: None, finishes: None, pool: false },
    }
}

/// Отряд гостя, пока админ не выбрал своих: три карты первого ранга с разной
/// дальностью — ближняя, средняя, дальняя, — при равенстве по номеру.
pub fn guest_squad<'a>(cards: &[&'a BattleCardDto]) -> Vec<&'a BattleCardDto> {
    let mut sorted: Vec<&BattleCardDto> = cards.iter().copied().filter(|c| c.tier <= 1).collect();
    if sorted.len() < SQUAD {
        sorted = cards.to_vec();
    }
    sorted.sort_by(|a, b| (a.tier, a.reach, &a.id).cmp(&(b.tier, b.reach, &b.id)));
    let mut out: Vec<&BattleCardDto> = Vec::new();
    for want in [1i16, 2, 3] {
        if let Some(c) = sorted.iter().find(|c| c.reach.clamp(1, 3) == want && !out.iter().any(|o| o.id == c.id)) {
            out.push(c);
        }
    }
    for c in &sorted {
        if out.len() >= SQUAD {
            break;
        }
        if !out.iter().any(|o| o.id == c.id) {
            out.push(c);
        }
    }
    out.truncate(SQUAD);
    out
}

// ── Открытое печатью ─────────────────────────────────────────────────────────

/// Что открывает печать за пройденные 10 волн, по порядку: каждая первая
/// победа на работе (и отдельно на «Тяжёлом») открывает следующее.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "kind", content = "key")]
pub enum Unlock {
    Land(LandKind),
    Item(Item),
}

pub const UNLOCK_ORDER: [Unlock; 6] = [
    Unlock::Land(LandKind::Rug),
    Unlock::Item(Item::CatBell),
    Unlock::Land(LandKind::Mousetrap),
    Unlock::Item(Item::Thorns),
    Unlock::Item(Item::DustMagnet),
    Unlock::Item(Item::Pierce),
];

impl Unlock {
    /// Слово в базе: `kind` и `key`.
    pub fn row(self) -> (&'static str, String) {
        let key = |v: serde_json::Value| v.as_str().unwrap_or_default().to_owned();
        match self {
            Unlock::Land(l) => ("land", key(serde_json::to_value(l).unwrap_or_default())),
            Unlock::Item(i) => ("item", key(serde_json::to_value(i).unwrap_or_default())),
        }
    }

    pub fn from_row(kind: &str, key: &str) -> Option<Unlock> {
        let v = serde_json::Value::String(key.to_owned());
        match kind {
            "land" => serde_json::from_value(v).ok().map(Unlock::Land),
            "item" => serde_json::from_value(v).ok().map(Unlock::Item),
            _ => None,
        }
    }
}

/// Следующее закрытое из списка; всё открыто — `None`.
pub fn next_unlock(have: &[Unlock]) -> Option<Unlock> {
    UNLOCK_ORDER.into_iter().find(|u| !have.contains(u))
}

// ── Запросы и ответы ─────────────────────────────────────────────────────────

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartDefenceRequest {
    pub figurine_id: Uuid,
    /// Герой первым. Своих карт меньше размера отряда — недостающие выдаются.
    #[serde(default)]
    pub card_ids: Vec<Uuid>,
    /// Сколько карт в отряде, 1–3. Нет поля — три, как у старых страниц.
    #[serde(default)]
    pub squad_size: Option<u8>,
    #[serde(default)]
    pub hard: bool,
    /// Бесконечные волны: открыты после победы на обычной ступени этой работы.
    #[serde(default)]
    pub endless: bool,
    /// Условие партии (`defence_core::condition`); нет — без условия. Гостю не даётся.
    #[serde(default)]
    pub condition: Option<defence_core::condition::Condition>,
}

/// Команда между волнами. Замена приходит номером карты: показатели и дерево
/// сервер берёт сам, а не из запроса.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DefenceCommandRequest {
    #[serde(default)]
    pub command: Option<defence_core::Command>,
    #[serde(default)]
    pub replace: Option<ReplaceRequest>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReplaceRequest {
    pub slot: u8,
    pub card_id: Uuid,
}

/// Чем волна кончилась у браузера: для сверки с переигровкой.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct BrowserResult {
    pub work_hp: i32,
    pub tick: u32,
    pub won: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WaveRequest {
    /// Номер волны (с нуля), которую браузер сыграл. Повтор уже записанной
    /// волны (ответ потерялся по дороге) возвращает партию как есть.
    #[serde(default)]
    pub wave: Option<u8>,
    pub log: defence_core::replay::WaveLog,
    #[serde(default)]
    pub browser: BrowserResult,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DefenceRunDto {
    pub id: Uuid,
    pub figurine_id: Uuid,
    pub hard: bool,
    pub guest: bool,
    pub status: String,
    /// Состояние движка: страница кладёт его в модуль (`load`).
    pub state: serde_json::Value,
    /// Номера карт по местам; `null` — выдана.
    pub squad: Vec<Option<Uuid>>,
    /// Слаги карт по местам — для картинок.
    pub squad_slugs: Vec<String>,
    /// Пыль, ушедшая в кошелёк в конце.
    pub paid_dust: Option<i32>,
    /// Что открыла печать этой партией.
    pub unlocked: Option<Unlock>,
    /// Уровни, которые карты получили этой волной: (место, новый уровень).
    pub level_ups: Vec<(u8, u8)>,
    /// Браузер насчитал другое: страница показывает серверное.
    pub mismatch: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DefenceWorkDto {
    pub figurine_id: Uuid,
    pub health: i32,
    pub armor: i32,
    pub material: String,
    /// Защищена этим человеком на обычной ступени — открыт «Тяжёлый».
    pub won: bool,
    pub won_hard: bool,
    /// Лучший результат в бесконечных волнах: сколько волн пройдено.
    pub best_endless: Option<i32>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DefenceCardLevel {
    pub card_id: Uuid,
    pub xp: u32,
    pub level: u8,
    /// Опыт, с которого начинается следующий уровень; на потолке — `None`.
    pub next_xp: Option<u32>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DefenceHomeDto {
    pub enabled: bool,
    pub works: Vec<DefenceWorkDto>,
    pub guest: bool,
    pub guest_waves: u8,
    /// Отряд гостя: слаги.
    pub guest_cards: Vec<String>,
    /// Свои карты, которые можно взять в отряд.
    pub own_cards: Vec<Uuid>,
    pub levels: Vec<DefenceCardLevel>,
    pub unlocked: Vec<Unlock>,
    pub current: Option<DefenceRunDto>,
    pub images: std::collections::BTreeMap<String, String>,
    pub daily_dust_cap: i32,
    pub dust_room: i32,
    /// Побитые вредители человека: (вид, сколько). У гостя пусто.
    pub bestiary: Vec<(String, i32)>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdminDefenceWork {
    pub figurine_id: Uuid,
    pub name: String,
    pub slug: Option<String>,
    pub material_text: Option<String>,
    pub dimensions: Option<String>,
    /// Сохранено в режиме; `false` — показано предложение сервера.
    pub saved: bool,
    pub enabled: bool,
    pub health: i32,
    pub armor: i32,
    pub material: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveDefenceWork {
    pub figurine_id: Uuid,
    pub enabled: bool,
    pub health: i32,
    pub armor: i32,
    pub material: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdminDefenceTree {
    pub card_id: Uuid,
    pub slug: String,
    pub title_ru: String,
    pub title_en: String,
    /// Своё дерево автора; `false` — черновик движка.
    pub saved: bool,
    pub tree: Tree,
    pub actions: [defence_core::Action; 3],
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveDefenceTree {
    pub card_id: Uuid,
    /// `None` — вернуть черновик (строка удаляется).
    pub tree: Option<Tree>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DefenceProbeRequest {
    pub figurine_id: Option<Uuid>,
    pub hard: bool,
    pub level: u8,
    pub seeds: u8,
    /// Карт в отряде, 1–3.
    pub squad_size: u8,
    /// Числа для пробы: нет — сохранённые. Так проверяют черновик до сохранения.
    pub balance: Option<serde_json::Value>,
    /// Волны для пробы: нет — сохранённые. Пустой список — волны движка.
    pub waves: Option<Vec<Vec<defence_core::waves::Group>>>,
}

impl Default for DefenceProbeRequest {
    fn default() -> Self {
        Self { figurine_id: None, hard: false, level: 1, seeds: 10, squad_size: SQUAD as u8, balance: None, waves: None }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DefenceProbeDto {
    pub squad: Vec<String>,
    pub won: u32,
    pub runs: Vec<defence_core::bot::Report>,
    /// Сколько партий дошло до каждой волны (с нуля).
    pub reached: Vec<u32>,
}

/// Сколько партий дошло до каждой волны: волна `n` считается дошедшей, если
/// в отчёте есть её строка.
pub fn reached(reports: &[defence_core::bot::Report], waves: usize) -> Vec<u32> {
    (0..waves)
        .map(|n| reports.iter().filter(|r| r.waves.iter().any(|w| w.wave as usize == n)).count() as u32)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn material_from_text() {
        assert_eq!(guess_material(Some("Polymer clay, fabric, wire")), Material::Cloth);
        assert_eq!(guess_material(Some("керамика")), Material::Ceramic);
        assert_eq!(guess_material(Some("бронза")), Material::Metal);
        assert_eq!(guess_material(None), Material::Ceramic);
    }

    #[test]
    fn numbers_from_size() {
        let (small, _, _) = suggest_numbers(Some("fabric"), Some("10 x 5 cm"));
        let (big, _, _) = suggest_numbers(Some("fabric"), Some("45 x 20 cm"));
        assert!(big > small);
        assert!((80..=140).contains(&small) && (80..=140).contains(&big));
        let (_, armor, _) = suggest_numbers(Some("bronze"), None);
        assert_eq!(armor, 2);
    }

    #[test]
    fn unlocks_in_order_and_roundtrip() {
        assert_eq!(next_unlock(&[]), Some(UNLOCK_ORDER[0]));
        assert_eq!(next_unlock(&UNLOCK_ORDER), None);
        for u in UNLOCK_ORDER {
            let (kind, key) = u.row();
            assert_eq!(Unlock::from_row(kind, &key), Some(u), "{kind} {key}");
        }
    }

    #[test]
    fn old_squad_format_reads() {
        let id = Uuid::new_v4();
        let old = read_squad(&format!("[\"{id}\", null]"));
        assert_eq!(old, vec![SquadSlot { card_id: Some(id), loaned: false }, SquadSlot { card_id: None, loaned: true }]);
        let new = read_squad(&serde_json::to_string(&vec![SquadSlot { card_id: Some(id), loaned: true }]).unwrap());
        assert_eq!(new[0].own(), None);
        assert_eq!(new[0].card_id, Some(id));
    }

    #[test]
    fn settings_drop_foreign_image_keys() {
        let mut s = DefenceSettings::default();
        s.images.insert("mouse".into(), "/uploads/m.webp".into());
        s.images.insert("evil".into(), "/x".into());
        s.images.insert("moth".into(), "javascript:alert(1)".into());
        let s = s.clamped();
        assert_eq!(s.images.len(), 1);
    }
}


// ── Баланс: числа режима, история, наборы ────────────────────────────────────

use defence_core::balance::{Balance, Field};

/// Сколько сохранений держит история.
pub const BALANCE_HISTORY_KEEP: i64 = 200;

/// Запись журнала правок (`defence_changes`).
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct DefenceChangeRow {
    pub id: i64,
    pub section: String,
    pub subject: String,
    pub author: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub before_json: String,
    pub after_json: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DefenceChangeDto {
    pub id: i64,
    /// `settings`, `waves`, `pictures`, `work`, `tree`.
    pub section: String,
    /// Что правили: работа или карта; у общих разделов пусто.
    pub subject: String,
    pub author: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub before: serde_json::Value,
    pub after: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct BalanceHistoryRow {
    pub id: i64,
    pub note: String,
    pub author: String,
    /// Сколько чисел отличалось от значений по умолчанию.
    pub changed: i32,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct BalancePresetRow {
    pub id: Uuid,
    pub name: String,
    pub balance: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

/// Набор чисел в списке: свой (из базы) или встроенный (`key`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BalancePresetDto {
    /// Встроенный: `light`, `normal`, `strict`. У своего — номер.
    pub id: String,
    /// Своё имя; у встроенного пусто, страница называет его по `id`.
    pub name: String,
    pub builtin: bool,
    pub balance: Balance,
}

/// Число вне разумного диапазона: форма предупреждает, но сохраняет.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BalanceWarning {
    pub path: String,
    pub value: i32,
    pub soft: (i32, i32),
}

/// Число, которое пришлось вернуть в жёсткие пределы.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BalanceClamp {
    pub path: String,
    pub from: i64,
    pub to: i32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BalanceView {
    pub balance: Balance,
    /// Описания всех чисел: путь, значение по умолчанию, единица, диапазоны.
    pub fields: Vec<Field>,
    /// Номер последнего сохранения в истории; нет — числа по умолчанию.
    pub current_id: Option<i64>,
    pub history: Vec<BalanceHistoryRow>,
    pub presets: Vec<BalancePresetDto>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveBalanceRequest {
    /// Числа по группам: `{"boss": {"beamLife": 300}}`. Чего нет — по умолчанию.
    pub balance: serde_json::Value,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub author: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveBalanceResult {
    pub saved: Balance,
    pub id: i64,
    /// Ключи, которых в движке нет: не сохранены.
    pub unknown: Vec<String>,
    pub clamped: Vec<BalanceClamp>,
    pub warnings: Vec<BalanceWarning>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveBalancePreset {
    pub name: String,
    pub balance: serde_json::Value,
}

/// Что вышло из разбора присланных чисел.
pub struct ParsedBalance {
    pub balance: Balance,
    pub unknown: Vec<String>,
    pub clamped: Vec<BalanceClamp>,
    pub warnings: Vec<BalanceWarning>,
}

/// Разобрать числа из JSON по группам. Чего нет — по умолчанию; чужие ключи
/// называются в ответе; за жёстким пределом число возвращается в предел.
pub fn parse_balance(value: &serde_json::Value) -> Result<ParsedBalance, &'static str> {
    let groups = value.as_object().ok_or("notAnObject")?;
    let mut balance = Balance::default();
    let (mut unknown, mut clamped, mut warnings) = (Vec::new(), Vec::new(), Vec::new());
    let fields = Balance::fields();
    for (group, body) in groups {
        let Some(body) = body.as_object() else {
            unknown.push(group.clone());
            continue;
        };
        for (key, v) in body {
            let path = format!("{group}.{key}");
            let Some(field) = fields.iter().find(|f| f.path == path) else {
                unknown.push(path);
                continue;
            };
            let Some(raw) = v.as_i64() else {
                unknown.push(path);
                continue;
            };
            let to = raw.clamp(i64::from(field.hard.0), i64::from(field.hard.1)) as i32;
            if i64::from(to) != raw {
                clamped.push(BalanceClamp { path: path.clone(), from: raw, to });
            }
            if to < field.soft.0 || to > field.soft.1 {
                warnings.push(BalanceWarning { path: path.clone(), value: to, soft: field.soft });
            }
            balance.set(&path, to);
        }
    }
    unknown.sort();
    Ok(ParsedBalance { balance, unknown, clamped, warnings })
}

/// Сколько чисел отличается от значений по умолчанию.
pub fn changed_numbers(b: &Balance) -> i32 {
    let d = Balance::default();
    Balance::fields().iter().filter(|f| b.get(&f.path) != d.get(&f.path)).count() as i32
}

/// Встроенные наборы: числа движка, а также «Лёгкий» и «Жёсткий» —
/// вредители, лучи и цены на 20–25 % мягче или суровее.
pub fn builtin_presets() -> Vec<BalancePresetDto> {
    vec![
        BalancePresetDto { id: "light".into(), name: String::new(), builtin: true, balance: preset(true) },
        BalancePresetDto { id: "normal".into(), name: String::new(), builtin: true, balance: Balance::default() },
        BalancePresetDto { id: "strict".into(), name: String::new(), builtin: true, balance: preset(false) },
    ]
}

fn preset(light: bool) -> Balance {
    // Что умножаем и на сколько процентов (мягче → слабее вредители, реже лучи,
    // дешевле покупки; суровее — наоборот).
    let (pests, speed, beams, prices) = if light { (75, 85, 80, 80) } else { (125, 115, 125, 120) };
    let mut b = Balance::default();
    let scale = |b: &mut Balance, path: &str, pct: i32| {
        if let (Some(v), Some(f)) = (b.get(path), Balance::field(path)) {
            let to = (i64::from(v) * i64::from(pct) / 100).clamp(i64::from(f.hard.0), i64::from(f.hard.1)) as i32;
            b.set(path, if v > 0 { to.max(1.min(f.hard.1)) } else { to });
        }
    };
    for f in Balance::fields() {
        let path = f.path.as_str();
        let leaf = path.split('.').nth(1).unwrap_or("");
        let pest = path.starts_with("pests.");
        if pest && (leaf.ends_with("Hp") || leaf.ends_with("Hit")) {
            scale(&mut b, path, pests);
        } else if pest && leaf.ends_with("Speed") && !leaf.starts_with("sunbeam") && !leaf.starts_with("fireBeam") {
            scale(&mut b, path, speed);
        } else if path.starts_with("economy.price") || ["economy.healPrice", "economy.repairPrice", "economy.repairStep", "economy.replacePrice"].contains(&path) {
            scale(&mut b, path, prices);
        } else if matches!(path, "boss.intro" | "boss.period1" | "boss.period2" | "boss.period3") {
            // Лучи реже у лёгкого: паузы длиннее.
            scale(&mut b, path, if light { 125 } else { 80 });
        } else if matches!(path, "pests.sunbeamSpeed" | "pests.fireBeamSpeed") {
            scale(&mut b, path, beams);
        }
    }
    b
}
