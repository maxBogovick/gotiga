//! «Оборона работы»: типы и расчёты без базы (TASKS-WORK-DEFENCE.md § 3.3).
//!
//! Правила партии — в крейте `defence-core`; сервер держит состояние между
//! волнами, переигрывает присланную запись нажатий тем же движком и сам
//! считает итог, пыль и опыт. Читает и пишет базу служба
//! (`services/defence.rs`).

use defence_core::card::CardStats;
use defence_core::ground::LandKind;
use defence_core::shop::Item;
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
    /// Масштаб комнаты на странице, в процентах: 100 — комната во всю сцену,
    /// меньше — комната мельче с полем вокруг, больше — крупнее. Только картинка.
    pub camera_zoom: u16,
    /// Сила тряски поля на странице, в процентах: 0 — не трясётся, 100 — как было
    /// до этой настройки. Только картинка.
    pub shake_percent: u16,
    /// Отряд гостя: слаги трёх карт. Пусто — три карты первого ранга с разной
    /// дальностью ([`guest_squad`]).
    pub guest_cards: Vec<String>,
    /// Волны автора. Пусто — волны движка по умолчанию.
    pub waves: Vec<Vec<defence_core::waves::Group>>,
    /// Картинки: вредители (`mouse`, `moth`, `damp`, `sunbeam`, `cat`), комната
    /// (`room`) и следы (`marks_ceramic` и т. п.). Нет картинки — заглушка.
    pub images: std::collections::BTreeMap<String, String>,
    /// Пресеты вида удара: снаряд, вспышка выстрела, попадание, звук. Только
    /// картинка и звук страницы, правила боя их не читают.
    pub fx_presets: Vec<FxPreset>,
    /// Пресет по слагу карты. Нет записи — вид по расе карты.
    pub card_fx: std::collections::BTreeMap<String, String>,
    /// Пресет по расе (id расы карты): вид у карт, которым пресет не назначен.
    pub race_fx: std::collections::BTreeMap<String, String>,
    /// Сборки выстрела: числа выстрела (правила боя) и вид с динамикой (картинка).
    pub shot_builds: Vec<ShotBuildDef>,
    /// Сборка выстрела по слагу карты. Нет записи — общие числа выстрела из баланса.
    pub card_shot: std::collections::BTreeMap<String, String>,
    /// Слотов оружия по слагу карты (1–4). Нет записи — общее число `weapons.slots` из баланса.
    pub card_weapon_slots: std::collections::BTreeMap<String, u8>,
    /// Протокол боя: партии, начатые при включённой настройке, пишут расчёты в базу
    /// и проверяются на ошибки (`defence_core::protocol`). Правил боя не меняет.
    pub protocol: bool,
    /// Хард открыт сразу: без первой победы на работе в спокойном режиме (гостю закрыт всё равно).
    pub hard_open: bool,
    /// Рубильник «Вместе»: выключен — совместные партии не создаются и в них не входят.
    pub coop_enabled: bool,
    /// Сколько совместных партий может идти одновременно.
    pub coop_max_rooms: u16,
}

/// Сборка выстрела (лаборатория выстрела в админке).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct ShotBuildDef {
    pub id: String,
    pub name: String,
    /// Числа выстрела по ключам `shot_build::KEYS`; чего нет — общее число баланса.
    pub numbers: std::collections::BTreeMap<String, i32>,
    /// Вид снаряда (`orb`, `lightning`…); пусто — вид карты по пресету.
    pub kind: String,
    /// Цвета снаряда (`#rrggbb`); пусто — цвета вида.
    pub color: String,
    pub color2: String,
    /// Динамика отклика (`recoil`, `size`, `hitShake`…): только картинка страницы.
    pub dynamics: std::collections::BTreeMap<String, f64>,
}

fn shot_color(c: &str) -> String {
    let ok = c.len() == 7 && c.starts_with('#') && c[1..].chars().all(|ch| ch.is_ascii_hexdigit());
    if ok { c.to_owned() } else { String::new() }
}

impl ShotBuildDef {
    fn clamped(&mut self) {
        self.id = self.id.chars().filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | ':')).take(60).collect();
        self.name = self.name.trim().chars().take(60).collect();
        self.numbers = defence_core::shot_build::clean(&self.numbers);
        const KINDS: [&str; 13] = ["orb", "bolt", "lightning", "blade", "fire", "ice", "shadow", "sparks", "shell", "bullet", "beam", "rocket", "pellet"];
        if !KINDS.contains(&self.kind.as_str()) {
            self.kind.clear();
        }
        self.color = shot_color(&self.color);
        self.color2 = shot_color(&self.color2);
        self.dynamics.retain(|k, v| k.len() <= 40 && v.is_finite());
        while self.dynamics.len() > 30 {
            let Some(k) = self.dynamics.keys().next_back().cloned() else { break };
            self.dynamics.remove(&k);
        }
        for v in self.dynamics.values_mut() {
            *v = v.clamp(-10_000.0, 10_000.0);
        }
    }
}

impl Default for DefenceSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            daily_dust_cap: 60,
            guest_waves: 3,
            camera_zoom: 100,
            shake_percent: 40,
            guest_cards: Vec::new(),
            waves: Vec::new(),
            images: Default::default(),
            fx_presets: Vec::new(),
            card_fx: Default::default(),
            race_fx: Default::default(),
            shot_builds: Vec::new(),
            card_shot: Default::default(),
            card_weapon_slots: Default::default(),
            protocol: false,
            hard_open: false,
            coop_enabled: false,
            coop_max_rooms: 20,
        }
    }
}

/// Вид снаряда в полёте.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct FxProjectile {
    /// `orb`, `bolt`, `lightning`, `blade`, `fire`, `ice`, `shadow`, `sparks`, `shell`, `bullet`, `beam`, `rocket`, `pellet`.
    pub kind: String,
    pub color: String,
    pub color2: String,
    /// Размер, % от обычного.
    pub size: u16,
    /// Свечение, 0–100.
    pub glow: u8,
    /// Длина следа, 0–100.
    pub trail: u8,
    /// Вращение, 0–100.
    pub spin: u8,
}

/// Вспышка у карты в момент выстрела.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct FxMuzzle {
    /// `flash`, `burst`, `ring`, `none`.
    pub kind: String,
    pub color: String,
    pub size: u16,
    pub particles: u8,
}

/// Попадание по вредителю.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct FxImpact {
    /// `burst`, `ring`, `splash`, `cross`, `none`.
    pub kind: String,
    pub color: String,
    pub size: u16,
    pub particles: u8,
    /// Тряска поля, 0–100.
    pub shake: u8,
    /// Остановка кадра, 0–100.
    pub freeze: u8,
}

/// Звук: готовый (`magic`, `arrow`, `fire`, `ice`, `blade`, `shadow`, `zap`,
/// `soft`), свой файл (путь `/static/…` или `https://…`) или пусто — звук по умолчанию.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct FxSound {
    pub shot: String,
    pub hit: String,
    /// Громкость, 0–100.
    pub volume: u8,
}

/// Отличия способности от обычного удара: пусто и 0 — как у пресета.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct FxAbility {
    /// Для броска — вид снаряда, для площади и особой — вид попадания.
    pub kind: String,
    pub color: String,
    /// Размер, % от обычного; 0 — как у пресета.
    pub size: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct FxPreset {
    pub id: String,
    pub name: String,
    pub projectile: FxProjectile,
    pub muzzle: FxMuzzle,
    pub impact: FxImpact,
    pub sound: FxSound,
    /// Бросок, удар по площади и особая способность (Q).
    pub throw: FxAbility,
    pub area: FxAbility,
    pub special: FxAbility,
    /// Автор сохранил этот вид в «Мои виды»; остальные существуют, пока их кто-то берёт.
    pub mine: bool,
}

impl Default for FxProjectile {
    fn default() -> Self {
        Self { kind: "orb".into(), color: "#c65f3c".into(), color2: "#f8e3b0".into(), size: 100, glow: 60, trail: 50, spin: 0 }
    }
}
impl Default for FxMuzzle {
    fn default() -> Self {
        Self { kind: "flash".into(), color: "#ffe9a8".into(), size: 100, particles: 6 }
    }
}
impl Default for FxImpact {
    fn default() -> Self {
        Self { kind: "burst".into(), color: "#c65f3c".into(), size: 100, particles: 10, shake: 30, freeze: 30 }
    }
}
impl Default for FxSound {
    fn default() -> Self {
        Self { shot: String::new(), hit: String::new(), volume: 60 }
    }
}
impl Default for FxPreset {
    fn default() -> Self {
        Self { id: String::new(), name: String::new(), projectile: Default::default(), muzzle: Default::default(), impact: Default::default(), sound: Default::default(), throw: Default::default(), area: Default::default(), special: Default::default(), mine: false }
    }
}

fn clean_color(c: &mut String, fallback: &str) {
    let ok = c.len() == 7 && c.starts_with('#') && c[1..].chars().all(|ch| ch.is_ascii_hexdigit());
    if !ok {
        *c = fallback.to_string();
    }
}

fn clean_kind(k: &mut String, allowed: &[&str]) {
    if !allowed.contains(&k.as_str()) {
        *k = allowed[0].to_string();
    }
}

fn clean_sound(s: &mut String) {
    const BUILT_IN: [&str; 8] = ["magic", "arrow", "fire", "ice", "blade", "shadow", "zap", "soft"];
    let ok = s.is_empty() || BUILT_IN.contains(&s.as_str()) || (s.len() <= 500 && (s.starts_with("/static/") || s.starts_with("https://")));
    if !ok {
        s.clear();
    }
}

impl FxPreset {
    fn clamped(&mut self) {
        self.id.retain(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        self.id.truncate(40);
        self.name = self.name.trim().chars().take(60).collect();
        let p = &mut self.projectile;
        clean_kind(&mut p.kind, &["orb", "bolt", "lightning", "blade", "fire", "ice", "shadow", "sparks", "shell", "bullet", "beam", "rocket", "pellet"]);
        clean_color(&mut p.color, "#c65f3c");
        clean_color(&mut p.color2, "#f8e3b0");
        p.size = p.size.clamp(40, 400);
        p.glow = p.glow.min(100);
        p.trail = p.trail.min(100);
        p.spin = p.spin.min(100);
        let m = &mut self.muzzle;
        clean_kind(&mut m.kind, &["flash", "burst", "ring", "none"]);
        clean_color(&mut m.color, "#ffe9a8");
        m.size = m.size.clamp(40, 400);
        m.particles = m.particles.min(40);
        let i = &mut self.impact;
        clean_kind(&mut i.kind, &["burst", "ring", "splash", "cross", "none"]);
        clean_color(&mut i.color, "#c65f3c");
        i.size = i.size.clamp(40, 400);
        i.particles = i.particles.min(40);
        i.shake = i.shake.min(100);
        i.freeze = i.freeze.min(100);
        clean_sound(&mut self.sound.shot);
        clean_sound(&mut self.sound.hit);
        self.sound.volume = self.sound.volume.min(100);
        for (a, kinds) in [
            (&mut self.throw, &["", "orb", "bolt", "lightning", "blade", "fire", "ice", "shadow", "sparks", "shell", "bullet", "beam", "rocket", "pellet"][..]),
            (&mut self.area, &["", "burst", "ring", "splash", "cross", "none"][..]),
            (&mut self.special, &["", "burst", "ring", "splash", "cross", "none"][..]),
        ] {
            if !kinds.contains(&a.kind.as_str()) {
                a.kind.clear();
            }
            if !a.color.is_empty() {
                clean_color(&mut a.color, "");
            }
            if a.size != 0 {
                a.size = a.size.clamp(40, 400);
            }
        }
    }
}

impl DefenceSettings {
    /// Приводит числа к границам, чтобы опечатка не сломала режим.
    pub fn clamped(mut self) -> Self {
        self.daily_dust_cap = self.daily_dust_cap.clamp(0, 10_000);
        self.guest_waves = self.guest_waves.clamp(1, 5);
        self.camera_zoom = self.camera_zoom.clamp(40, 200);
        self.shake_percent = self.shake_percent.clamp(0, 100);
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
        self.fx_presets.truncate(60);
        for p in &mut self.fx_presets {
            p.clamped();
        }
        self.fx_presets.retain(|p| !p.id.is_empty());
        let mut seen = std::collections::HashSet::new();
        self.fx_presets.retain(|p| seen.insert(p.id.clone()));
        let ids: std::collections::HashSet<String> = self.fx_presets.iter().map(|p| p.id.clone()).collect();
        self.card_fx.retain(|k, v| k.len() <= 120 && ids.contains(v));
        self.race_fx.retain(|k, v| k.len() <= 120 && ids.contains(v));
        self.shot_builds.truncate(40);
        for b in &mut self.shot_builds {
            b.clamped();
        }
        self.shot_builds.retain(|b| !b.id.is_empty() && !b.name.is_empty());
        let mut seen = std::collections::HashSet::new();
        self.shot_builds.retain(|b| seen.insert(b.id.clone()));
        let build_ids: std::collections::HashSet<String> = self.shot_builds.iter().map(|b| b.id.clone()).collect();
        self.card_shot.retain(|k, v| k.len() <= 120 && build_ids.contains(v));
        self.card_weapon_slots.retain(|k, v| k.len() <= 120 && (1..=4).contains(v));
        while self.card_weapon_slots.len() > 400 {
            let Some(k) = self.card_weapon_slots.keys().next_back().cloned() else { break };
            self.card_weapon_slots.remove(&k);
        }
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

/// Карта отряда: показатели с полки и уровень обороны по накопленному опыту.
pub fn member(c: &BattleCardDto, xp: u32, settings: &DefenceSettings) -> Member {
    with_build(Member::new(card_stats(c), defence_core::level::level_for(xp)), c, settings)
}

/// Сборка выстрела карты: свои числа выстрела вместо общих. Кладёт только сервер.
pub fn with_build(mut m: Member, c: &BattleCardDto, settings: &DefenceSettings) -> Member {
    if let Some(n) = settings.card_weapon_slots.get(&c.slug) {
        m.weapon_slots = (*n).clamp(1, 4);
    }
    if let Some(b) = settings.card_shot.get(&c.slug).and_then(|id| settings.shot_builds.iter().find(|b| &b.id == id)) {
        m.shot = b.numbers.clone();
    }
    m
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
/// победа на работе (и отдельно на харде) открывает следующее.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "kind", content = "key")]
pub enum Unlock {
    Land(LandKind),
    Item(Item),
    Weapon(defence_core::weapons::WeaponKind),
}

pub const UNLOCK_ORDER: [Unlock; 8] = [
    Unlock::Land(LandKind::Rug),
    Unlock::Item(Item::CatBell),
    Unlock::Land(LandKind::Mousetrap),
    Unlock::Item(Item::Thorns),
    Unlock::Item(Item::DustMagnet),
    Unlock::Item(Item::Pierce),
    Unlock::Weapon(defence_core::weapons::WeaponKind::Laser),
    Unlock::Weapon(defence_core::weapons::WeaponKind::Mines),
];

impl Unlock {
    /// Слово в базе: `kind` и `key`.
    pub fn row(self) -> (&'static str, String) {
        let key = |v: serde_json::Value| v.as_str().unwrap_or_default().to_owned();
        match self {
            Unlock::Land(l) => ("land", key(serde_json::to_value(l).unwrap_or_default())),
            Unlock::Item(i) => ("item", key(serde_json::to_value(i).unwrap_or_default())),
            Unlock::Weapon(w) => ("weapon", key(serde_json::to_value(w).unwrap_or_default())),
        }
    }

    pub fn from_row(kind: &str, key: &str) -> Option<Unlock> {
        let v = serde_json::Value::String(key.to_owned());
        match kind {
            "land" => serde_json::from_value(v).ok().map(Unlock::Land),
            "item" => serde_json::from_value(v).ok().map(Unlock::Item),
            "weapon" => serde_json::from_value(v).ok().map(Unlock::Weapon),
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
    /// Кадры, потерянный ввод и отпечатки состояния; страница шлёт, когда у партии включён протокол.
    #[serde(default)]
    pub page: Option<defence_core::protocol::PageStats>,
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
    /// Защищена этим человеком на спокойном режиме — открыт «Хард».
    pub won: bool,
    pub won_hard: bool,
    /// Лучший результат в бесконечных волнах: сколько волн пройдено.
    pub best_endless: Option<i32>,
    /// Лучшее число звёзд за одну партию на обычных волнах.
    pub best_stars: Option<i32>,
    /// Хард: лучшее число звёзд за партию и сколько волн пройдено дальше всего.
    pub best_hard_stars: Option<i32>,
    pub best_hard_waves: Option<i32>,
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

/// Последний выбор игрока в мастере начала партии.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DefenceLastChoice {
    pub figurine_id: Option<Uuid>,
    pub hard: bool,
    pub endless: bool,
    pub condition: Option<String>,
    pub squad_size: u8,
    pub card_ids: Vec<Uuid>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DefenceHomeDto {
    pub enabled: bool,
    pub works: Vec<DefenceWorkDto>,
    pub guest: bool,
    pub guest_waves: u8,
    /// Хард открыт на любой работе (настройка автора).
    pub hard_open: bool,
    /// «Вместе» включено: на странице есть вход в совместную партию.
    pub coop_open: bool,
    /// Масштаб комнаты на странице, в процентах.
    pub camera_zoom: u16,
    /// Сила тряски поля в процентах.
    pub shake_percent: u16,
    /// Отряд гостя: слаги.
    pub guest_cards: Vec<String>,
    /// Свои карты, которые можно взять в отряд.
    pub own_cards: Vec<Uuid>,
    pub levels: Vec<DefenceCardLevel>,
    pub unlocked: Vec<Unlock>,
    pub current: Option<DefenceRunDto>,
    pub images: std::collections::BTreeMap<String, String>,
    pub fx_presets: Vec<FxPreset>,
    pub card_fx: std::collections::BTreeMap<String, String>,
    pub race_fx: std::collections::BTreeMap<String, String>,
    /// Сборки выстрела, назначенные картам, и кому какая (слаг → id сборки).
    pub shot_builds: Vec<ShotBuildDef>,
    pub card_shot: std::collections::BTreeMap<String, String>,
    pub daily_dust_cap: i32,
    pub dust_room: i32,
    /// Побитые вредители человека: (вид, сколько). У гостя пусто.
    pub bestiary: Vec<(String, i32)>,
    /// Оружие человека для профиля: любимое первым. У гостя пусто.
    #[serde(default)]
    pub weapon_stats: Vec<WeaponStatDto>,
    /// Прошлый выбор в мастере; у гостя и у нового игрока нет.
    pub last_choice: Option<DefenceLastChoice>,
}

/// Итог оружия одного вида в профиле.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct WeaponStatDto {
    pub kind: String,
    pub damage: i64,
    pub kills: i64,
    pub fired: i64,
    pub taken: i64,
    pub games: i32,
    pub best_damage: i32,
    pub best_kills: i32,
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

    #[test]
    fn effect_presets_are_cleaned() {
        let mut s = DefenceSettings::default();
        let mut bad = FxPreset { id: "a b!c".into(), name: "x".into(), ..Default::default() };
        bad.projectile.kind = "evil".into();
        bad.projectile.color = "red".into();
        bad.projectile.size = 9000;
        bad.sound.shot = "javascript:1".into();
        bad.sound.hit = "/static/audio/a.mp3".into();
        s.fx_presets.push(bad);
        s.fx_presets.push(FxPreset { id: "ab".into(), ..Default::default() });
        s.fx_presets.push(FxPreset { id: "ab".into(), ..Default::default() });
        s.fx_presets.push(FxPreset::default());
        s.card_fx.insert("card-1".into(), "ab".into());
        s.card_fx.insert("card-2".into(), "gone".into());
        let s = s.clamped();
        assert_eq!(s.fx_presets.len(), 2);
        let p = &s.fx_presets[0];
        assert_eq!(p.id, "abc");
        assert_eq!(p.projectile.kind, "orb");
        assert_eq!(p.projectile.color, "#c65f3c");
        assert_eq!(p.projectile.size, 400);
        assert_eq!(p.sound.shot, "");
        assert_eq!(p.sound.hit, "/static/audio/a.mp3");
        assert_eq!(s.card_fx.len(), 1);
    }

    #[test]
    fn effect_abilities_and_races_are_cleaned() {
        let mut s = DefenceSettings::default();
        let mut p = FxPreset { id: "a".into(), ..Default::default() };
        p.throw = FxAbility { kind: "ring".into(), color: "nope".into(), size: 5 };
        p.area = FxAbility { kind: "ring".into(), color: "#112233".into(), size: 9999 };
        p.sound.volume = 250;
        s.fx_presets.push(p);
        s.race_fx.insert("race-1".into(), "a".into());
        s.race_fx.insert("race-2".into(), "gone".into());
        let s = s.clamped();
        let p = &s.fx_presets[0];
        assert_eq!(p.throw, FxAbility { kind: String::new(), color: String::new(), size: 40 });
        assert_eq!(p.area, FxAbility { kind: "ring".into(), color: "#112233".into(), size: 400 });
        assert_eq!(p.sound.volume, 100);
        assert_eq!(s.race_fx.len(), 1);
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
    /// `settings`, `waves`, `pictures`, `work`; у прежних записей ещё `tree`.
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

#[cfg(test)]
mod shot_build_tests {
    use super::*;

    #[test]
    fn shot_builds_are_cleaned_and_cards_point_only_at_real_builds() {
        let mut s = DefenceSettings::default();
        let mut b = ShotBuildDef { id: "u:a".into(), name: "  Пулемёт  ".into(), color: "red".into(), ..Default::default() };
        b.numbers.insert("shotSpeed".into(), i32::MAX);
        b.numbers.insert("mouseHp".into(), 5);
        b.kind = "nonsense".into();
        s.shot_builds.push(b.clone());
        s.shot_builds.push(b);
        s.shot_builds.push(ShotBuildDef { id: String::new(), name: "x".into(), ..Default::default() });
        s.card_shot.insert("card-1".into(), "u:a".into());
        s.card_shot.insert("card-2".into(), "gone".into());
        let s = s.clamped();
        assert_eq!(s.shot_builds.len(), 1);
        assert_eq!(s.shot_builds[0].name, "Пулемёт");
        assert_eq!(s.shot_builds[0].color, "");
        assert_eq!(s.shot_builds[0].kind, "");
        assert_eq!(s.shot_builds[0].numbers.len(), 1);
        assert!(s.shot_builds[0].numbers["shotSpeed"] < i32::MAX);
        assert_eq!(s.card_shot.len(), 1);
    }

    #[test]
    fn shake_percent_is_kept_inside_its_limits_and_starts_low() {
        let high = DefenceSettings { shake_percent: 900, ..Default::default() }.clamped();
        assert_eq!(high.shake_percent, 100);
        assert_eq!(DefenceSettings::default().shake_percent, 40);
    }

    #[test]
    fn camera_zoom_is_kept_inside_its_limits() {
        let low = DefenceSettings { camera_zoom: 1, ..Default::default() }.clamped();
        let high = DefenceSettings { camera_zoom: 900, ..Default::default() }.clamped();
        assert_eq!((low.camera_zoom, high.camera_zoom), (40, 200));
        assert_eq!(DefenceSettings::default().camera_zoom, 100);
    }
}
