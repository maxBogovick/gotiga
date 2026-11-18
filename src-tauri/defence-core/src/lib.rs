//! «Оборона работы» — правила реального времени (TASKS-WORK-DEFENCE.md § 3.1).
//!
//! Работа автора стоит в центре комнаты, вредители выходят волнами с четырёх
//! сторон, игрок водит одну карту из трёх, две другие стоят и бьют сами.
//!
//! Партия — это цикл вокруг [`step`]: чистая функция `(state, input) ->
//! (state, events)`. Один шаг — 1/30 секунды, числа только целые, координаты
//! в тысячных клетки, случай из зерна. Часов здесь нет: пауза — это когда
//! страница не зовёт `step`. Между волнами состояние меняют только команды
//! ([`command`]): награда, «Магазин», дерево, земли, починка, лечение, замена.
//! Сервер переигрывает волну по записи нажатий ([`replay::play_wave`]) тем же
//! кодом, поэтому одна и та же запись даёт одну и ту же партию.
//!
//! ```
//! use defence_core::*;
//!
//! let setup = Setup {
//!     seed: 7,
//!     work: WorkSpec { health: 120, armor: 0, material: Material::Cloth },
//!     squad: vec![Member::from(card::CardStats { power: 4, health: 6, reach: 1, step: 1, ..Default::default() }); 3],
//!     ..Default::default()
//! };
//! let mut state = new_game(&setup);
//! let (next, _) = begin_wave(state);
//! state = next;
//! for _ in 0..30 {
//!     let (next, _events) = step(state, &Input::default());
//!     state = next;
//! }
//! assert_eq!(state.tick, 30);
//! ```

pub mod analysis;
pub mod audit;
pub mod balance;
pub mod batch;
mod balance_calc;
pub mod boss;
pub mod bot;
pub mod card;
pub mod condition;
pub mod coop;
pub mod ground;
pub mod one_by_one;
pub mod level;
pub mod protocol;
pub mod replay;
pub mod rng;
pub mod shop;
pub mod shot_build;
pub mod stats;
pub mod trace;
pub mod team;
pub mod upgrades;
pub mod waves;
pub mod weapons;

use serde::{Deserialize, Serialize};

use ground::{Land, LandKind};
pub use ground::Room;
use trace::{Calc, CalcKind, Src, Step};
use shop::{Item, Mods};

pub const STEPS_PER_SECOND: u32 = 30;
/// Комната: 16 × 10 клеток.
/// Это размер обычной комнаты; размер идущей партии — `State::room`.
pub const ROOM_W: i32 = 16_000;
pub const ROOM_H: i32 = 10_000;
pub const CENTER_X: i32 = ROOM_W / 2;
pub const CENTER_Y: i32 = ROOM_H / 2;
/// Радиус работы: ближе карты не подходят.
pub const WORK_RADIUS: i32 = 700;
pub const FIGHTER_RADIUS: i32 = 380;
const EDGE: i32 = 250;

/// Ближе этого к своему радиусу удара вредитель считается дошедшим: шаг в
/// одну-две тысячных округляется в ноль, и он не дошёл бы никогда.
const ARRIVED: i32 = 8;
/// Вредитель выбирает цель раз в столько шагов, а не каждый шаг.
const THINK_EVERY: u32 = 10;

// ── Входные биты ────────────────────────────────────────────────────────
pub const HELD_UP: u8 = 1;
pub const HELD_DOWN: u8 = 2;
pub const HELD_LEFT: u8 = 4;
pub const HELD_RIGHT: u8 = 8;
pub const PRESS_SWITCH: u8 = 1;
pub const PRESS_ACT1: u8 = 2;
pub const PRESS_ACT2: u8 = 4;
pub const PRESS_ACT3: u8 = 8;
/// Особая способность: работает, когда шкала заряда полна.
pub const PRESS_SPECIAL: u8 = 16;
/// Выбор усиления на волну: первое, второе, третье из предложенных.
pub const PRESS_BOOST: [u8; 3] = [32, 64, 128];

/// Что игрок сделал за этот шаг. `held` — клавиши, которые зажаты; `pressed` —
/// нажатые именно в этот шаг (Tab, 1–3). Мышь — точка в комнате. `auto` —
/// способности карты под управлением срабатывают сами, когда у точки мыши есть
/// вредитель ([`auto_presses`]); клавиши 1–3 при этом тоже работают.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Input {
    pub held: u8,
    pub pressed: u8,
    pub aim_x: i32,
    pub aim_y: i32,
    pub auto: bool,
    /// Клавиша `R`, только в этот шаг: 0 — нет, 1 — выбросить последнее оружие, 2 и дальше — слот (номер минус два).
    pub drop: u8,
}

// ── Словарь ─────────────────────────────────────────────────────────────

/// Из чего работа. Список закрыт (§ 9.11 «Материал»).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Material {
    Ceramic,
    Cloth,
    Metal,
    Wood,
    Resin,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PestKind {
    Mouse,
    Moth,
    /// Сырость: медленная, идёт к работе, оставляет мокрые пятна.
    Damp,
    /// Луч солнца: не убивается, гаснет, когда на линии до работы стоит карта.
    Sunbeam,
    Cat,
    /// Вор: бежит к пыли на полу, уносит её; побитый роняет унесённое.
    Thief,
    /// Вожак мышей: крупный и крепкий, мыши рядом с ним бегут быстрее.
    Alpha,
    /// Матка моли: летит к работе и выпускает новых молей.
    Queen,
    /// Солнечный босс первой волны (`boss.rs`): стоит у окна, пускает лучи.
    SunBoss,
    /// Луч босса: поджигает работу; карта на его линии отражает его в босса.
    FireBeam,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Side {
    Top,
    Right,
    Bottom,
    Left,
}

/// Способности — закрытый список действий (TASKS-WORK-DEFENCE.md § 2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Action {
    /// Снаряд в сторону мыши.
    Shot,
    /// Удар по всем вокруг карты.
    Area,
    /// Бросок в точку мыши, бьёт по площади там.
    Throw,
    /// Щит себе и картам рядом.
    Shield,
    /// Лечение себе и картам рядом.
    Heal,
    /// Замедление вредителей вокруг точки мыши.
    Slow,
    /// Рывок к мыши с ударом там, где карта остановилась.
    Dash,
}

impl Action {
    /// Шагов до следующего раза.
    pub fn cooldown(self) -> u16 {
        match self {
            Action::Shot => 60,
            Action::Dash => 90,
            Action::Area | Action::Throw => 120,
            Action::Slow => 240,
            Action::Shield | Action::Heal => 300,
        }
    }
}

/// Награда после волны: одна из трёх на выбор, бесплатно. Список закрыт;
/// действует до конца партии.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Reward {
    /// +`REPAIR` к здоровью работы.
    Repair,
    /// +2 к урону ударов и способностей всех карт.
    Damage,
    /// +1 к броне всех карт (в числах режима +2).
    Armor,
    /// +12 к здоровью всех карт.
    Health,
    /// Способности возвращаются на 20 % быстрее.
    Quicker,
    /// +500 к радиусу обычного удара.
    Reach,
    /// +15 к скорости.
    Speed,
    // Награды, которых нет в числах ступеней: предлагаются картам с деревом
    // версии 2 (план роста, этап 3).
    /// Весь отряд вылечен и встал.
    Mending,
    /// Каждая карта получает ещё одно очко дерева.
    Insight,
    /// Ещё одна земля к расстановке.
    LandPick,
    /// +1 к броне работы.
    WorkArmor,
    /// Работа не получает урона первые секунды каждой волны.
    WorkShield,
}

const REWARDS: [Reward; 7] =
    [Reward::Repair, Reward::Damage, Reward::Armor, Reward::Health, Reward::Quicker, Reward::Reach, Reward::Speed];
/// Остальные награды: лечение отряда, подсказка, земля, броня и щит работы.
const REWARDS_MORE: [Reward; 5] =
    [Reward::Mending, Reward::Insight, Reward::LandPick, Reward::WorkArmor, Reward::WorkShield];

/// Что показано на выбор: награда или предмет «Магазина».
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum OfferKind {
    Rewards,
    Shop,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PestNumbers {
    pub hp: i32,
    pub armor: i32,
    pub speed: i32,
    pub hit: i32,
    pub period: u16,
    pub range: i32,
    pub radius: i32,
    /// Летит: не толкается с остальными, ширмы и ленту не замечает.
    pub flies: bool,
    /// На сколько отбрасывает карту при ударе.
    pub knockback: i32,
}

impl PestKind {
    /// Летит: не толкается с остальными, ширмы и ленту не замечает.
    pub fn flies(self) -> bool {
        matches!(self, PestKind::Moth | PestKind::Queen | PestKind::Sunbeam | PestKind::SunBoss | PestKind::FireBeam)
    }

    /// Числа по умолчанию (в партии движок читает `State::balance`).
    pub fn numbers(self) -> PestNumbers {
        balance::Balance::default().pest(self)
    }

    /// Луч: не цель для ударов, идёт от окна к работе.
    pub fn is_beam(self) -> bool {
        matches!(self, PestKind::Sunbeam | PestKind::FireBeam)
    }

    /// Урон по работе этого материала, в процентах (по умолчанию).
    pub fn against(self, m: Material) -> i32 {
        balance::Balance::default().against(self, m)
    }

    /// Можно ли по нему бить: лучи не убиваются.
    pub fn targetable(self) -> bool {
        !self.is_beam()
    }
}

// ── Настройка ───────────────────────────────────────────────────────────

/// Зерно в JSON — строкой. Страница читает состояние через `JSON.parse`, а
/// число больше 2⁵³ там теряет младшие цифры: браузер играл бы волну с другим
/// случаем, чем сервер, и переигровка не сходилась бы. Читается и строка, и
/// число (партии, сохранённые до этого).
mod seed_text {
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(v: &u64, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&v.to_string())
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<u64, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Either {
            Text(String),
            Number(u64),
        }
        match Either::deserialize(d)? {
            Either::Text(t) => t.parse().map_err(serde::de::Error::custom),
            Either::Number(n) => Ok(n),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkSpec {
    pub health: i32,
    pub armor: i32,
    pub material: Material,
}

impl Default for WorkSpec {
    fn default() -> Self {
        WorkSpec { health: 100, armor: 0, material: Material::Ceramic }
    }
}

/// Карта отряда: показатели с полки и уровень обороны.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Member {
    #[serde(flatten)]
    pub stats: card::CardStats,
    #[serde(default)]
    pub level: u8,
    /// Сборка выстрела карты (`shot_build`): свои числа выстрела; пусто — общие.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub shot: std::collections::BTreeMap<String, i32>,
    /// Слотов оружия у этой карты; 0 — столько, сколько в числе `weapons.slots`.
    #[serde(default, skip_serializing_if = "is_zero_u8")]
    pub weapon_slots: u8,
}

impl From<card::CardStats> for Member {
    fn from(stats: card::CardStats) -> Self {
        Member { stats, level: 1, shot: Default::default(), weapon_slots: 0 }
    }
}

impl Member {
    pub fn new(stats: card::CardStats, level: u8) -> Self {
        Member { stats, level, shot: Default::default(), weapon_slots: 0 }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Setup {
    #[serde(with = "seed_text")]
    pub seed: u64,
    pub work: WorkSpec,
    /// Герой первым, затем два помощника.
    pub squad: Vec<Member>,
    /// Волны автора; нет — волны по умолчанию ([`waves::built_in`]).
    #[serde(default)]
    pub waves: Option<Vec<Vec<waves::Group>>>,
    /// Хард: волны по таймеру, место выхода случайное, работа внизу (`TASKS-DEFENCE-HARD.md`).
    #[serde(default)]
    pub hard: bool,
    /// Бесконечные волны: после 10-й волны идут дальше по формуле
    /// (`waves::endless`) до `effects.endlessWaves`.
    #[serde(default)]
    pub endless: bool,
    /// Условие партии (`condition.rs`); нет — без условия.
    #[serde(default)]
    pub condition: Option<condition::Condition>,
    /// Сколько волн играть: у гостя — проба, первые три.
    #[serde(default)]
    pub wave_limit: Option<u8>,
    /// Открытые печатью предметы и земли (закрытые по умолчанию).
    #[serde(default)]
    pub unlocked_items: Vec<Item>,
    #[serde(default)]
    pub unlocked_lands: Vec<LandKind>,
    /// Виды оружия, открытые печатью (закрытые по умолчанию).
    #[serde(default)]
    pub unlocked_weapons: Vec<weapons::WeaponKind>,
    /// Числа режима из админки. Нет — числа по умолчанию (те же, что были
    /// зашиты в движок).
    #[serde(default)]
    pub balance: balance::Balance,
    /// Писать в поток событий разбор расчёта (протокол боя). Ход игры не меняет.
    #[serde(default)]
    pub trace: bool,
    /// Совместная партия: сколько мест (1–3; одно место играет как одиночная, это проверяет тест). 0 — одиночная. Карта места `i` — `squad[i]`.
    #[serde(default, skip_serializing_if = "is_zero8")]
    pub seats: u8,
    /// «Масштаб комнаты» в процентах: ниже 100 — комната больше (`Room::for_percent`);
    /// 0 и 100 и выше — обычная.
    #[serde(default, skip_serializing_if = "is_zero16")]
    pub room_percent: u16,
}

// ── Партия ──────────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Phase {
    /// Между волнами: `wave` — номер следующей.
    Ready,
    Fighting,
    Won,
    Lost,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Work {
    pub hp: i32,
    pub max_hp: i32,
    pub armor: i32,
    pub material: Material,
    /// Ступень следов: 0 — чисто, 3 — меньше четверти здоровья.
    pub marks: u8,
    /// Огонь от лучей босса, 0–3: урон каждую секунду растёт с уровнем. Гасит
    /// управляемая карта у работы с мышью на работе (по ступени за раз), сухая
    /// соль рядом (сразу) или починка (сразу). Между волнами не проходит.
    #[serde(default)]
    pub fire: u8,
    /// Шагов тушения до следующей ступени.
    #[serde(default)]
    pub quench: u16,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Fighter {
    pub slot: u8,
    pub x: i32,
    pub y: i32,
    pub hp: i32,
    pub max_hp: i32,
    pub hit: i32,
    pub radius: i32,
    pub period: u16,
    pub speed: i32,
    pub armor: i32,
    pub spell_defence: i32,
    pub actions: [Action; 3],
    /// Шагов до готовности каждой способности.
    pub ready: [u16; 3],
    /// Шагов до обычного удара.
    pub cooldown: u16,
    /// Сколько шагов подряд стоит.
    pub still: u16,
    pub shield: i32,
    pub shield_left: u16,
    pub fallen: bool,
    /// Текущая скорость ходьбы: растёт и гаснет за `ACCEL_STEPS` шагов.
    #[serde(default, skip_serializing_if = "is_zero_i32")]
    pub vx: i32,
    #[serde(default, skip_serializing_if = "is_zero_i32")]
    pub vy: i32,
    /// Скорость отбрасывания: гаснет за несколько шагов, путь равен силе отбрасывания.
    #[serde(default, skip_serializing_if = "is_zero_i32")]
    pub kx: i32,
    #[serde(default, skip_serializing_if = "is_zero_i32")]
    pub ky: i32,
    /// Карта, из которой собраны числа: по ней они пересчитываются ([`refit`]).
    pub card: Member,
    /// Очки улучшений, ещё не потраченные.
    pub points: u8,
    /// Откат способностей в процентах от обычного.
    pub cut: [i32; 3],
    /// Сила способностей в процентах.
    pub power: [i32; 3],
    /// Прибавка к броне, пока карта стоит.
    pub guard: i32,
    /// Очко уже возвращено в этой паузе между волнами.
    #[serde(default, skip_serializing_if = "is_false")]
    pub retaken: bool,
    /// Что добавили бонусы за состав (`team.rs`); пересчитывает `sync_team`.
    #[serde(default, skip_serializing_if = "team::Team::is_zero")]
    pub team: team::Team,
    /// Взятые улучшения по порядку взятия; ранг — сколько раз встречается.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ups: Vec<upgrades::Up>,
    /// Улучшения на выбор сейчас (до выбора).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub menu: Vec<upgrades::Up>,
    /// Убранные из предложений до конца партии (взять их по-прежнему можно).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub banned: Vec<upgrades::Up>,
    /// Оружие в слотах (`weapons.rs`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub weapons: Vec<weapons::Held>,
    /// Совместная партия: сколько шагов союзник уже стоит у павшей карты (`coop::revive`).
    #[serde(default, skip_serializing_if = "is_zero16")]
    pub revive: u16,
}

fn is_zero_u8(v: &u8) -> bool {
    *v == 0
}

fn is_false(v: &bool) -> bool {
    !*v
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "kind", content = "id")]
pub enum Target {
    Work,
    Fighter(u8),
    /// Лампа (номер земли).
    Land(u32),
    /// Кучка пыли на полу (номер): цель вора.
    Dust(u32),
    /// Оружие на полу (номер): цель вора.
    Weapon(u32),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Pest {
    pub id: u32,
    pub kind: PestKind,
    pub x: i32,
    pub y: i32,
    pub hp: i32,
    pub max_hp: i32,
    pub cooldown: u16,
    pub target: Target,
    pub slow_left: u16,
    /// Ранг «Замедление глубже» у замедлившего: пока замедлен, идёт ещё медленнее.
    #[serde(default, skip_serializing_if = "is_zero_u8")]
    pub deep: u8,
    /// Куда идёт сейчас: цель или клетка обхода ширмы.
    #[serde(default)]
    pub wx: i32,
    #[serde(default)]
    pub wy: i32,
    /// Сколько шагов подряд луч перекрыт картой.
    #[serde(default)]
    pub blocked: u16,
    /// Шагов до следующего пятна сырости.
    #[serde(default)]
    pub drip: u16,
    /// Сколько ещё светит луч солнца, если его не перекрыли.
    #[serde(default)]
    pub life: u16,
    /// Скорость, проценты от обычной (из группы расписания).
    #[serde(default = "waves::full")]
    pub speed: u16,
    /// Сколько шагов осталось до удара: вредитель замахивается и стоит.
    #[serde(default, skip_serializing_if = "is_zero16")]
    pub windup: u16,
    /// Разновидность внутри вида: 0 обычный, 1 шустрый (мельче, быстрее, слабее), 2 крупный
    /// (медленнее, крепче, даёт на пылинку больше). Бывает только у мыши и моли.
    #[serde(default, skip_serializing_if = "is_zero_u8")]
    pub variant: u8,
    /// Сколько пыли унёс вор: выпадет, когда его побьют.
    #[serde(default, skip_serializing_if = "is_zero_i32")]
    pub loot: i32,
    /// Скорость отбрасывания, как у карты.
    #[serde(default, skip_serializing_if = "is_zero_i32")]
    pub kx: i32,
    #[serde(default, skip_serializing_if = "is_zero_i32")]
    pub ky: i32,
}

/// Пыль на полу: падает с побитого вредителя, её подбирает карта, подойдя близко.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DustPile {
    pub id: u32,
    pub x: i32,
    pub y: i32,
    pub amount: i32,
    /// Шагов до того, как пыль пропадёт.
    pub left: u16,
}

/// Усиление на волну: во время боя, набрав опыт, игрок берёт одно из трёх; оно
/// действует до конца волны. «Лечение» и «Заряд» срабатывают сразу.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Boost {
    Damage,
    Armor,
    Speed,
    Reach,
    Quicker,
    Greed,
    Mending,
    Charge,
}

impl Boost {
    pub const ALL: [Boost; 8] = [Boost::Damage, Boost::Armor, Boost::Speed, Boost::Reach, Boost::Quicker, Boost::Greed, Boost::Mending, Boost::Charge];

    /// Действует до конца волны (иначе срабатывает сразу и не снимается).
    fn lasts(self) -> bool {
        !matches!(self, Boost::Mending | Boost::Charge)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Shot {
    pub id: u32,
    /// Чья способность.
    pub slot: u8,
    pub x: i32,
    pub y: i32,
    pub vx: i32,
    pub vy: i32,
    pub left: u16,
    pub damage: i32,
    /// 0 — бьёт первого встречного; больше — взрыв этого радиуса в конце пути.
    pub area: i32,
    /// Сколько ещё вредителей пробьёт, прежде чем остановиться.
    #[serde(default)]
    pub pierce: u8,
    /// Кого задел последним: одного дважды не бьёт.
    #[serde(default)]
    pub last: u32,
    /// Кого задел перед ним: на отрезке за шаг один вредитель не должен достаться дважды.
    #[serde(default, skip_serializing_if = "is_zero32")]
    pub last2: u32,
    /// Сколько шагов замедляет вредителей там, куда упал (эффект «Бросок»).
    #[serde(default, skip_serializing_if = "is_zero16")]
    pub slow: u16,
    /// Вредитель, на которого указывал курсор при выстреле: для него попадание
    /// засчитывается на полтора раза шире. Направление от этого не меняется.
    #[serde(default, skip_serializing_if = "is_zero32")]
    pub assist: u32,
    /// Сколько раз ещё отразится от стен комнаты (рикошет).
    #[serde(default, skip_serializing_if = "is_zero_u8")]
    pub bounces: u8,
    /// Осколок: сам не раскалывается.
    #[serde(default, skip_serializing_if = "is_false")]
    pub frag: bool,
    /// Бумеранг идёт назад к карте.
    #[serde(default, skip_serializing_if = "is_false")]
    pub back: bool,
    /// Сколько шагов длится один пролёт; бумеранг тратит столько же на возвращение.
    #[serde(default, skip_serializing_if = "is_zero16")]
    pub span: u16,
    /// Код оружия и уровня (`weapons::code`); 0 — выстрел не из оружия.
    #[serde(default, skip_serializing_if = "is_zero8")]
    pub weapon: u8,
}

/// Что показать от нового свойства выстрела: цепь, рикошет, осколки, взрыв, возврат.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ShotFxKind {
    /// Урон перескочил с `(x, y)` на `(x2, y2)`.
    Chain,
    /// Выстрел отразился от стены в точке `(x, y)`.
    Ricochet,
    /// Из `(x, y)` разлетелись осколки.
    Split,
    /// Взрыв радиуса `x2` в точке `(x, y)`.
    Blast,
    /// Бумеранг повернул назад в точке `(x, y)`.
    Return,
}

fn is_zero_i32(v: &i32) -> bool {
    *v == 0
}

fn is_zero64(v: &u64) -> bool {
    *v == 0
}

fn is_zero8(v: &u8) -> bool {
    *v == 0
}

fn is_zero32(v: &u32) -> bool {
    *v == 0
}

fn is_zero16(v: &u16) -> bool {
    *v == 0
}

/// Вредитель, которому ещё выходить.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Spawn {
    pub at: u32,
    pub kind: PestKind,
    pub side: Side,
    #[serde(default = "waves::full")]
    pub speed: u16,
    /// Место выхода (хард): не задано (`NO_SPOT`) — у края комнаты со стороны `side`.
    #[serde(default = "no_spot", skip_serializing_if = "is_no_spot")]
    pub x: i32,
    #[serde(default = "no_spot", skip_serializing_if = "is_no_spot")]
    pub y: i32,
    /// Первый в группе: за `hard.spawnWarn` шагов до него страница подсвечивает место.
    #[serde(default, skip_serializing_if = "is_false")]
    pub warn: bool,
}

/// У вредителя нет заданного места выхода.
pub const NO_SPOT: i32 = -1;

fn no_spot() -> i32 {
    NO_SPOT
}

fn is_no_spot(v: &i32) -> bool {
    *v == NO_SPOT
}

impl Spawn {
    /// Выход у края комнаты со стороны `side` (спокойный режим, события волны, босс).
    pub fn edge(at: u32, kind: PestKind, side: Side, speed: u16) -> Spawn {
        Spawn { at, kind, side, speed, x: NO_SPOT, y: NO_SPOT, warn: false }
    }
}

/// Событие внутри волны: одно на волну, начиная со второй, кроме волн с боссом.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum WaveEventKind {
    /// Нашествие: много мышей разом с одной стороны.
    Swarm,
    /// Сквозняк: всех на поле сдвигает в одну сторону.
    Draft,
    /// Последний натиск: когда вредителей почти не осталось, выходит свежая стая со всех сторон.
    Rush,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WaveEvent {
    pub kind: WaveEventKind,
    /// Шаг, на котором оно сработает; у «Последнего натиска» — 0, он ждёт, пока вредителей станет мало.
    pub at: u32,
    pub side: Side,
    /// 0 — ждёт, 1 — предупреждение показано, 2 — прошло.
    pub stage: u8,
}

/// Мокрое пятно сырости.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Puddle {
    pub x: i32,
    pub y: i32,
    pub left: u16,
}


#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct State {
    /// Шаг внутри волны.
    pub tick: u32,
    /// Размер комнаты в клетках; обычная — 16 × 10 (`Setup::room_percent`).
    #[serde(default, skip_serializing_if = "Room::is_base")]
    pub room: Room,
    /// Протокол боя включён: события шага дополняются разбором расчёта.
    #[serde(default, skip_serializing_if = "is_false")]
    pub trace: bool,
    /// Звёзды за каждую пройденную волну партии по порядку (0–3).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ratings: Vec<u8>,
    /// Для оценки волны: здоровье работы на старте, сколько карт пало, лучшая серия.
    #[serde(default, skip_serializing_if = "is_zero_i32")]
    pub stat_start_hp: i32,
    #[serde(default, skip_serializing_if = "is_zero8")]
    pub stat_falls: u8,
    #[serde(default, skip_serializing_if = "is_zero16")]
    pub stat_streak: u16,
    /// Событие этой волны.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wave_event: Option<WaveEvent>,
    /// Опыт волны и сколько его нужно до следующего выбора усиления.
    #[serde(default, skip_serializing_if = "is_zero16")]
    pub xp: u16,
    #[serde(default, skip_serializing_if = "is_zero16")]
    pub xp_need: u16,
    /// Усиления на выбор прямо сейчас; пока не пусто, игра ждёт выбора (страница не ходит).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub boost_offer: Vec<Boost>,
    /// Предложения усилений, которые набраны, но ещё не открыты: игрок берёт их, когда ему удобно.
    #[serde(default, skip_serializing_if = "is_zero8")]
    pub boost_queued: u8,
    /// Взятые в этой волне усиления: в конце волны снимаются.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub boosts: Vec<Boost>,
    /// Заряд особой способности: растёт с убийствами, полный — `CHARGE_MAX`.
    #[serde(default, skip_serializing_if = "is_zero16")]
    pub charge: u16,
    /// Сколько вредителей подряд побито с паузами не длиннее `STREAK_WINDOW`.
    #[serde(default, skip_serializing_if = "is_zero16")]
    pub streak: u16,
    /// Шаг последнего убийства серии.
    #[serde(default, skip_serializing_if = "is_zero32")]
    pub streak_tick: u32,
    /// Номер волны с нуля: идущей или следующей.
    pub wave: u8,
    pub waves: u8,
    pub phase: Phase,
    pub work: Work,
    pub squad: Vec<Fighter>,
    /// Какой картой управляет игрок.
    pub control: u8,
    pub pests: Vec<Pest>,
    /// Пыль на полу.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub drops: Vec<DustPile>,
    /// Оружие на полу.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub weapon_drops: Vec<weapons::WeaponDrop>,
    /// Оружие, унесённое ворами: номер вора и что унёс. Падает рядом, когда вора побьют.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub weapon_loot: Vec<(u32, weapons::WeaponKind, u8, u16)>,
    /// Горящие лужи от огненных горшков.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fires: Vec<weapons::Fire>,
    /// Мины на полу.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mines: Vec<weapons::Mine>,
    /// Счётчик номеров оружия на полу: номера не повторяются и не зависят от шага.
    #[serde(default, skip_serializing_if = "is_zero32")]
    pub weapon_seq: u32,
    /// Сколько вредителей подряд побито без выпадения оружия: шанс понемногу растёт.
    #[serde(default, skip_serializing_if = "is_zero16")]
    pub weapon_pity: u16,
    /// Что сделало оружие каждого вида за партию (для «Итога партии»).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub weapon_tally: Vec<weapons::Tally>,
    pub shots: Vec<Shot>,
    pub spawns: Vec<Spawn>,
    pub next_id: u32,
    #[serde(with = "seed_text")]
    pub seed: u64,
    /// Награды на выбор после волны; пока не пусто, следующая волна не
    /// начинается.
    #[serde(default)]
    pub offer: Vec<Reward>,
    /// Сколько раз взята награда «быстрее».
    #[serde(default)]
    pub quick: u8,
    /// Взятые награды по порядку: страница показывает их над полем и после
    /// перезагрузки.
    #[serde(default)]
    pub rewards: Vec<Reward>,
    /// Волны партии: из настройки, чтобы переигровка не зависела от умолчаний.
    #[serde(default)]
    pub plan: Vec<Vec<waves::Group>>,
    #[serde(default)]
    pub hard: bool,
    /// Средний уровень обороны отряда в начале партии.
    #[serde(default)]
    pub squad_level: u8,
    /// Пыль этой партии: на старте ноль, тратится в «Магазине».
    #[serde(default)]
    pub dust: i32,
    /// Сколько пыли набрано за партию всего.
    #[serde(default)]
    pub dust_earned: i32,
    #[serde(default)]
    pub mods: Mods,
    /// Купленное за партию, по порядку покупок.
    #[serde(default)]
    pub bought: Vec<Item>,
    /// Предметы «Магазина» на выбор после волны.
    #[serde(default)]
    pub shop: Vec<Item>,
    /// Сколько раз чинили работу за пыль: каждая следующая дороже.
    #[serde(default)]
    pub repairs: u8,
    /// Сколько раз возвращали очко дерева за пыль: каждый следующий дороже.
    #[serde(default, skip_serializing_if = "is_zero8")]
    pub retakes: u8,
    /// Зерно «Других вариантов»: отдельное от зерна партии, чтобы повторные
    /// броски не сдвигали случай внутри волны. 0 — ещё не заведено.
    #[serde(default, with = "seed_text", skip_serializing_if = "is_zero64")]
    pub offer_seed: u64,
    /// Сколько раз в этой паузе нажимали «Другие варианты».
    #[serde(default, skip_serializing_if = "is_zero8")]
    pub more_used: u8,
    /// Убранные за партию варианты: больше не выпадают.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub banned_rewards: Vec<Reward>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub banned_items: Vec<Item>,
    /// Итог партии: урон, убитые, лечение (`stats.rs`). Старые партии без него.
    #[serde(default, skip_serializing_if = "stats::Tally::is_empty")]
    pub stats: stats::Tally,
    /// Действующие бонусы за состав (`team.rs`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bonuses: Vec<team::Active>,
    /// Бесконечные волны и условие партии: страница показывает их в бою и в
    /// конце (`condition.rs`).
    #[serde(default, skip_serializing_if = "is_false")]
    pub endless: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub condition: Option<condition::Condition>,
    /// Сколько очков дерева ещё после каждой волны (условие «Без земель»).
    #[serde(default, skip_serializing_if = "is_zero8")]
    pub extra_points: u8,
    /// Свободные очки отряда на любое открытое улучшение (версия 3).
    #[serde(default, skip_serializing_if = "is_zero8")]
    pub free_points: u8,
    /// Здоровье работы в начале партии: от него считаются проценты улучшения
    /// «Здоровье работы». 0 — старая партия.
    #[serde(default, skip_serializing_if = "is_zero_i32")]
    pub work_base: i32,
    #[serde(default)]
    pub lands: Vec<Land>,
    /// Сколько земель ещё можно поставить.
    #[serde(default)]
    pub land_picks: u8,
    #[serde(default)]
    pub puddles: Vec<Puddle>,
    /// Шагов, пока работа не получает урона.
    #[serde(default)]
    pub work_shield: u16,
    #[serde(default)]
    pub unlocked_items: Vec<Item>,
    #[serde(default)]
    pub unlocked_lands: Vec<LandKind>,
    /// Виды оружия, открытые печатью.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unlocked_weapons: Vec<weapons::WeaponKind>,
    /// Босс идущей волны, пока он жив (`boss.rs`).
    #[serde(default)]
    pub boss: Option<boss::Boss>,
    /// Босс этой волны уже вышел: волна не кончается, пока он не вышел.
    #[serde(default)]
    pub boss_called: bool,
    /// Какой босс в конце идущей или следующей волны (для расписания на странице).
    #[serde(default)]
    pub boss_next: Option<PestKind>,
    /// Хард: на каком шаге кончается идущая волна. В спокойном режиме 0.
    #[serde(default, skip_serializing_if = "is_zero32")]
    pub wave_end: u32,
    /// Хард: за сколько шагов до выхода группы показано место, и какая по счёту волна с
    /// боссом. Для страницы (числа баланса в её состояние не попадают); в спокойном 0.
    #[serde(default, skip_serializing_if = "is_zero32")]
    pub spawn_warn: u32,
    #[serde(default, skip_serializing_if = "is_zero8")]
    pub boss_every: u8,
    /// Хард: на каком шаге волны выходит босс.
    #[serde(default, skip_serializing_if = "is_zero32")]
    pub boss_at: u32,
    /// Числа, с которыми партия началась (`Setup::balance`, поправленные
    /// хардом). Идущая партия доигрывается с ними, что бы ни сохранил админ.
    /// Совместная партия: экономика каждого места. Пусто — одиночная партия.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub players: Vec<coop::Econ>,
    /// Место, чья экономика сейчас подставлена в поля (`coop::with_seat`). В сохранении не бывает.
    #[serde(skip)]
    pub seat: Option<u8>,
    #[serde(default, skip_serializing_if = "is_light")]
    pub balance: std::sync::Arc<balance::Balance>,
}

impl State {
    /// Хард по новым правилам: волны по таймеру, работа внизу. Партия старого «Тяжёлого»
    /// (`hard`, но работа в центре) доигрывается по прежним правилам.
    pub fn timed(&self) -> bool {
        self.hard && self.room.low
    }
}

thread_local! {
    static LIGHT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

fn is_light(_: &std::sync::Arc<balance::Balance>) -> bool {
    LIGHT.with(std::cell::Cell::get)
}

/// Внутри `f` состояние пишется без чисел `balance`: страница читает его каждый
/// кадр, а числа ей не нужны (около 8 КБ). Сохраняет и пересылает состояние
/// серверу обычная запись, с числами.
pub fn light<T>(f: impl FnOnce() -> T) -> T {
    LIGHT.with(|c| {
        let was = c.replace(true);
        let out = f();
        c.set(was);
        out
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "kind", content = "id")]
pub enum Who {
    Work,
    Fighter(u8),
    Pest(u32),
    Land(u32),
    /// Мокрое пятно сырости.
    Puddle,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "type")]
pub enum Event {
    WaveBegun { wave: u8 },
    /// Разбор расчёта: только при `State::trace` (протокол боя). Стоит в потоке сразу перед
    /// своим `Hit` (урон) или самостоятельно (лечение, заблокированный урон); проверка
    /// (`audit.rs`) на этот порядок опирается.
    Calc(Calc),
    Spawned { id: u32, pest: PestKind, side: Side },
    /// Хард: через `steps` шагов в этом месте выйдет группа (`kind` — первый вид).
    SpawnWarned { kind: PestKind, x: i32, y: i32, steps: u32 },
    /// Вор схватил пыль с пола.
    Stolen { id: u32, amount: i32, x: i32, y: i32 },
    /// Вредитель замахнулся: через `WINDUP_STEPS` шагов будет удар.
    Windup { id: u32, x: i32, y: i32 },
    /// `ability` — урон способностью, а не обычным ударом.
    Hit { by: Who, to: Who, amount: i32, x: i32, y: i32, ability: bool },
    /// Новое свойство выстрела сработало: только для показа, урон идёт событиями `Hit`.
    ShotFx { kind: ShotFxKind, x: i32, y: i32, x2: i32, y2: i32 },
    Healed { slot: u8, amount: i32 },
    /// `dust` — сколько пыли за него.
    PestDown { id: u32, pest: PestKind, x: i32, y: i32, dust: i32 },
    /// Серия убийств: сколько подряд.
    Streak { n: u16 },
    /// Оценка пройденной волны: звёзды и какие из трёх условий выполнены
    /// (работа без урона, серия, все карты на ногах).
    WaveRated { wave: u8, stars: u8, flags: [bool; 3] },
    /// Через `steps` шагов начнётся событие волны; новые вредители уже стоят в расписании.
    WaveEventWarned { kind: WaveEventKind, side: Side, steps: u32 },
    /// Событие началось (у «Сквозняка» — вот сейчас сдвигает).
    WaveEventBegun { kind: WaveEventKind, side: Side },
    /// Набралось опыта: на выбор три усиления на волну.
    BoostOffered { options: Vec<Boost> },
    /// Волна кончилась, а `count` усилений не выбраны: вместо них `dust` пыли.
    BoostLapsed { count: u8, dust: i32 },
    /// Усиление взято.
    BoostTaken { boost: Boost },
    /// Карта `slot` применила особую способность: удар по площади из точки.
    Special { slot: u8, x: i32, y: i32, radius: i32 },
    /// Оружие куплено картой `slot`.
    WeaponBought { slot: u8, kind: weapons::WeaponKind, price: i32 },
    /// Найденное оружие выброшено между волнами.
    WeaponDiscarded { slot: u8, kind: weapons::WeaponKind },
    /// Оружие продано, `refund` возвращено.
    WeaponSold { slot: u8, kind: weapons::WeaponKind, refund: i32 },
    /// Оружие выстрелило из карты `slot` в сторону точки `(tx, ty)`.
    WeaponFired { slot: u8, kind: weapons::WeaponKind, level: u8, x: i32, y: i32, tx: i32, ty: i32 },
    /// Оружие упало на пол (выпало или выброшено).
    WeaponDropped { id: u32, kind: weapons::WeaponKind, level: u8, x: i32, y: i32 },
    /// Карта `slot` подобрала оружие `id` с пола; `level` — какой уровень стал в слоте.
    WeaponTaken { slot: u8, kind: weapons::WeaponKind, level: u8, id: u32 },
    /// Оружие на полу пропало: никто не подобрал.
    WeaponLost { id: u32 },
    /// Вор `id` унёс оружие с пола.
    WeaponStolen { id: u32, kind: weapons::WeaponKind, x: i32, y: i32 },
    /// Заряды кончились, оружие ушло из слота.
    WeaponSpent { slot: u8, kind: weapons::WeaponKind },
    /// Пыль упала на пол.
    Dropped { id: u32, x: i32, y: i32, amount: i32 },
    /// Карту `slot` подобрала пыль.
    Collected { slot: u8, amount: i32, x: i32, y: i32 },
    Fell { slot: u8 },
    Switched { slot: u8 },
    Acted { slot: u8, action: Action, x: i32, y: i32 },
    WorkMarked { marks: u8 },
    /// `dust` — пыль за волну, без пыли за вредителей.
    WaveCleared { wave: u8, dust: i32 },
    RewardTaken { reward: Reward },
    Bought { item: Item, price: i32 },
    /// Последнее улучшение возвращено; `price` — сколько заплачено.
    Retaken { slot: u8, price: i32 },
    /// Взято улучшение; `rank` — какой теперь у него ранг.
    Picked { slot: u8, up: upgrades::Up, rank: u8 },
    /// «Другие варианты»: список заменён, `price` заплачено.
    MoreOptions { of: OfferKind, price: i32 },
    /// Вариант убран до конца партии.
    Removed { of: OfferKind, index: u8 },
    /// Улучшение убрано из предложений карты до конца партии.
    RemovedUpgrade { slot: u8, up: upgrades::Up },
    /// Предмет продан, `refund` возвращено.
    Sold { item: Item, refund: i32 },
    Placed { land: LandKind, cx: u8, cy: u8 },
    Repaired { amount: i32, price: i32 },
    SquadHealed { price: i32 },
    /// Совместная партия: союзник `by` возродил павшую карту `slot`.
    Revived { slot: u8, by: u8, hp: i32 },
    /// Совместная партия: место `from` передало месту `to` пыль.
    Gifted { from: u8, to: u8, amount: i32 },
    Replaced { slot: u8, price: i32 },
    PuddleMade { x: i32, y: i32 },
    LampBroken { id: u32 },
    Trapped { id: u32 },
    /// Босс вышел к окну.
    BossAppears { id: u32, x: i32, y: i32 },
    /// Босс пустил луч с этой стороны.
    BossBeam { id: u32, side: Side, x: i32, y: i32 },
    /// Карта отразила луч в босса: из точки карты в точку босса.
    Reflected { slot: u8, x: i32, y: i32, bx: i32, by: i32 },
    /// Фаза босса: 1 и 2 — на двух третях и на трети здоровья.
    BossPhase { phase: u8 },
    /// Работа загорелась (было 0).
    WorkBurning,
    /// Огонь погас совсем.
    WorkExtinguished,
    /// Уровень огня изменился.
    FireLevel { level: u8 },
    Won,
    Lost,
}

// ── Точки ───────────────────────────────────────────────────────────────

fn isqrt(n: i64) -> i64 {
    if n <= 0 {
        return 0;
    }
    let mut x = (n as f64).sqrt() as i64;
    // Поправка до точного целого корня: на любом процессоре один ответ.
    while x * x > n {
        x -= 1;
    }
    while (x + 1) * (x + 1) <= n {
        x += 1;
    }
    x
}

pub(crate) fn dist2(ax: i32, ay: i32, bx: i32, by: i32) -> i64 {
    let dx = (ax - bx) as i64;
    let dy = (ay - by) as i64;
    dx * dx + dy * dy
}

pub(crate) fn dist(ax: i32, ay: i32, bx: i32, by: i32) -> i32 {
    isqrt(dist2(ax, ay, bx, by)) as i32
}

/// Квадрат расстояния от точки P до отрезка AB.
fn segment_dist2(px: i32, py: i32, ax: i32, ay: i32, bx: i32, by: i32) -> i64 {
    let (abx, aby) = ((bx - ax) as i64, (by - ay) as i64);
    let (apx, apy) = ((px - ax) as i64, (py - ay) as i64);
    let len2 = abx * abx + aby * aby;
    if len2 == 0 {
        return dist2(px, py, ax, ay);
    }
    let t = (apx * abx + apy * aby).clamp(0, len2);
    let cx = ax as i64 + abx * t / len2;
    let cy = ay as i64 + aby * t / len2;
    let (dx, dy) = (px as i64 - cx, py as i64 - cy);
    dx * dx + dy * dy
}

/// Вектор длины `len` от (ax, ay) к (bx, by); нулевой, если точки совпали.
fn toward(ax: i32, ay: i32, bx: i32, by: i32, len: i32) -> (i32, i32) {
    let d = dist(ax, ay, bx, by);
    if d == 0 {
        return (0, 0);
    }
    (
        ((bx - ax) as i64 * len as i64 / d as i64) as i32,
        ((by - ay) as i64 * len as i64 / d as i64) as i32,
    )
}

fn clamp_room(room: Room, x: i32, y: i32) -> (i32, i32) {
    (x.clamp(EDGE, room.w() - EDGE), y.clamp(EDGE, room.h() - EDGE))
}

/// Карта не заходит на работу.
fn off_work(room: Room, x: i32, y: i32) -> (i32, i32) {
    let (cx, cy) = (room.cx(), room.cy());
    let min = WORK_RADIUS + FIGHTER_RADIUS;
    let d = dist(x, y, cx, cy);
    if d >= min {
        return (x, y);
    }
    if d == 0 {
        return (cx, if room.low { cy - min } else { cy + min });
    }
    let (dx, dy) = toward(cx, cy, x, y, min);
    (cx + dx, cy + dy)
}

/// Где карты стоят в начале волны: герой под работой, помощники по бокам.
pub fn home(room: Room, slot: u8) -> (i32, i32) {
    let (cx, cy) = (room.cx(), room.cy());
    match slot {
        // Работа внизу (хард): герой стоит над ней, места под ней нет.
        0 if room.low => (cx, cy - 1800),
        0 => (cx, cy + 1800),
        1 => (cx - 1700, cy),
        _ => (cx + 1700, cy),
    }
}

fn on_land(room: Room, lands: &[Land], x: i32, y: i32, kind: LandKind) -> Option<usize> {
    let (cx, cy) = ground::cell_of(room, x, y);
    lands.iter().position(|l| l.kind == kind && i32::from(l.cx) == cx && i32::from(l.cy) == cy)
}

// ── Числа карты ─────────────────────────────────────────────────────────

/// Пересчитать числа карты: показатели, уровень обороны, взятые улучшения,
/// награды и купленное. Здоровье, которое прибавилось, прибавляется и к
/// нынешнему; потерянное не возвращается.
pub fn refit(f: &mut Fighter, m: &Mods, quick: u8, b: &balance::Balance) {
    let n = card::numbers(b, &f.card.stats);
    let lvl = i32::from(f.card.level.clamp(1, level::LEVEL_MAX));
    let grow = |v: i32| v * (100 + b.heroes.level_growth * (lvl - 1)) / 100;
    let mut max_hp = grow(n.max_hp);
    let mut hit = grow(n.hit);
    let mut armor = n.armor;
    let mut radius = n.radius;
    let mut speed = n.speed;
    let mut cut = [100; 3];
    let mut power = [100; 3];
    let mut guard = b.heroes.still_armor + m.still_guard;
    let team = f.team;
    let ef = &b.effects;
    // Свойство расы: всегда включено, у каждой расы одно.
    match f.card.stats.race.as_str() {
        "people" => max_hp += ef.race_people_health,
        "gnomes" => armor += ef.race_gnomes_armor,
        "witches" => power = power.map(|v| v + ef.race_witches_power),
        "mages" => cut = cut.map(|v| v - ef.race_mages_cut),
        "undead" => guard += ef.race_undead_guard,
        "water" => speed += ef.race_water_speed,
        _ => {}
    }
    hit += m.all_hit;
    armor += m.all_armor;
    max_hp += m.all_health;
    radius += m.all_reach;
    speed += m.all_speed;
    if f.slot == 0 {
        speed += m.hero_speed;
        max_hp += m.hero_health;
    } else {
        radius += m.helper_reach;
        armor += m.helper_armor;
    }
    // Улучшения: общие дают числа сразу, остальные читает `act`.
    for &u in &f.ups {
        let g = &b.upgrades;
        match u {
            upgrades::Up::Hit => hit += g.gen_hit,
            // «Здоровье работы» и «Броня работы» меняют работу, а не карту: `work_up`.
            upgrades::Up::Reach => radius += g.gen_reach,
            upgrades::Up::Speed => speed += g.gen_speed,
            upgrades::Up::Stand => guard += g.gen_stand,
            // Ускорение способности: откат короче у той клавиши, где она стоит.
            upgrades::Up::HealQuick => quicker(&f.actions, &mut cut, Action::Heal, g.heal_quick_cut),
            upgrades::Up::ShotQuick => quicker(&f.actions, &mut cut, Action::Shot, g.shot_quick_cut),
            upgrades::Up::AreaQuick => quicker(&f.actions, &mut cut, Action::Area, g.area_quick_cut),
            upgrades::Up::DashQuick => quicker(&f.actions, &mut cut, Action::Dash, g.dash_quick_cut),
            upgrades::Up::SlowQuick => quicker(&f.actions, &mut cut, Action::Slow, g.slow_quick_cut),
            upgrades::Up::ShieldQuick => quicker(&f.actions, &mut cut, Action::Shield, g.shield_quick_cut),
            upgrades::Up::ThrowQuick => quicker(&f.actions, &mut cut, Action::Throw, g.throw_quick_cut),
            _ => {}
        }
    }
    // Бонусы за состав.
    max_hp = max_hp * (100 + team.health) / 100;
    hit = hit * (100 + team.hit) / 100;
    armor += team.armor;
    power = power.map(|v| v + team.power);
    cut = cut.map(|v| v - team.cut);
    let less = b.rewards.quick_cut * i32::from(quick.min(b.rewards.quick_max.clamp(0, 255) as u8))
        + b.items.quicker_percent * i32::from(m.quick_items);
    for c in &mut cut {
        *c = (*c - less).max(b.rewards.min_cut);
    }
    let grown = max_hp - f.max_hp;
    f.max_hp = max_hp.max(1);
    if !f.fallen {
        f.hp = (f.hp + grown.max(0)).clamp(1, f.max_hp);
    }
    f.hit = hit;
    f.armor = armor;
    f.radius = radius;
    f.speed = speed;
    f.period = n.period;
    f.spell_defence = n.spell_defence;
    f.actions = n.actions;
    f.cut = cut;
    f.power = power;
    f.guard = guard;
}

/// Сделать откат способности `action` короче на `by` процентов.
fn quicker(actions: &[Action; 3], cut: &mut [i32; 3], action: Action, by: i32) {
    for (k, a) in actions.iter().enumerate() {
        if *a == action {
            cut[k] -= by;
        }
    }
}

fn fighter(room: Room, slot: u8, card: Member, m: &Mods, quick: u8, b: &balance::Balance) -> Fighter {
    let (x, y) = home(room, slot);
    let mut f = Fighter {
        slot,
        x,
        y,
        hp: 0,
        max_hp: 0,
        hit: 0,
        radius: 0,
        period: 30,
        speed: 0,
        armor: 0,
        spell_defence: 0,
        actions: [Action::Dash, Action::Area, Action::Throw],
        ready: [0; 3],
        cooldown: 0,
        still: 0,
        shield: 0,
        shield_left: 0,
        fallen: false,
        vx: 0,
        vy: 0,
        kx: 0,
        ky: 0,
        card,
        points: 0,
        cut: [100; 3],
        power: [100; 3],
        guard: b.heroes.still_armor,
        retaken: false,
        team: team::Team::default(),
        ups: Vec::new(),
        menu: Vec::new(),
        banned: Vec::new(),
        weapons: Vec::new(),
        revive: 0,
    };
    refit(&mut f, m, quick, b);
    f
}

// ── Начало ──────────────────────────────────────────────────────────────

pub fn new_game(setup: &Setup) -> State {
    let mods = Mods::default();
    let mut room = Room::for_percent(setup.room_percent);
    if setup.hard {
        room = room.lowered();
    }
    let mut bal = setup.balance.clone().clamped().for_play(setup.hard);
    // Совместная партия: по карте на место; оружие включено так же, как в одиночной (у каждого места своё).
    let seats = if setup.seats >= 1 { (setup.seats as usize).min(coop::SEATS_MAX).min(setup.squad.len()) } else { 0 };
    let squad: Vec<Fighter> = setup
        .squad
        .iter()
        .take(if seats >= 1 { seats } else { 3 })
        .enumerate()
        .map(|(i, c)| {
            let mut c = c.clone();
            c.level = c.level.clamp(1, level::LEVEL_MAX);
            fighter(room, i as u8, c, &mods, 0, &bal)
        })
        .collect();
    let levels: u32 = squad.iter().map(|f| u32::from(f.card.level)).sum();
    let squad_level = (levels / squad.len().max(1) as u32).max(1) as u8;
    let mut plan = if setup.hard {
        // Хард играет по своему расписанию: волны автора рассчитаны на спокойный режим.
        waves::hard_plan(&bal.hard)
    } else {
        setup.waves.clone().filter(|w| !w.is_empty()).unwrap_or_else(waves::built_in)
    };
    if let Some(limit) = setup.wave_limit {
        plan.truncate(limit.max(1) as usize);
    } else if setup.endless {
        plan = waves::endless(&plan, bal.effects.endless_waves.clamp(1, 60) as usize, bal.effects.endless_count_step);
    }
    let mut work_health = setup.work.health;
    if seats >= 2 {
        work_health = work_health * if seats == 2 { bal.coop.work_pair } else { bal.coop.work_trio } / 100;
    }
    if let Some(c) = setup.condition {
        condition::apply(c, &mut bal, &mut plan, &mut work_health);
    }
    let extra_points = condition::extra_points(setup.condition, &bal);
    let players: Vec<coop::Econ> = if seats >= 1 {
        (0..seats).map(|_| coop::Econ { connected: true, extra_points, ..Default::default() }).collect()
    } else {
        Vec::new()
    };
    let max = work_health.max(1);
    let squad_len = squad.len();
    let mut s = State {
        tick: 0,
        room,
        trace: setup.trace,
        wave: 0,
        waves: plan.len() as u8,
        phase: Phase::Ready,
        work: Work { hp: max, max_hp: max, armor: setup.work.armor.max(0), material: setup.work.material, marks: 0, fire: 0, quench: 0 },
        squad,
        control: 0,
        pests: Vec::new(),
        drops: Vec::new(),
        weapon_drops: Vec::new(),
        weapon_loot: Vec::new(),
        fires: Vec::new(),
        mines: Vec::new(),
        weapon_pity: 0,
        weapon_seq: 0,
        weapon_tally: Vec::new(),
        shots: Vec::new(),
        spawns: Vec::new(),
        next_id: 1,
        seed: setup.seed,
        offer: Vec::new(),
        quick: 0,
        rewards: Vec::new(),
        plan,
        hard: setup.hard,
        squad_level,
        dust: 0,
        dust_earned: 0,
        mods,
        bought: Vec::new(),
        shop: Vec::new(),
        repairs: 0,
        retakes: 0,
        offer_seed: 0,
        more_used: 0,
        banned_rewards: Vec::new(),
        banned_items: Vec::new(),
        stats: stats::Tally::new(squad_len),
        bonuses: Vec::new(),
        endless: setup.endless,
        condition: setup.condition,
        extra_points: if seats >= 1 { 0 } else { extra_points },
        free_points: 0,
        work_base: max,
        lands: Vec::new(),
        land_picks: bal.lands.picks_start.clamp(0, 255) as u8,
        puddles: Vec::new(),
        work_shield: 0,
        unlocked_items: setup.unlocked_items.clone(),
        unlocked_lands: setup.unlocked_lands.clone(),
        unlocked_weapons: setup.unlocked_weapons.clone(),
        boss: None,
        boss_called: false,
        ratings: Vec::new(),
        stat_start_hp: 0,
        stat_falls: 0,
        stat_streak: 0,
        wave_event: None,
        xp: 0,
        xp_need: 0,
        boost_offer: Vec::new(),
        boost_queued: 0,
        boosts: Vec::new(),
        charge: 0,
        streak: 0,
        streak_tick: 0,
        boss_next: None,
        wave_end: 0,
        spawn_warn: if setup.hard { bal.hard.spawn_warn.max(0) as u32 } else { 0 },
        boss_every: if setup.hard { bal.hard.boss_every.clamp(1, 255) as u8 } else { 0 },
        boss_at: if setup.hard { bal.hard.boss_at.max(0) as u32 } else { 0 },
        players,
        seat: None,
        balance: std::sync::Arc::new(bal),
    };
    if setup.condition.is_some() {
        // Условие поменяло числа после того, как карты построены.
        refit_all(&mut s);
    }
    sync_team(&mut s);
    s
}

/// Расписание волны с учётом харда.
fn wave_groups(s: &State, wave: u8) -> Vec<waves::Group> {
    let groups = s.plan.get(wave as usize).cloned().unwrap_or_default();
    let groups = if s.hard { waves::harder(&groups, s.balance.hard.count_percent) } else { groups };
    // Совместная партия: на нескольких игроков вредителей больше.
    let more = coop::count_percent(s);
    if more == 100 { groups } else { waves::harder(&groups, more) }
}

/// Начать следующую волну. Павшие встают с половиной здоровья, стоявшие
/// сохраняют своё; все карты возвращаются на свои места; здоровье работы не
/// меняется. Пока награда не взята, волна не начинается.
pub fn begin_wave(mut s: State) -> (State, Vec<Event>) {
    if s.phase != Phase::Ready || !s.offer.is_empty() || s.players.iter().any(|e| !e.offer.is_empty()) {
        return (s, Vec::new());
    }
    for f in &mut s.squad {
        let (x, y) = home(s.room, f.slot);
        f.x = x;
        f.y = y;
        if f.fallen {
            f.fallen = false;
            f.hp = (f.max_hp * s.balance.heroes.revive_percent / 100).max(1);
        }
        f.ready = [0; 3];
        f.cooldown = 0;
        f.revive = 0;
        (f.vx, f.vy, f.kx, f.ky) = (0, 0, 0, 0);
        f.still = 0;
        f.shield = 0;
        f.shield_left = 0;
    }
    s.control = 0;
    s.tick = 0;
    end_boosts(&mut s);
    s.wave_end = if s.timed() { waves::hard_wave_len(&s.balance.hard, s.wave) } else { 0 };
    s.wave_event = plan_wave_event(&s);
    s.stat_start_hp = s.work.hp;
    s.stat_falls = 0;
    s.stat_streak = 0;
    s.xp = 0;
    s.boost_offer.clear();
    s.boost_queued = 0;
    s.streak = 0;
    s.streak_tick = 0;
    s.pests.clear();
    s.drops.clear();
    s.shots.clear();
    s.puddles.clear();
    s.shop.clear();
    for e in &mut s.players {
        e.shop.clear();
    }
    s.boss = None;
    s.boss_called = false;
    s.boss_next = boss::kind_in(&s, s.wave);
    s.work_shield = coop::room_mods(&s).work_shield;
    s.spawns = if s.timed() {
        hard_spawns(&s)
    } else {
        wave_groups(&s, s.wave)
            .iter()
            .flat_map(|g| (0..g.count as u32).map(move |i| Spawn::edge(g.at + i * waves::GAP, g.kind, g.side, g.speed)))
            .collect()
    };
    s.spawns.sort_by_key(|sp| sp.at);
    // Первое предложение — после трети опыта волны, а не после семи убийств:
    // в большой волне усиление выходит один-два раза, а не пять.
    let wave_xp = s.spawns.len() as u32 * u32::from(XP_PER_KILL);
    // Совместная партия без временных усилений: окно выбора остановило бы игру остальных мест.
    s.xp_need = if s.players.is_empty() { (wave_xp * XP_FIRST_SHARE / 100).clamp(u32::from(XP_FIRST), u32::from(u16::MAX)) as u16 } else { 0 };
    s.phase = Phase::Fighting;
    let wave = s.wave;
    (s, vec![Event::WaveBegun { wave }])
}

// ── Шаг ─────────────────────────────────────────────────────────────────

pub fn step(s: State, input: &Input) -> (State, Vec<Event>) {
    run_step(s, std::slice::from_ref(input))
}

/// Шаг совместной партии: ввод каждого места по порядку (недостающие — без нажатий).
/// У одиночной партии (`players` пуст) берётся только первый ввод, как у [`step`].
pub fn step_coop(s: State, inputs: &[Input]) -> (State, Vec<Event>) {
    run_step(s, inputs)
}

/// Один конвейер шага для обеих партий: от ввода зависит только стадия `play_input`.
fn run_step(mut s: State, inputs: &[Input]) -> (State, Vec<Event>) {
    let none = Input::default();
    let input = inputs.first().unwrap_or(&none);
    let mut ev = Vec::new();
    if s.phase != Phase::Fighting {
        return (s, ev);
    }
    s.tick += 1;
    s.work_shield = s.work_shield.saturating_sub(1);

    warn_spawns(&mut s, &mut ev);
    spawn_due(&mut s, &mut ev);
    wave_events(&mut s, &mut ev);
    boss::call(&mut s, &mut ev);
    boss::act(&mut s, &mut ev);
    drift(&mut s);
    if s.players.is_empty() {
        play_input(&mut s, input, &mut ev);
    } else {
        coop_input(&mut s, inputs, &mut ev);
    }
    fighters_strike(&mut s, &mut ev);
    move_shots(&mut s, &mut ev);
    weapons::zones(&mut s, &mut ev);
    pests_act(&mut s, &mut ev);
    ground_acts(&mut s, &mut ev);
    let (quencher, quench_input) = quencher(&s, inputs);
    s.control = quencher;
    boss::burn(&mut s, &quench_input, &mut ev);
    if !s.players.is_empty() {
        s.control = 0;
    }
    push_apart(&mut s);
    bury(&mut s, &mut ev);
    collect(&mut s, &mut ev);
    if !s.players.is_empty() {
        coop::revive(&mut s, &mut ev);
    }
    weapons::collect(&mut s, &mut ev);
    queens(&mut s);
    offer_boost(&mut s, &mut ev);
    settle(&mut s, &mut ev);
    stats::tally(&mut s, &ev);

    (s, ev)
}

/// Точка входа вредителя с этой стороны комнаты.
pub(crate) fn entry(room: Room, seed: &mut u64, side: Side, spread: i32) -> (i32, i32) {
    let off = rng::spread(seed, spread);
    match side {
        Side::Top => (room.cx() + off, EDGE),
        Side::Bottom => (room.cx() + off, room.h() - EDGE),
        Side::Left => (EDGE, room.cy() + off * 3 / 5),
        Side::Right => (room.w() - EDGE, room.cy() + off * 3 / 5),
    }
}

/// Здоровье вредителя в этой волне: с каждой волной крепче, сильный отряд и
/// хард прибавляют сверху.
pub(crate) fn scaled_hp(s: &State, kind: PestKind) -> i32 {
    let b = &s.balance;
    let beyond = if s.endless { i32::from(s.wave).saturating_sub(9).max(0) * b.effects.endless_hp_step } else { 0 };
    let growth = 100 + b.growth.wave * s.wave as i32 + b.growth.level * (i32::from(s.squad_level) - 1) + beyond;
    let mut hp = b.pest(kind).hp * growth / 100;
    // Оружие даёт игроку силу, поэтому с ним вредители крепче (число `weapons.enemyHp`).
    if b.weapons.on != 0 {
        hp = hp * (100 + b.weapons.enemy_hp) / 100;
    }
    let hp = if s.hard { hp * b.hard.hp_percent / 100 } else { hp };
    match coop::hp_percent(s) {
        100 => hp,
        more => hp * more / 100,
    }
}

fn spawn_due(s: &mut State, ev: &mut Vec<Event>) {
    while s.spawns.first().is_some_and(|sp| sp.at <= s.tick) {
        // Хард: на поле не больше `pestsMax`, остальные ждут, пока кого-то побьют.
        if s.timed() && live_pests(s) >= s.balance.hard.pests_max.max(1) as usize {
            break;
        }
        let sp = s.spawns.remove(0);
        let (x, y) = if sp.x == NO_SPOT {
            let (x, y) = entry(s.room, &mut s.seed, sp.side, s.balance.pests.entry_spread);
            // Хард: выход у края не ближе радиуса к работе (нижний край у неё под боком) — вместо него верхний.
            let near = i64::from(s.balance.hard.spawn_radius).pow(2);
            if s.timed() && i64::from(x - s.room.cx()).pow(2) + i64::from(y - s.room.cy()).pow(2) < near { (x, EDGE) } else { (x, y) }
        } else {
            (sp.x, sp.y)
        };
        let mut hp = scaled_hp(s, sp.kind);
        let mut speed = sp.speed;
        let variant = roll_variant(s, sp.kind);
        match variant {
            VARIANT_QUICK => {
                hp = (hp * VARIANT_QUICK_HP / 100).max(1);
                speed = (i32::from(speed) * VARIANT_QUICK_SPEED / 100) as u16;
            }
            VARIANT_BIG => {
                hp = hp * VARIANT_BIG_HP / 100;
                speed = (i32::from(speed) * VARIANT_BIG_SPEED / 100) as u16;
            }
            _ => {}
        }
        let id = s.next_id;
        s.next_id += 1;
        let target = choose_target(s, sp.kind, x, y);
        // У луча солнца точка пути — окно, из которого он светит: линия от
        // окна до работы и есть то, что перекрывает карта.
        let (wx, wy) = if sp.kind.is_beam() { (x, y) } else { target_point(s, target) };
        s.pests.push(Pest {
            id,
            kind: sp.kind,
            x,
            y,
            hp,
            max_hp: hp,
            cooldown: 0,
            target,
            slow_left: 0,
            deep: 0,
            wx,
            wy,
            blocked: 0,
            drip: s.balance.pests.drip_every.clamp(0, 65535) as u16,
            life: s.balance.pests.sunbeam_life.clamp(0, 65535) as u16,
            speed,
            variant,
            windup: 0,
            loot: 0,
            kx: 0,
            ky: 0,
        });
        ev.push(Event::Spawned { id, pest: sp.kind, side: sp.side });
    }
}

/// Вредителей на поле, которых считает предел `pestsMax`: без лучей и босса.
fn live_pests(s: &State) -> usize {
    s.pests.iter().filter(|p| p.hp > 0 && p.kind.targetable() && p.kind != PestKind::SunBoss).count()
}

/// Расписание волны харда: каждая группа выходит в своём месте комнаты не ближе
/// `spawnRadius` к работе, участники разбросаны вокруг места на `spawnSpread`.
/// Места берутся из зерна, выведенного из зерна партии и номера волны: ход
/// самой волны они не сдвигают.
fn hard_spawns(s: &State) -> Vec<Spawn> {
    let h = &s.balance.hard;
    let mut seed = s.seed ^ 0xA076_1D64_78BD_642F_u64.wrapping_mul(u64::from(s.wave) + 1);
    let (w, hgt) = (s.room.w(), s.room.h());
    let margin = EDGE + 400;
    let (wx, wy) = (s.room.cx(), s.room.cy());
    let min2 = i64::from(h.spawn_radius) * i64::from(h.spawn_radius);
    let mut out = Vec::new();
    // Первая группа выходит не раньше, чем успеет показаться подсветка места.
    let lead = h.spawn_warn.max(0) as u32;
    for g in wave_groups(s, s.wave) {
        // Место группы: несколько попыток, не ближе радиуса к работе; не вышло — самый дальний угол.
        let mut spot = (margin, margin);
        let mut best = -1i64;
        for _ in 0..24 {
            let x = margin + (rng::next(&mut seed) % (w - 2 * margin).max(1) as u64) as i32;
            let y = margin + (rng::next(&mut seed) % (hgt - 2 * margin).max(1) as u64) as i32;
            let d2 = i64::from(x - wx).pow(2) + i64::from(y - wy).pow(2);
            if d2 >= min2 {
                spot = (x, y);
                break;
            }
            if d2 > best {
                best = d2;
                spot = (x, y);
            }
        }
        // Луч солнца светит из окна: окно в стене, не посреди комнаты и не за работой.
        if g.kind.is_beam() {
            let (top, left, right) = (spot.1, spot.0, w - spot.0);
            spot = if top <= left && top <= right {
                (spot.0, EDGE)
            } else if left <= right {
                (EDGE, spot.1)
            } else {
                (w - EDGE, spot.1)
            };
        }
        for i in 0..u32::from(g.count) {
            let ox = rng::spread(&mut seed, h.spawn_spread);
            let oy = rng::spread(&mut seed, h.spawn_spread);
            out.push(Spawn {
                at: lead + g.at + i * waves::GAP,
                kind: g.kind,
                side: g.side,
                speed: g.speed,
                x: (spot.0 + ox).clamp(EDGE, w - EDGE),
                y: (spot.1 + oy).clamp(EDGE, hgt - EDGE),
                warn: i == 0,
            });
        }
    }
    out
}

/// Хард: за `spawnWarn` шагов до первого в группе сообщить место выхода.
fn warn_spawns(s: &mut State, ev: &mut Vec<Event>) {
    if !s.timed() {
        return;
    }
    let steps = s.balance.hard.spawn_warn.max(1) as u32;
    let due = s.tick + steps;
    for sp in s.spawns.iter().filter(|sp| sp.warn && sp.x != NO_SPOT) {
        // Группа, у которой подсветка уже пропущена (волна началась позже), не предупреждает.
        if sp.at == due {
            ev.push(Event::SpawnWarned { kind: sp.kind, x: sp.x, y: sp.y, steps });
        } else if sp.at > due {
            break;
        }
    }
}

/// Шустрая разновидность: доли обычного здоровья и скорости, проценты.
pub const VARIANT_QUICK: u8 = 1;
pub const VARIANT_QUICK_HP: i32 = 65;
pub const VARIANT_QUICK_SPEED: i32 = 135;
/// Крупная разновидность: крепче и медленнее, даёт больше пыли.
pub const VARIANT_BIG: u8 = 2;
pub const VARIANT_BIG_HP: i32 = 200;
pub const VARIANT_BIG_SPEED: i32 = 80;
/// Доли шустрых и крупных среди мышей и моли, проценты.
pub const VARIANT_QUICK_SHARE: u64 = 18;
pub const VARIANT_BIG_SHARE: u64 = 12;

/// Разновидность нового вредителя: бросок зерна партии; у остальных видов её нет.
fn roll_variant(s: &mut State, kind: PestKind) -> u8 {
    if !matches!(kind, PestKind::Mouse | PestKind::Moth) {
        return 0;
    }
    let r = rng::next(&mut s.seed) % 100;
    if r < VARIANT_QUICK_SHARE {
        VARIANT_QUICK
    } else if r < VARIANT_QUICK_SHARE + VARIANT_BIG_SHARE {
        VARIANT_BIG
    } else {
        0
    }
}

/// Шагов, за которые карта разгоняется до полной скорости и останавливается.
pub const ACCEL_STEPS: i32 = 3;
/// Шагов замаха вредителя перед ударом.
pub const WINDUP_STEPS: u16 = 6;
/// Серия убийств держится, пока между убийствами не больше этого числа шагов (2 с).
pub const STREAK_WINDOW: u32 = 60;
/// Каждое такое по счёту убийство серии даёт ещё одну пылинку.
pub const STREAK_BONUS_EVERY: u16 = 8;
/// Серия убийств для звезды за волну.
pub const RATING_STREAK: u16 = 8;
/// Шагов между предупреждением о событии волны и самим событием (3 с).
pub const EVENT_WARN: u32 = 90;
/// Сколько мышей в «Нашествии» и на сколько единиц «Сквозняк» сдвигает.
pub const SWARM_COUNT: u32 = 20;
pub const DRAFT_FORCE: i32 = 3000;
/// Матка выпускает моль раз в 5 с; молей на поле не больше шести.
pub const QUEEN_EVERY: u32 = 150;
pub const QUEEN_MOTHS_MAX: usize = 6;
/// Мыши ближе этого к вожаку бегут на 30 % быстрее.
pub const ALPHA_AURA: i32 = 2500;
/// Полный заряд особой способности.
pub const CHARGE_MAX: u16 = 100;
/// Опыт за вредителя, нужный для первого выбора усиления и прибавка к нему за каждый выбор.
pub const XP_PER_KILL: u16 = 10;
pub const XP_FIRST: u16 = 40;
/// Доля опыта волны (в процентах), после которой выходит первое предложение.
pub const XP_FIRST_SHARE: u32 = 15;
/// Каждое следующее предложение в волне требует на столько процентов больше опыта.
pub const XP_STEP_PERCENT: u16 = 25;
/// Максимум ждущих предложений усилений (кроме открытого).
pub const BOOST_QUEUE_MAX: u8 = 3;
/// Пыль за каждое усиление, которое не выбрали до конца волны.
pub const BOOST_LAPSE_DUST: i32 = 8;
/// Заряд за убитого вредителя и за босса.
pub const CHARGE_PER_KILL: u16 = 8;
pub const CHARGE_BOSS: u16 = 40;
/// Особая способность: радиус удара вокруг карты, урон в процентах от удара карты, отбрасывание.
pub const SPECIAL_RADIUS: i32 = 3200;
pub const SPECIAL_DAMAGE_PERCENT: i32 = 300;
pub const SPECIAL_KNOCK: i32 = 2400;
/// Сколько шагов пыль лежит на полу (10 с).
pub const DROP_LIFE: u16 = 300;
/// Пыль подбирается, когда карта ближе этого.
pub const PICKUP_REACH: i32 = 1100;
/// Ближе этого пыль сама тянется к карте.
pub const MAGNET_REACH: i32 = 3600;
pub const MAGNET_SPEED: i32 = 260;
/// Больше пыли на полу не бывает: лишняя подбирается сразу.
pub const DROPS_MAX: usize = 40;

fn approach(v: i32, to: i32, by: i32) -> i32 {
    if v < to { (v + by).min(to) } else { (v - by).max(to) }
}

/// Отбрасывание идёт несколькими шагами: скорость каждый шаг падает на треть.
fn drift(s: &mut State) {
    for f in s.squad.iter_mut().filter(|f| f.kx != 0 || f.ky != 0) {
        let (x, y) = clamp_room(s.room, f.x + f.kx, f.y + f.ky);
        (f.x, f.y) = off_work(s.room, x, y);
        f.kx = f.kx * 2 / 3;
        f.ky = f.ky * 2 / 3;
    }
    for p in s.pests.iter_mut().filter(|p| p.kx != 0 || p.ky != 0) {
        let (x, y) = clamp_room(s.room, p.x + p.kx, p.y + p.ky);
        (p.x, p.y) = off_work(s.room, x, y);
        p.kx = p.kx * 2 / 3;
        p.ky = p.ky * 2 / 3;
    }
}

fn play_input(s: &mut State, input: &Input, ev: &mut Vec<Event>) {
    if input.pressed & PRESS_SWITCH != 0
        && let Some(next) = next_alive(s, s.control)
            && next != s.control {
                s.control = next;
                ev.push(Event::Switched { slot: next });
            }
    let c = s.control as usize;
    move_squad(s, |i| if i == c { input.held } else { 0 });
    play_actions(s, input, ev);
}

/// Ввод совместной партии: карты всех мест движутся по своим клавишам, затем
/// каждое место по порядку жмёт свои способности (`s.control` — место, чей ввод).
fn coop_input(s: &mut State, inputs: &[Input], ev: &mut Vec<Event>) {
    // Место без связи: карту ведёт помощник-ИИ (стоит и бьёт сам, как помощник одиночной партии).
    let inputs: Vec<Input> = (0..s.squad.len())
        .map(|k| if s.players.get(k).is_some_and(|e| !e.connected) { coop::ai_input(s, k) } else { inputs.get(k).copied().unwrap_or_default() })
        .collect();
    let held: Vec<u8> = inputs.iter().map(|x| x.held).collect();
    move_squad(s, |i| held[i]);
    for k in 0..s.squad.len() {
        let input = inputs[k];
        s.control = k as u8;
        play_actions(s, &input, ev);
    }
    s.control = 0;
}

/// Какое место гасит огонь работы: первое, чья карта у работы с прицелом на ней;
/// нет такого — первое. В одиночной партии — управляемая карта и её ввод.
fn quencher(s: &State, inputs: &[Input]) -> (u8, Input) {
    let first = inputs.first().copied().unwrap_or_default();
    if s.players.is_empty() {
        return (s.control, first);
    }
    let bb = &s.balance.boss;
    for (k, f) in s.squad.iter().enumerate() {
        let input = inputs.get(k).copied().unwrap_or_default();
        let (ax, ay) = clamp_room(s.room, input.aim_x, input.aim_y);
        let at_work = !f.fallen && dist(f.x, f.y, s.room.cx(), s.room.cy()) <= WORK_RADIUS + FIGHTER_RADIUS + bb.quench_reach;
        if at_work && dist(ax, ay, s.room.cx(), s.room.cy()) <= WORK_RADIUS + bb.quench_aim {
            return (k as u8, input);
        }
    }
    (0, first)
}

/// Движение карт: `held(i)` — зажатые клавиши карты `i`.
fn move_squad(s: &mut State, held: impl Fn(usize) -> u8) {
    for (i, f) in s.squad.iter_mut().enumerate() {
        if f.fallen {
            (f.vx, f.vy) = (0, 0);
            continue;
        }
        let mut dx = 0;
        let mut dy = 0;
        let held = held(i);
        {
            if held & HELD_UP != 0 {
                dy -= 1;
            }
            if held & HELD_DOWN != 0 {
                dy += 1;
            }
            if held & HELD_LEFT != 0 {
                dx -= 1;
            }
            if held & HELD_RIGHT != 0 {
                dx += 1;
            }
        }
        let (mut tx, mut ty) = (0, 0);
        if dx == 0 && dy == 0 {
            f.still = f.still.saturating_add(1);
        } else {
            f.still = 0;
            // По диагонали не быстрее, чем по прямой: 707/1000 ≈ 1/√2.
            let v = if dx != 0 && dy != 0 { f.speed * 707 / 1000 } else { f.speed };
            (tx, ty) = (dx * v, dy * v);
        }
        // Скорость растёт и гаснет за `ACCEL_STEPS` шагов, а не сразу.
        let by = (f.speed / ACCEL_STEPS).max(1);
        f.vx = approach(f.vx, tx, by);
        f.vy = approach(f.vy, ty, by);
        if f.vx != 0 || f.vy != 0 {
            let (x, y) = clamp_room(s.room, f.x + f.vx, f.y + f.vy);
            (f.x, f.y) = off_work(s.room, x, y);
        }
    }
}

/// Нажатия управляемой карты `s.control`: особая способность, усиление, способности 1–3, оружие.
fn play_actions(s: &mut State, input: &Input, ev: &mut Vec<Event>) {
    let c = s.control as usize;
    weapons::drop_pressed(s, input, ev);
    if input.pressed & PRESS_SPECIAL != 0 {
        special(s, c, ev);
    }
    for (i, bit) in PRESS_BOOST.into_iter().enumerate() {
        if input.pressed & bit != 0 && !s.boost_offer.is_empty() {
            take_boost(s, i, ev);
            break;
        }
    }
    let (ax, ay) = clamp_room(s.room, input.aim_x, input.aim_y);
    let pressed = if input.auto { input.pressed | auto_presses(s, ax, ay) } else { input.pressed };
    let presses = [PRESS_ACT1, PRESS_ACT2, PRESS_ACT3];
    for (k, bit) in presses.into_iter().enumerate() {
        if pressed & bit == 0 {
            continue;
        }
        let Some(f) = s.squad.get(c) else { continue };
        if f.fallen || f.ready[k] > 0 {
            continue;
        }
        let action = f.actions[k];
        act(s, c, k, ax, ay, ev);
        let cut = s.squad[c].cut[k].clamp(20, 200) as u32;
        let base = if action == Action::Shot && !s.squad[c].card.shot.is_empty() {
            shooter_abilities(s, c).cooldown_shot.clamp(0, i32::from(u16::MAX)) as u16
        } else {
            s.balance.cooldown(action)
        };
        s.squad[c].ready[k] = (u32::from(base) * cut / 100) as u16;
    }
    weapons::fire(s, ax, ay, ev);
}

/// Набрали опыт — предложить три усиления. Выбор не тратит зерно партии: он
/// берёт своё из зерна, номера волны и числа прежних выборов, чтобы ход
/// вредителей не менялся от того, брал ли игрок что-то.
fn offer_boost(s: &mut State, ev: &mut Vec<Event>) {
    if s.xp_need == 0 || s.xp < s.xp_need || s.phase != Phase::Fighting {
        return;
    }
    // Открытое предложение уже ждёт игрока: новое встаёт в очередь, но не больше предела.
    if !s.boost_offer.is_empty() && s.boost_queued >= BOOST_QUEUE_MAX {
        return;
    }
    s.xp -= s.xp_need;
    let step = (u32::from(s.xp_need) * u32::from(XP_STEP_PERCENT) / 100).max(u32::from(XP_PER_KILL));
    if s.boost_offer.is_empty() {
        make_offer(s, ev);
    } else {
        s.boost_queued += 1;
    }
    s.xp_need = (u32::from(s.xp_need) + step).min(u32::from(u16::MAX)) as u16;
}

/// Три разных усиления на выбор: из зерна, номера волны, порога опыта и длины очереди.
fn make_offer(s: &mut State, ev: &mut Vec<Event>) {
    let mut seed = s.seed ^ (u64::from(s.wave) << 40) ^ (u64::from(s.xp_need) << 20) ^ (u64::from(s.boost_queued) << 8) ^ 0xB005_7ED5;
    let mut pool: Vec<Boost> = Boost::ALL.to_vec();
    let mut options = Vec::new();
    for _ in 0..3 {
        let i = (rng::next(&mut seed) % pool.len() as u64) as usize;
        options.push(pool.remove(i));
    }
    s.boost_offer = options.clone();
    ev.push(Event::BoostOffered { options });
}

fn take_boost(s: &mut State, index: usize, ev: &mut Vec<Event>) {
    let Some(&boost) = s.boost_offer.get(index) else { return };
    s.boost_offer.clear();
    if s.boost_queued > 0 {
        s.boost_queued -= 1;
        make_offer(s, ev);
    }
    change_boost(s, boost, 1, ev);
    if boost.lasts() {
        s.boosts.push(boost);
    }
    ev.push(Event::BoostTaken { boost });
}

/// Применить усиление (`sign` 1) или снять его (`sign` -1).
fn change_boost(s: &mut State, boost: Boost, sign: i32, ev: &mut Vec<Event>) {
    let r = s.balance.rewards.clone();
    match boost {
        Boost::Damage => s.mods.all_hit += sign * r.damage,
        Boost::Armor => s.mods.all_armor += sign * r.armor,
        Boost::Speed => s.mods.all_speed += sign * r.speed,
        Boost::Reach => s.mods.all_reach += sign * r.reach,
        Boost::Quicker => s.mods.quick_items = (i32::from(s.mods.quick_items) + sign).clamp(0, 255) as u8,
        Boost::Greed => s.mods.dust_per_kill += sign,
        Boost::Mending if sign > 0 => {
            let trace = s.trace;
            for f in s.squad.iter_mut().filter(|f| !f.fallen) {
                let (want, before) = (f.max_hp * 4 / 10, f.hp);
                f.hp = (f.hp + want).min(f.max_hp);
                if trace {
                    ev.push(Event::Calc(Calc {
                        kind: CalcKind::Heal,
                        src: None,
                        by: Who::Fighter(f.slot),
                        to: Who::Fighter(f.slot),
                        base: want,
                        steps: vec![Step::new("mending", 40, want, want), Step::new("cap", f.max_hp - before, want, f.hp - before)],
                        dealt: f.hp - before,
                        hp_before: before,
                        hp_after: f.hp,
                    }));
                }
            }
        }
        Boost::Charge if sign > 0 => s.charge = (s.charge + CHARGE_MAX / 2).min(CHARGE_MAX),
        _ => {}
    }
    if boost.lasts() {
        refit_all(s);
    }
}

/// Конец волны: усиления на волну снимаются.
fn end_boosts(s: &mut State) {
    for b in std::mem::take(&mut s.boosts) {
        change_boost(s, b, -1, &mut Vec::new());
    }
}

/// Особая способность: когда заряд полон, карта под управлением бьёт всех
/// вредителей вокруг себя утроенным ударом и отбрасывает их. Заряд обнуляется.
fn special(s: &mut State, c: usize, ev: &mut Vec<Event>) {
    if s.charge < CHARGE_MAX {
        return;
    }
    let Some(f) = s.squad.get(c).filter(|f| !f.fallen) else { return };
    let (x, y, slot) = (f.x, f.y, f.slot);
    let damage = f.hit * SPECIAL_DAMAGE_PERCENT / 100;
    s.charge = 0;
    ev.push(Event::Special { slot, x, y, radius: SPECIAL_RADIUS });
    let m = coop::owner_mods(&s.mods, &s.players, s.seat, c).clone();
    let bal = s.balance.clone();
    let trace = s.trace;
    let r2 = i64::from(SPECIAL_RADIUS) * i64::from(SPECIAL_RADIUS);
    for p in s.pests.iter_mut().filter(|p| p.hp > 0 && p.kind.targetable() && dist2(p.x, p.y, x, y) <= r2) {
        hurt_pest(p, &m, &bal, Who::Fighter(slot), damage, true, Src::Special, trace, ev);
    }
    knock_back(s, x, y, SPECIAL_RADIUS, SPECIAL_KNOCK);
}

/// Какие способности карты под управлением сработали бы сами: у точки мыши
/// есть вредитель, и способность до него достаёт. Лечение — когда рядом
/// карта ранена больше чем на 40 %. Луч солнца способностям не цель.
pub fn auto_presses(s: &State, ax: i32, ay: i32) -> u8 {
    let Some(f) = s.squad.get(s.control as usize).filter(|f| !f.fallen) else { return 0 };
    const NEAR_AIM: i64 = 1200;
    let at_aim = |r: i64| {
        s.pests.iter().filter(move |p| p.hp > 0 && p.kind.targetable() && dist2(p.x, p.y, ax, ay) <= r * r)
    };
    let aimed = at_aim(NEAR_AIM).count();
    let to_aim = dist(f.x, f.y, ax, ay);
    // Выстрел достаёт на «скорость × срок», минус широкое попадание у цели (полтора
    // радиуса, как в `move_shots`). При общих числах это ровно 9000, как было раньше;
    // у сборки и с улучшением «Дальний выстрел» — свои числа карты, а не общая цифра.
    let shot_reach = {
        let ab = shooter_abilities(s, s.control as usize);
        let rank = i32::from(upgrades::rank_of(&f.ups, upgrades::Up::ShotRange));
        let life = i64::from(ab.shot_life) * i64::from(100 + rank * s.balance.upgrades.shot_range_percent) / 100;
        (i64::from(ab.shot_speed) * life - i64::from(ab.shot_hit_radius) * 3 / 2).max(0)
    };
    // Бросок долетает на «шаги × скорость»; «Бросок дальше» прибавляет шаги (при общих числах 9000).
    let throw_reach = {
        let ab = shooter_abilities(s, s.control as usize);
        let rank = i32::from(upgrades::rank_of(&f.ups, upgrades::Up::ThrowFar));
        let far = i64::from(ab.throw_max_steps.max(1)) * i64::from(100 + rank * s.balance.upgrades.throw_far_percent) / 100;
        far * i64::from(ab.throw_step.max(1))
    };
    let close = |r: i32| {
        at_aim(NEAR_AIM).any(|p| dist2(p.x, p.y, f.x, f.y) <= (r as i64) * (r as i64))
    };
    let mut bits = 0;
    for (k, &action) in f.actions.iter().enumerate() {
        if f.ready[k] > 0 {
            continue;
        }
        let fire = match action {
            Action::Shot => aimed > 0 && i64::from(to_aim) <= shot_reach,
            Action::Throw => aimed > 0 && i64::from(to_aim) <= throw_reach,
            Action::Dash => aimed > 0 && to_aim <= 3400,
            Action::Area => close(s.balance.abilities.area_radius + coop::owner_mods(&s.mods, &s.players, s.seat, s.control as usize).area_extra),
            Action::Shield => close(s.balance.abilities.shield_radius - 500),
            Action::Slow => {
                at_aim(i64::from(s.balance.abilities.slow_radius)).count() >= 2 || at_aim(NEAR_AIM).any(|p| p.kind == PestKind::Cat)
            }
            Action::Heal => s
                .squad
                .iter()
                .any(|o| !o.fallen && o.hp * 10 <= o.max_hp * 6 && dist(o.x, o.y, f.x, f.y) <= s.balance.abilities.heal_radius),
        };
        if fire {
            bits |= [PRESS_ACT1, PRESS_ACT2, PRESS_ACT3][k];
        }
    }
    bits
}

/// Числа способностей карты: общие из баланса, поверх них — её сборка выстрела.
pub(crate) fn shooter_abilities(s: &State, slot: usize) -> balance::AbilitiesBalance {
    let mut ab = s.balance.abilities.clone();
    if let Some(f) = s.squad.get(slot) {
        if !f.card.shot.is_empty() {
            shot_build::apply(&mut ab, &f.card.shot);
        }
    }
    ab
}

fn next_alive(s: &State, from: u8) -> Option<u8> {
    let n = s.squad.len() as u8;
    (1..=n).map(|d| (from + d) % n).find(|&i| !s.squad[i as usize].fallen)
}

fn act(s: &mut State, c: usize, k: usize, ax: i32, ay: i32, ev: &mut Vec<Event>) {
    let f = &s.squad[c];
    let (fx, fy, action) = (f.x, f.y, f.actions[k]);
    let power = f.power[k];
    let hit = f.hit * power / 100;
    let slot = c as u8;
    let m = coop::owner_mods(&s.mods, &s.players, s.seat, c).clone();
    let bal = s.balance.clone();
    let ab_own = shooter_abilities(s, c);
    let ab = &ab_own;
    // Улучшения: ранг каждого и числа за ранг.
    let ups = s.squad[c].ups.clone();
    let rk = |u: upgrades::Up| i32::from(upgrades::rank_of(&ups, u));
    let g = &bal.upgrades;
    use upgrades::Up;
    let more = |v: i32, pct: i32| v * (100 + pct) / 100;
    ev.push(Event::Acted { slot, action, x: ax, y: ay });
    match action {
        Action::Shot => {
            let (vx, vy) = toward(fx, fy, ax, ay, ab.shot_speed);
            let (vx, vy) = if vx == 0 && vy == 0 { (0, -ab.shot_speed) } else { (vx, vy) };
            let id = s.next_id;
            s.next_id += 1;
            let fx_pierce = (rk(Up::ShotPierce) * g.shot_pierce).clamp(0, 255) as u8;
            let mut damage = hit * ab.shot_damage / 100;
            damage = more(damage, rk(Up::ShotStrong) * g.shot_strong_percent);
            // «Дальний выстрел» летит дальше и бьёт сильнее (половина прибавки к дальности).
            damage = more(damage, rk(Up::ShotRange) * g.shot_range_percent / 2);
            let left = more(ab.shot_life, rk(Up::ShotRange) * g.shot_range_percent).clamp(1, 65535) as u16;
            // Сочетание «Замедляющий выстрел»: задетый замедляется.
            let slow = if rk(Up::SlowingShot) > 0 { (g.slowing_shot_steps * rk(Up::SlowingShot)).clamp(0, 65535) as u16 } else { 0 };
            let slow = slow.max(ab.shot_slow_steps.clamp(0, 65535) as u16);
            // Помощь прицела: вредитель, ближе всех к курсору, получает более широкое попадание.
            let assist = s
                .pests
                .iter()
                .filter(|p| p.hp > 0 && p.kind.targetable() && dist2(p.x, p.y, ax, ay) <= 1200 * 1200)
                .min_by_key(|p| dist2(p.x, p.y, ax, ay))
                .map_or(0, |p| p.id);
            s.shots.push(Shot {
                id,
                slot,
                x: fx,
                y: fy,
                vx,
                vy,
                left,
                damage,
                area: 0,
                pierce: m.pierce.saturating_add(fx_pierce).saturating_add(ab.shot_pierce.clamp(0, 255) as u8),
                last: 0,
                last2: 0,
                slow,
                assist,
                bounces: ab.shot_bounces.clamp(0, 255) as u8,
                frag: false,
                back: false,
                span: left,
                weapon: 0,
            });
            // «Залп»: по одному добавочному выстрелу за ранг, по очереди в обе стороны от прицела.
            for n in 1..=(rk(Up::ShotVolley) + ab.shot_volley) {
                let tilt = g.shot_volley_spread * ((n + 1) / 2) * if n % 2 == 1 { 1 } else { -1 };
                let id = s.next_id;
                s.next_id += 1;
                s.shots.push(Shot {
                    id,
                    slot,
                    x: fx,
                    y: fy,
                    vx: vx - vy * tilt / 100,
                    vy: vy + vx * tilt / 100,
                    left,
                    damage: damage * g.shot_volley_percent / 100,
                    area: 0,
                    pierce: 0,
                    last: 0,
                    last2: 0,
                    slow,
                    assist,
                    bounces: ab.shot_bounces.clamp(0, 255) as u8,
                    frag: false,
                    back: false,
                    span: left,
                    weapon: 0,
                });
            }
        }
        Action::Throw => {
            let d = dist(fx, fy, ax, ay).max(1);
            let far = more(ab.throw_max_steps.max(1), rk(Up::ThrowFar) * g.throw_far_percent);
            // Дольше `far` шагов бросок не летит: если цель дальше, он падает на предельной
            // дальности. Раньше скорость подгонялась под цель, и «Бросок дальше» ничего не менял.
            let d = d.min(far * ab.throw_step.max(1));
            let left = (d / ab.throw_step.max(1)).clamp(1, far) as u16;
            let (vx, vy) = toward(fx, fy, ax, ay, d / left as i32);
            let id = s.next_id;
            s.next_id += 1;
            let area = more(ab.throw_radius + m.area_extra, rk(Up::ThrowWide) * g.throw_wide_percent);
            let damage = more(hit * ab.throw_damage / 100, rk(Up::ThrowStrong) * g.throw_strong_percent);
            s.shots.push(Shot {
                id,
                slot,
                x: fx,
                y: fy,
                vx,
                vy,
                left,
                damage,
                area,
                pierce: 0,
                last: 0,
                last2: 0,
                slow: (rk(Up::ThrowSlow) * g.throw_slow_steps).clamp(0, 65535) as u16,
                assist: 0,
                bounces: 0,
                frag: false,
                back: false,
                span: 0,
                weapon: 0,
            });
        }
        Action::Area => {
            let mut r = ab.area_radius + m.area_extra;
            r = more(r, rk(Up::AreaWide) * g.area_wide_percent);
            // «Удар издалека»: центр сдвигается к мыши, не дальше предела.
            let shift = dist(fx, fy, ax, ay).min(g.area_far * rk(Up::AreaFar));
            let (sx, sy) = toward(fx, fy, ax, ay, shift);
            let (cx, cy) = clamp_room(s.room, fx + sx, fy + sy);
            let damage = more(hit * ab.area_damage / 100, rk(Up::AreaStrong) * g.area_strong_percent);
            area_damage(s, Who::Fighter(slot), cx, cy, r, damage, Src::Ability, ev);
            if rk(Up::AreaKnock) > 0 {
                knock_back(s, cx, cy, r, g.area_knock * rk(Up::AreaKnock));
            }
            if rk(Up::AreaPull) > 0 {
                pull_in(s, cx, cy, r, g.area_pull * rk(Up::AreaPull));
            }
            if rk(Up::StickyWave) > 0 {
                let steps = (g.sticky_wave_steps * rk(Up::StickyWave)).clamp(0, 65535) as u16;
                let r2 = (r as i64) * (r as i64);
                for p in s.pests.iter_mut().filter(|p| p.kind.targetable() && dist2(p.x, p.y, cx, cy) <= r2) {
                    p.slow_left = p.slow_left.max(steps);
                }
            }
        }
        Action::Dash => {
            let max = more(ab.dash_length, rk(Up::DashLong) * g.dash_long_percent);
            // «Рывок длиннее» ещё и бьёт сильнее (половина прибавки к длине).
            let hit = more(hit, rk(Up::DashLong) * g.dash_long_percent / 2);
            let hit = more(hit, rk(Up::DashStrong) * g.dash_strong_percent);
            let dash_r = more(ab.dash_radius, rk(Up::DashWide) * g.dash_wide_percent);
            let len = dist(fx, fy, ax, ay).min(max);
            let (dx, dy) = toward(fx, fy, ax, ay, len);
            let (x, y) = clamp_room(s.room, fx + dx, fy + dy);
            let (x, y) = off_work(s.room, x, y);
            s.squad[c].x = x;
            s.squad[c].y = y;
            area_damage(s, Who::Fighter(slot), x, y, dash_r, hit * ab.dash_damage / 100, Src::Ability, ev);
            if rk(Up::DashTwice) > 0 {
                let part = hit * ab.dash_damage / 100 * (g.dash_twice_percent * rk(Up::DashTwice)).min(300) / 100;
                area_damage(s, Who::Fighter(slot), fx, fy, dash_r, part, Src::Ability, ev);
            }
            if rk(Up::DashSweep) > 0 {
                // «Рывок бьёт по пути»: три удара между началом и концом.
                let part = hit * ab.dash_damage / 100 * rk(Up::DashSweep) * g.dash_sweep_percent / 100;
                for t in 1..=3 {
                    area_damage(s, Who::Fighter(slot), fx + (x - fx) * t / 4, fy + (y - fy) * t / 4, dash_r, part, Src::Ability, ev);
                }
            }
            if rk(Up::DashShield) > 0 {
                // «Рывок со щитом»: карты у места приземления получают часть щита.
                let steps = (ab.shield_steps / 2).clamp(0, 65535) as u16;
                for f in s.squad.iter_mut().filter(|f| !f.fallen && dist(f.x, f.y, x, y) <= ab.shield_radius / 2) {
                    let amount = f.max_hp / ab.shield_divisor.max(1) * rk(Up::DashShield) * g.dash_shield_percent / 100;
                    f.shield = f.shield.max(amount);
                    f.shield_left = f.shield_left.max(steps);
                }
            }
            if rk(Up::DashHeals) > 0 {
                // «Рывок лечит»: карты у начала, конца и середины пути.
                let mid = ((fx + x) / 2, (fy + y) / 2);
                for f in s.squad.iter_mut().filter(|f| {
                    !f.fallen && [(fx, fy), mid, (x, y)].iter().any(|&(px, py)| dist(f.x, f.y, px, py) <= dash_r * 2)
                }) {
                    let want = f.max_hp / ab.heal_divisor.max(1) * rk(Up::DashHeals) * g.dash_heals_percent / 100;
                    let amount = want.min(f.max_hp - f.hp);
                    if amount > 0 {
                        if s.trace {
                            ev.push(Event::Calc(Calc { kind: CalcKind::Heal, src: None, by: Who::Fighter(slot), to: Who::Fighter(f.slot), base: want, steps: vec![Step::new("cap", f.max_hp - f.hp, want, amount)], dealt: amount, hp_before: f.hp, hp_after: f.hp + amount }));
                        }
                        f.hp += amount;
                        ev.push(Event::Healed { slot: f.slot, amount });
                    }
                }
            }
            if rk(Up::StickyTrail) > 0 {
                let steps = (g.sticky_trail_steps * rk(Up::StickyTrail)).clamp(0, 65535) as u16;
                let r2 = (dash_r as i64) * (dash_r as i64);
                for p in s.pests.iter_mut().filter(|p| {
                    p.kind.targetable() && (dist2(p.x, p.y, fx, fy) <= r2 || dist2(p.x, p.y, x, y) <= r2)
                }) {
                    p.slow_left = p.slow_left.max(steps);
                }
            }
        }
        Action::Shield => {
            let shield_rank = rk(Up::ShieldStrong);
            let radius = more(ab.shield_radius, rk(Up::ShieldWide) * g.shield_wide_percent);
            for f in s.squad.iter_mut().filter(|f| !f.fallen && dist(f.x, f.y, fx, fy) <= radius) {
                let amount = more(f.max_hp / ab.shield_divisor.max(1) * power / 100, shield_rank * g.shield_strong_percent);
                let steps = ab.shield_steps.clamp(0, 65535) as u16 + m.shield_extra;
                let steps = more(i32::from(steps), rk(Up::ShieldLong) * g.shield_long_percent).clamp(0, 65535) as u16;
                f.shield = amount;
                f.shield_left = steps;
            }
            if rk(Up::ShieldKnock) > 0 {
                knock_back(s, fx, fy, ab.area_radius, g.shield_knock * rk(Up::ShieldKnock));
            }
        }
        Action::Heal => {
            let radius = more(ab.heal_radius, rk(Up::HealWide) * g.heal_wide_percent);
            let mut total = 0;
            for f in s.squad.iter_mut().filter(|f| !f.fallen && dist(f.x, f.y, fx, fy) <= radius) {
                let mut want = f.max_hp / ab.heal_divisor.max(1) * power / 100 * (100 + m.heal_percent) / 100;
                want = more(want, rk(Up::HealStrong) * g.heal_strong_percent);
                if f.hp * 2 < f.max_hp {
                    want = more(want, rk(Up::HealLow) * g.heal_low_percent);
                }
                let amount = want.min(f.max_hp - f.hp);
                if amount > 0 {
                    if s.trace {
                        ev.push(Event::Calc(Calc { kind: CalcKind::Heal, src: None, by: Who::Fighter(slot), to: Who::Fighter(f.slot), base: want, steps: vec![Step::new("cap", f.max_hp - f.hp, want, amount)], dealt: amount, hp_before: f.hp, hp_after: f.hp + amount }));
                    }
                    f.hp += amount;
                    total += amount;
                    ev.push(Event::Healed { slot: f.slot, amount });
                }
            }
            if rk(Up::HealWork) > 0 && total > 0 {
                let gain = (total * rk(Up::HealWork) * g.heal_work_percent / 100).min(s.work.max_hp - s.work.hp).max(0);
                if s.trace && gain > 0 {
                    ev.push(Event::Calc(Calc { kind: CalcKind::Heal, src: None, by: Who::Fighter(slot), to: Who::Work, base: total, steps: vec![Step::new("healWork", rk(Up::HealWork), total, gain)], dealt: gain, hp_before: s.work.hp, hp_after: s.work.hp + gain }));
                }
                s.work.hp += gain;
            }
        }
        Action::Slow => {
            let steps = (ab.slow_steps * power / 100) as u16 + m.slow_extra;
            let steps = more(i32::from(steps), rk(Up::SlowLong) * g.slow_long_percent).clamp(0, 65535) as u16;
            let radius = more(ab.slow_radius, rk(Up::SlowWide) * g.slow_wide_percent);
            let deep = rk(Up::SlowDeep).clamp(0, 255) as u8;
            for p in s.pests.iter_mut().filter(|p| p.kind.targetable() && dist(p.x, p.y, ax, ay) <= radius) {
                p.slow_left = steps;
                p.deep = deep;
            }
            if rk(Up::SlowHit) > 0 {
                area_damage(s, Who::Fighter(slot), ax, ay, radius, hit * rk(Up::SlowHit) * g.slow_hit_percent / 100, Src::Ability, ev);
            }
        }
    }
}

/// Отбросить вредителей вокруг точки: летающие и босс остаются.
fn knock_back(s: &mut State, x: i32, y: i32, r: i32, by: i32) {
    let r2 = (r as i64) * (r as i64);
    for p in s.pests.iter_mut().filter(|p| {
        p.hp > 0 && p.kind.targetable() && !p.kind.flies() && p.kind != PestKind::SunBoss && dist2(p.x, p.y, x, y) <= r2
    }) {
        // Путь с затуханием на треть за шаг равен силе отбрасывания: 1/3 + 2/9 + … = 1.
        let (dx, dy) = toward(x, y, p.x, p.y, by);
        p.kx += dx / 3;
        p.ky += dy / 3;
    }
}

/// Притянуть вредителей вокруг точки к ней: не дальше самой точки; летающие и босс остаются.
fn pull_in(s: &mut State, x: i32, y: i32, r: i32, by: i32) {
    let r2 = (r as i64) * (r as i64);
    for p in s.pests.iter_mut().filter(|p| {
        p.hp > 0 && p.kind.targetable() && !p.kind.flies() && p.kind != PestKind::SunBoss && dist2(p.x, p.y, x, y) <= r2
    }) {
        let d = dist(p.x, p.y, x, y);
        let (dx, dy) = toward(p.x, p.y, x, y, by.min(d));
        let (nx, ny) = clamp_room(s.room, p.x + dx, p.y + dy);
        (p.x, p.y) = off_work(s.room, nx, ny);
    }
}

/// Прибавка урона по виду вредителя от купленного.
fn versus(m: &Mods, kind: PestKind) -> i32 {
    match kind {
        PestKind::Moth | PestKind::Queen => m.vs_moth,
        PestKind::Thief | PestKind::Alpha => m.vs_mouse,
        PestKind::Mouse => m.vs_mouse,
        PestKind::Damp => m.vs_damp,
        _ => 0,
    }
}

#[allow(clippy::too_many_arguments)]
fn hurt_pest(p: &mut Pest, m: &Mods, b: &balance::Balance, by: Who, amount: i32, ability: bool, src: Src, tr: bool, ev: &mut Vec<Event>) {
    if p.hp <= 0 || !p.kind.targetable() {
        return;
    }
    let (base, vs, armor) = (amount, versus(m, p.kind), b.pest(p.kind).armor);
    let amount = amount * (100 + vs) / 100;
    let after_vs = amount;
    let dealt = (amount - armor).max(1);
    let hp_before = p.hp;
    p.hp -= dealt;
    if tr {
        ev.push(Event::Calc(Calc {
            kind: CalcKind::Damage,
            src: Some(src),
            by,
            to: Who::Pest(p.id),
            base,
            steps: vec![
                Step::new("versus", vs, base, after_vs),
                Step::new("armor", armor, after_vs, after_vs - armor),
                Step::new("floor", 1, after_vs - armor, dealt),
            ],
            dealt,
            hp_before,
            hp_after: p.hp,
        }));
    }
    ev.push(Event::Hit { by, to: Who::Pest(p.id), amount: dealt, x: p.x, y: p.y, ability });
}

fn area_damage(s: &mut State, by: Who, x: i32, y: i32, r: i32, amount: i32, src: Src, ev: &mut Vec<Event>) {
    let r2 = (r as i64) * (r as i64);
    let tr = s.trace;
    let owner = if let Who::Fighter(k) = by { usize::from(k) } else { 0 };
    let (m, b) = (coop::owner_mods(&s.mods, &s.players, s.seat, owner), &s.balance);
    for p in s.pests.iter_mut().filter(|p| dist2(p.x, p.y, x, y) <= r2) {
        hurt_pest(p, m, b, by, amount, true, src, tr, ev);
    }
}

fn fighters_strike(s: &mut State, ev: &mut Vec<Event>) {
    for i in 0..s.squad.len() {
        let f = &mut s.squad[i];
        f.ready = f.ready.map(|r| r.saturating_sub(1));
        f.cooldown = f.cooldown.saturating_sub(1);
        if f.shield_left > 0 {
            f.shield_left -= 1;
            if f.shield_left == 0 {
                f.shield = 0;
            }
        }
        if f.fallen || f.cooldown > 0 {
            continue;
        }
        // Оружие в руках управляемой карты заменяет её обычный удар.
        // В совместной партии управляют все места, и у каждого оружие заменяет обычный удар.
        if (i == s.control as usize || !s.players.is_empty()) && s.balance.weapons.on != 0 && weapons::replaces_blow(&f.weapons) {
            continue;
        }
        let (fx, fy, r) = (f.x, f.y, f.radius as i64);
        let nearest = s
            .pests
            .iter()
            .enumerate()
            .filter(|(_, p)| p.hp > 0 && p.kind.targetable())
            .map(|(j, p)| (dist2(fx, fy, p.x, p.y), j))
            .filter(|&(d, _)| d <= r * r)
            .min();
        if let Some((_, j)) = nearest {
            let (hit, period) = (s.squad[i].hit, s.squad[i].period);
            hurt_pest(&mut s.pests[j], coop::owner_mods(&s.mods, &s.players, s.seat, i), &s.balance, Who::Fighter(i as u8), hit, false, Src::Blow, s.trace, ev);
            s.squad[i].cooldown = period;
        }
    }
}

fn move_shots(s: &mut State, ev: &mut Vec<Event>) {
    let (room_w, room_h) = (s.room.w(), s.room.h());
    let mut shots = std::mem::take(&mut s.shots);
    let mut spawned: Vec<Shot> = Vec::new();
    // Числа выстрела у каждой карты свои; последняя запись — общие, для чужого места.
    let mut abs: Vec<balance::AbilitiesBalance> = (0..s.squad.len()).map(|i| shooter_abilities(s, i)).collect();
    abs.push(s.balance.abilities.clone());
    let spare = abs.len() - 1;
    let abs_plain: Vec<balance::AbilitiesBalance> = abs
        .iter()
        .map(|a| balance::AbilitiesBalance { shot_chain_jumps: 0, shot_blast_radius: 0, shot_split: 0, shot_boomerang: 0, shot_bounces: 0, shot_knock: 0, shot_accel: 0, ..a.clone() })
        .collect();
    shots.retain_mut(|sh| {
        let ai = if (sh.slot as usize) < spare { sh.slot as usize } else { spare };
        // Выстрел оружия идёт по общим числам выстрела: цепь, взрыв, осколки, возврат, рикошет и толчок от сборки карты на него не действуют.
        let abv = if sh.weapon != 0 { &abs_plain } else { &abs };
        // Разгон: скорость меняется на долю за шаг; бумеранг на возврате идёт со своей скоростью.
        let accel = abv[ai].shot_accel;
        if accel != 0 && sh.area == 0 && !sh.back {
            let speed = isqrt((i64::from(sh.vx).pow(2) + i64::from(sh.vy).pow(2)) as i64) as i32;
            let to = (speed * (100 + accel) / 100).clamp(100, 3000);
            (sh.vx, sh.vy) = toward(0, 0, sh.vx, sh.vy, to);
        }
        sh.x += sh.vx;
        sh.y += sh.vy;
        sh.left = sh.left.saturating_sub(1);
        if sh.area > 0 {
            if sh.left == 0 && sh.weapon != 0 {
                weapons::blast(s, sh, ev);
                return false;
            }
            if sh.left == 0 {
                area_damage(s, Who::Fighter(sh.slot), sh.x, sh.y, sh.area, sh.damage, Src::Shot(sh.id), ev);
                if sh.slow > 0 {
                    let r2 = (sh.area as i64) * (sh.area as i64);
                    for p in s.pests.iter_mut().filter(|p| p.kind.targetable() && dist2(p.x, p.y, sh.x, sh.y) <= r2) {
                        p.slow_left = p.slow_left.max(sh.slow);
                    }
                }
                return false;
            }
            return true;
        }
        let (x0, y0) = (sh.x - sh.vx, sh.y - sh.vy);
        let reach = i64::from(abv[ai].shot_hit_radius);
        // Попадание по отрезку, пройденному за шаг: быстрый выстрел не проскакивает между проверками.
        // Из задетых первым считается тот, кто ближе к началу отрезка.
        let (abx, aby) = (i64::from(sh.vx), i64::from(sh.vy));
        let len2 = (abx * abx + aby * aby).max(1);
        let hit = s
            .pests
            .iter()
            .enumerate()
            .filter(|(_, p)| {
                let r = if p.id == sh.assist { reach * 3 / 2 } else { reach };
                p.hp > 0 && p.kind.targetable() && p.id != sh.last && p.id != sh.last2 && segment_dist2(p.x, p.y, x0, y0, sh.x, sh.y) <= r * r
            })
            .min_by_key(|(_, p)| ((i64::from(p.x - x0)) * abx + (i64::from(p.y - y0)) * aby).clamp(0, len2))
            .map(|(i, _)| i);
        let mut done = false;
        if let Some(i) = hit {
            let by = Who::Fighter(sh.slot);
            let (px, py, pid) = (s.pests[i].x, s.pests[i].y, s.pests[i].id);
            let damage = weapons::hit_damage(s, sh, &s.pests[i]);
            let hp_before = s.pests[i].hp;
            hurt_pest(&mut s.pests[i], coop::owner_mods(&s.mods, &s.players, s.seat, sh.slot as usize), &s.balance, by, damage, true, Src::Shot(sh.id), s.trace, ev);
            if let Some((wk, _)) = weapons::decode(sh.weapon) {
                weapons::credit(s, wk, hp_before, s.pests[i].hp);
            }
            if sh.slow > 0 {
                s.pests[i].slow_left = s.pests[i].slow_left.max(sh.slow);
            }
            weapons::on_hit(sh, &mut s.pests[i]);
            let ab = abv[ai].clone();
            // Толчок: попавшего отбрасывает вдоль выстрела.
            if ab.shot_knock > 0 && !s.pests[i].kind.flies() && s.pests[i].kind != PestKind::SunBoss {
                let (dx, dy) = toward(0, 0, sh.vx, sh.vy, ab.shot_knock);
                s.pests[i].kx += dx / 3;
                s.pests[i].ky += dy / 3;
            }
            // Цепь: урон перескакивает на ближайших, каждый раз слабее.
            if ab.shot_chain_jumps > 0 {
                let (mut cx, mut cy, mut dmg) = (px, py, sh.damage);
                let mut seen = vec![pid];
                let r2 = i64::from(ab.shot_chain_radius) * i64::from(ab.shot_chain_radius);
                for _ in 0..ab.shot_chain_jumps {
                    dmg = dmg * ab.shot_chain_percent / 100;
                    let next = s
                        .pests
                        .iter()
                        .enumerate()
                        .filter(|(_, q)| q.hp > 0 && q.kind.targetable() && !seen.contains(&q.id) && dist2(q.x, q.y, cx, cy) <= r2)
                        .min_by_key(|(_, q)| dist2(q.x, q.y, cx, cy))
                        .map(|(j, _)| j);
                    let Some(j) = next else { break };
                    let (qx, qy, qid) = (s.pests[j].x, s.pests[j].y, s.pests[j].id);
                    hurt_pest(&mut s.pests[j], coop::owner_mods(&s.mods, &s.players, s.seat, sh.slot as usize), &s.balance, by, dmg.max(1), true, Src::Chain(sh.id), s.trace, ev);
                    ev.push(Event::ShotFx { kind: ShotFxKind::Chain, x: cx, y: cy, x2: qx, y2: qy });
                    seen.push(qid);
                    (cx, cy) = (qx, qy);
                }
            }
            // Взрыв в точке попадания. Бьёт всех в радиусе, и ту цель, в которую попал выстрел,
            // тоже: она получает урон выстрела и урон взрыва (так задумано, подписано в балансе).
            if ab.shot_blast_radius > 0 {
                let dmg = (sh.damage * ab.shot_blast_percent / 100).max(1);
                area_damage(s, by, px, py, ab.shot_blast_radius, dmg, Src::Blast(sh.id), ev);
                ev.push(Event::ShotFx { kind: ShotFxKind::Blast, x: px, y: py, x2: ab.shot_blast_radius, y2: 0 });
            }
            // Осколки: веер от места попадания, у самих осколков осколков нет.
            if ab.shot_split > 0 && !sh.frag {
                let speed = isqrt((abx * abx + aby * aby) as i64) as i32;
                for n in 0..ab.shot_split {
                    // Веер симметричный относительно направления выстрела.
                    let tilt = (n * 2 - (ab.shot_split - 1)) * 20;
                    let (tx, ty) = (sh.vx - sh.vy * tilt / 100, sh.vy + sh.vx * tilt / 100);
                    let (fvx, fvy) = toward(0, 0, tx, ty, (speed * 80 / 100).max(1));
                    let id = s.next_id;
                    s.next_id += 1;
                    spawned.push(Shot {
                        id,
                        slot: sh.slot,
                        x: px,
                        y: py,
                        vx: fvx,
                        vy: fvy,
                        left: (sh.span / 2).max(3),
                        damage: (sh.damage * ab.shot_split_percent / 100).max(1),
                        area: 0,
                        pierce: 0,
                        last: pid,
                        last2: 0,
                        slow: sh.slow,
                        assist: 0,
                        bounces: 0,
                        frag: true,
                        back: false,
                        span: (sh.span / 2).max(3),
                        weapon: 0,
                    });
                }
                ev.push(Event::ShotFx { kind: ShotFxKind::Split, x: px, y: py, x2: 0, y2: 0 });
            }
            if sh.pierce == 0 {
                // Бумеранг после первого попадания поворачивает назад, а не пропадает.
                if (abv[ai].shot_boomerang > 0 || weapons::is_boomerang(sh)) && !sh.back && !sh.frag {
                    sh.back = true;
                    sh.left = sh.span;
                    sh.last = pid;
                    sh.last2 = 0;
                    ev.push(Event::ShotFx { kind: ShotFxKind::Return, x: sh.x, y: sh.y, x2: 0, y2: 0 });
                } else {
                    done = true;
                }
            } else {
                sh.pierce -= 1;
                sh.last2 = sh.last;
                sh.last = pid;
            }
        }
        if done {
            return false;
        }
        // Бумеранг: в конце пролёта поворачивает; на обратном пути идёт к карте и пропадает рядом с ней.
        if (abv[ai].shot_boomerang > 0 || weapons::is_boomerang(sh)) && !sh.frag {
            let in_room = (0..=room_w).contains(&sh.x) && (0..=room_h).contains(&sh.y);
            if !sh.back && (sh.left == 0 || !in_room) {
                // У стены тоже поворачивает: клампим точку, чтобы вернуться из комнаты.
                sh.x = sh.x.clamp(0, room_w);
                sh.y = sh.y.clamp(0, room_h);
                sh.back = true;
                sh.left = sh.span;
                sh.last = 0;
                sh.last2 = 0;
                ev.push(Event::ShotFx { kind: ShotFxKind::Return, x: sh.x, y: sh.y, x2: 0, y2: 0 });
            }
            if sh.back {
                let Some(f) = s.squad.get(sh.slot as usize) else { return false };
                let speed = isqrt((abx * abx + aby * aby) as i64) as i32;
                if dist(sh.x, sh.y, f.x, f.y) <= speed.max(500) {
                    return false;
                }
                (sh.vx, sh.vy) = toward(sh.x, sh.y, f.x, f.y, speed.max(1));
                return true;
            }
        }
        // Рикошет: у стены выстрел отражается, пока остались отражения.
        let inside = (0..=room_w).contains(&sh.x) && (0..=room_h).contains(&sh.y);
        if !inside && sh.bounces > 0 {
            if sh.x < 0 || sh.x > room_w {
                sh.x = if sh.x < 0 { -sh.x } else { 2 * room_w - sh.x };
                sh.vx = -sh.vx;
            }
            if sh.y < 0 || sh.y > room_h {
                sh.y = if sh.y < 0 { -sh.y } else { 2 * room_h - sh.y };
                sh.vy = -sh.vy;
            }
            sh.x = sh.x.clamp(0, room_w);
            sh.y = sh.y.clamp(0, room_h);
            sh.bounces -= 1;
            sh.last = 0;
            sh.last2 = 0;
            ev.push(Event::ShotFx { kind: ShotFxKind::Ricochet, x: sh.x, y: sh.y, x2: 0, y2: 0 });
            return sh.left > 0;
        }
        sh.left > 0 && inside
    });
    shots.extend(spawned);
    s.shots = shots;
}

/// Цель по виду: моль — к работе или к лампе рядом, сырость и луч — к работе,
/// мышь — на ближайшую карту, кот — за героем. Когда стоящих карт нет, все
/// идут к работе.
fn choose_target(s: &State, kind: PestKind, x: i32, y: i32) -> Target {
    let alive = |i: usize| s.squad.get(i).is_some_and(|f| !f.fallen);
    match kind {
        PestKind::Moth | PestKind::Queen => s
            .lands
            .iter()
            .filter(|l| l.kind == LandKind::Lamp && l.hp > 0)
            .map(|l| {
                let (lx, ly) = l.center();
                (dist2(lx, ly, x, y), l.id)
            })
            .filter(|&(d, _)| d <= i64::from(s.balance.lands.lamp_pull).pow(2))
            .min()
            .map_or(Target::Work, |(_, id)| Target::Land(id)),
        PestKind::Thief => {
            let dust = s.drops.iter().map(|d| (dist2(d.x, d.y, x, y), d.id, Target::Dust(d.id)));
            // Оружие на полу вору дороже пыли: идёт к нему, если оно не дальше пыли.
            let arms = s.weapon_drops.iter().map(|d| (dist2(d.x, d.y, x, y), d.id, Target::Weapon(d.id)));
            dust.chain(arms).min_by_key(|&(d, id, t)| (d, matches!(t, Target::Dust(_)), id)).map_or(Target::Work, |(_, _, t)| t)
        }
        PestKind::Damp | PestKind::Sunbeam | PestKind::FireBeam | PestKind::SunBoss => Target::Work,
        PestKind::Cat if alive(0) => Target::Fighter(0),
        PestKind::Cat | PestKind::Mouse | PestKind::Alpha => s
            .squad
            .iter()
            .filter(|f| !f.fallen)
            .min_by_key(|f| (dist2(f.x, f.y, x, y), f.slot))
            .map_or(Target::Work, |f| Target::Fighter(f.slot)),
    }
}

fn target_point(s: &State, t: Target) -> (i32, i32) {
    match t {
        Target::Work => (s.room.cx(), s.room.cy()),
        Target::Fighter(i) => s.squad.get(i as usize).map_or((s.room.cx(), s.room.cy()), |f| (f.x, f.y)),
        Target::Land(id) => s.lands.iter().find(|l| l.id == id).map_or((s.room.cx(), s.room.cy()), |l| l.center()),
        Target::Dust(id) => s.drops.iter().find(|d| d.id == id).map_or((s.room.cx(), s.room.cy()), |d| (d.x, d.y)),
        Target::Weapon(id) => s.weapon_drops.iter().find(|d| d.id == id).map_or((s.room.cx(), s.room.cy()), |d| (d.x, d.y)),
    }
}

fn target_gone(s: &State, t: Target) -> bool {
    match t {
        Target::Work => false,
        Target::Fighter(i) => s.squad.get(i as usize).is_none_or(|f| f.fallen),
        Target::Land(id) => s.lands.iter().all(|l| l.id != id),
        Target::Dust(id) => s.drops.iter().all(|d| d.id != id),
        Target::Weapon(id) => s.weapon_drops.iter().all(|d| d.id != id),
    }
}

fn pests_act(s: &mut State, ev: &mut Vec<Event>) {
    let alphas: Vec<(i32, i32)> = s.pests.iter().filter(|p| p.kind == PestKind::Alpha && p.hp > 0).map(|p| (p.x, p.y)).collect();
    for j in 0..s.pests.len() {
        if s.pests[j].hp <= 0 {
            continue;
        }
        let (kind, px, py, id) = (s.pests[j].kind, s.pests[j].x, s.pests[j].y, s.pests[j].id);
        let bal = s.balance.clone();
        let n = bal.pest(kind);
        let think = (s.tick + id).is_multiple_of(THINK_EVERY);
        if target_gone(s, s.pests[j].target) || think {
            s.pests[j].target = choose_target(s, kind, px, py);
        }
        let target = s.pests[j].target;
        let (tx, ty) = target_point(s, target);

        if kind == PestKind::Sunbeam {
            beam_act(s, j, ev);
            continue;
        }
        if kind == PestKind::FireBeam {
            boss::beam_act(s, j, ev);
            continue;
        }
        if kind == PestKind::SunBoss {
            continue;
        }

        // Бегущий обходит ширмы: точка пути пересчитывается раз в
        // `THINK_EVERY` шагов и когда до неё дошли.
        let (wx, wy) = if n.flies {
            (tx, ty)
        } else {
            let (wx, wy) = (s.pests[j].wx, s.pests[j].wy);
            if think || dist(px, py, wx, wy) <= n.speed || (wx, wy) == (0, 0) {
                ground::waypoint(s.room, &s.lands, px, py, tx, ty)
            } else {
                (wx, wy)
            }
        };
        let to_target = (wx, wy) == (tx, ty);
        let reach = n.range
            + match target {
                Target::Work => WORK_RADIUS,
                Target::Fighter(_) => FIGHTER_RADIUS,
                Target::Land(_) => 300,
                Target::Dust(_) | Target::Weapon(_) => 250,
            };
        let taped = !n.flies && on_land(s.room, &s.lands, px, py, LandKind::Tape).is_some();
        let cat_slow = if kind == PestKind::Cat { coop::room_mods(s).cat_slow } else { 0 };
        let p = &mut s.pests[j];
        (p.wx, p.wy) = (wx, wy);
        p.cooldown = p.cooldown.saturating_sub(1);
        let slowed = p.slow_left > 0;
        p.slow_left = p.slow_left.saturating_sub(1);
        if p.slow_left == 0 {
            p.deep = 0;
        }
        let d_target = dist(px, py, tx, ty);
        if !to_target || d_target > reach + ARRIVED {
            let mut speed = n.speed * (100 - cat_slow).max(bal.pests.min_speed_percent) / 100;
            if slowed {
                speed = speed * bal.pests.slowed_percent / 100;
                if p.deep > 0 {
                    speed = speed * (100 - i32::from(p.deep) * bal.upgrades.slow_deep_percent).max(20) / 100;
                }
            }
            if taped {
                speed = speed * bal.lands.tape_percent / 100;
            }
            speed = speed * i32::from(p.speed) / 100;
            // Рядом с вожаком мыши бегут быстрее.
            if p.kind == PestKind::Mouse && alphas.iter().any(|&(ax, ay)| dist2(px, py, ax, ay) <= i64::from(ALPHA_AURA).pow(2)) {
                speed = speed * 130 / 100;
            }
            // Замах начинается на подходе, за столько шагов ходьбы, сколько он
            // длится: удар приходит тогда же, когда пришёл бы без замаха.
            let near = to_target && p.cooldown == 0 && d_target <= reach + ARRIVED + speed.max(1) * i32::from(WINDUP_STEPS);
            if !near {
                p.windup = 0;
            } else if p.windup == 0 {
                p.windup = WINDUP_STEPS;
                ev.push(Event::Windup { id, x: px, y: py });
            } else if p.windup > 1 {
                p.windup -= 1;
            }
            let d = dist(px, py, wx, wy);
            let left = if to_target { d - reach } else { d };
            let (dx, dy) = toward(px, py, wx, wy, speed.max(1).min(left.max(0)));
            (p.x, p.y) = clamp_room(s.room, px + dx, py + dy);
            continue;
        }
        if p.cooldown > 0 {
            continue;
        }
        if p.windup == 0 {
            p.windup = WINDUP_STEPS;
            ev.push(Event::Windup { id, x: px, y: py });
            continue;
        }
        p.windup -= 1;
        if p.windup > 0 {
            continue;
        }
        // Замах входит в период удара: частота ударов прежняя.
        p.cooldown = n.period.saturating_sub(WINDUP_STEPS + 1);
        strike(s, j, target, ev);
    }
}

/// Удар вредителя `j` по цели.
fn strike(s: &mut State, j: usize, target: Target, ev: &mut Vec<Event>) {
    let (kind, px, py, id) = (s.pests[j].kind, s.pests[j].x, s.pests[j].y, s.pests[j].id);
    let bal = s.balance.clone();
    let mut n = bal.pest(kind);
    if s.endless && s.wave > 9 {
        n.hit = n.hit * (100 + i32::from(s.wave - 9) * bal.effects.endless_hit_step) / 100;
    }
    if s.timed() {
        n.hit = n.hit * bal.hard.hit_percent / 100;
    }
    match target {
        Target::Work => hurt_work(s, n.hit * bal.against(kind, s.work.material) / 100, Who::Pest(id), px, py, ev),
        Target::Dust(did) => {
            // Вор хватает кучку: она пропадает с пола и ложится ему «в мешок».
            if let Some(i) = s.drops.iter().position(|d| d.id == did) {
                let d = s.drops.remove(i);
                s.pests[j].loot += d.amount;
                ev.push(Event::Stolen { id, amount: d.amount, x: d.x, y: d.y });
            }
        }
        Target::Weapon(wid) => weapons::steal(s, id, wid, ev),
        Target::Land(lid) => {
            if let Some(l) = s.lands.iter_mut().find(|l| l.id == lid) {
                l.hp -= n.hit;
                let (lx, ly) = l.center();
                ev.push(Event::Hit { by: Who::Pest(id), to: Who::Land(lid), amount: n.hit, x: lx, y: ly, ability: false });
                if l.hp <= 0 {
                    s.lands.retain(|l| l.id != lid);
                    ev.push(Event::LampBroken { id: lid });
                }
            }
        }
        Target::Fighter(i) => {
            let rug = on_land(s.room, &s.lands, s.squad[i as usize].x, s.squad[i as usize].y, LandKind::Rug).is_some();
            let f = &mut s.squad[i as usize];
            let guard = if i32::from(f.still) >= bal.heroes.still_steps { f.guard } else { 0 } + if rug { bal.lands.rug_armor } else { 0 };
            let (armor_value, after_armor, after_guard) = (f.armor, n.hit - f.armor, n.hit - f.armor - guard);
            let mut amount = after_guard.max(1);
            let floored = amount;
            let hp_before = f.hp;
            let soaked = amount.min(f.shield);
            f.shield -= soaked;
            amount -= soaked;
            let reflect = i32::from(upgrades::rank_of(&f.ups, upgrades::Up::ShieldReflect)) * bal.upgrades.shield_reflect_percent;
            let reflected = soaked * reflect / 100;
            let healed = soaked * i32::from(upgrades::rank_of(&f.ups, upgrades::Up::ShieldHeals)) * bal.upgrades.shield_heals_percent / 100;
            f.hp -= amount;
            if s.trace {
                ev.push(Event::Calc(Calc {
                    kind: CalcKind::Damage,
                    src: None,
                    by: Who::Pest(id),
                    to: Who::Fighter(i),
                    base: n.hit,
                    steps: vec![
                        Step::new("armor", armor_value, n.hit, after_armor),
                        Step::new("guard", guard, after_armor, after_guard),
                        Step::new("floor", 1, after_guard, floored),
                        Step::new("shield", soaked, floored, amount),
                    ],
                    dealt: amount,
                    hp_before,
                    hp_after: f.hp,
                }));
            }
            ev.push(Event::Hit { by: Who::Pest(id), to: Who::Fighter(i), amount, x: f.x, y: f.y, ability: false });
            if healed > 0 {
                let gain = healed.min((f.max_hp - f.hp).max(0));
                if s.trace {
                    ev.push(Event::Calc(Calc { kind: CalcKind::Heal, src: None, by: Who::Fighter(i), to: Who::Fighter(i), base: healed, steps: vec![Step::new("cap", f.max_hp - f.hp, healed, gain)], dealt: gain, hp_before: f.hp, hp_after: f.hp + gain }));
                }
                f.hp += gain;
                if gain > 0 {
                    ev.push(Event::Healed { slot: f.slot, amount: gain });
                }
            }
            if n.knockback > 0 {
                let (dx, dy) = toward(px, py, f.x, f.y, n.knockback);
                f.kx += dx / 3;
                f.ky += dy / 3;
            }
            let owner_m = coop::owner_mods(&s.mods, &s.players, s.seat, i as usize).clone();
            if reflected > 0 {
                let m = owner_m.clone();
                hurt_pest(&mut s.pests[j], &m, &bal, Who::Fighter(i), reflected, false, Src::Reflect, s.trace, ev);
            }
            let thorns = owner_m.thorns;
            if thorns > 0 {
                let m = owner_m.clone();
                hurt_pest(&mut s.pests[j], &m, &bal, Who::Fighter(i), thorns, false, Src::Thorns, s.trace, ev);
            }
        }
    }
}

fn hurt_work(s: &mut State, amount: i32, by: Who, x: i32, y: i32, ev: &mut Vec<Event>) {
    if s.work_shield > 0 {
        if s.trace {
            ev.push(Event::Calc(Calc {
                kind: CalcKind::Blocked,
                src: None,
                by,
                to: Who::Work,
                base: amount,
                steps: vec![Step::new("workShield", i32::from(s.work_shield), amount, 0)],
                dealt: 0,
                hp_before: s.work.hp,
                hp_after: s.work.hp,
            }));
        }
        return;
    }
    let (base, armor) = (amount, s.work.armor);
    let amount = (amount - armor).max(1);
    let hp_before = s.work.hp;
    s.work.hp -= amount;
    if s.trace {
        ev.push(Event::Calc(Calc {
            kind: CalcKind::Damage,
            src: None,
            by,
            to: Who::Work,
            base,
            steps: vec![Step::new("armor", armor, base, base - armor), Step::new("floor", 1, base - armor, amount)],
            dealt: amount,
            hp_before,
            hp_after: s.work.hp,
        }));
    }
    ev.push(Event::Hit { by, to: Who::Work, amount, x, y, ability: false });
}

/// Луч солнца идёт от окна к работе по прямой и жжёт её, пока на линии между
/// окном и работой не встанет карта (на `BEAM_OUT` шагов) или ширма (сразу).
fn beam_act(s: &mut State, j: usize, ev: &mut Vec<Event>) {
    let beam_slow = coop::room_mods(s).beam_slow;
    let bal = s.balance.clone();
    let n = bal.pest(PestKind::Sunbeam);
    let (px, py) = (s.pests[j].x, s.pests[j].y);
    let (ox, oy) = (s.pests[j].wx, s.pests[j].wy);
    let screened = ground::screen_between(s.room, &s.lands, ox, oy, s.room.cx(), s.room.cy());
    let r2 = (i64::from(bal.pests.sunbeam_block) + FIGHTER_RADIUS as i64).pow(2);
    let covered = s
        .squad
        .iter()
        .any(|f| !f.fallen && segment_dist2(f.x, f.y, ox, oy, s.room.cx(), s.room.cy()) <= r2);
    let p = &mut s.pests[j];
    p.blocked = if covered { p.blocked + 1 } else { p.blocked.saturating_sub(2) };
    p.life = p.life.saturating_sub(1);
    if screened || i32::from(p.blocked) >= bal.pests.sunbeam_out || p.life == 0 {
        p.hp = 0;
        return;
    }
    p.cooldown = p.cooldown.saturating_sub(1);
    let reach = n.range + WORK_RADIUS;
    let d = dist(px, py, s.room.cx(), s.room.cy());
    if d > reach + ARRIVED {
        let speed = (n.speed / (1 + beam_slow) * i32::from(p.speed) / 100).max(1);
        let (dx, dy) = toward(px, py, s.room.cx(), s.room.cy(), speed.min(d - reach));
        (p.x, p.y) = (px + dx, py + dy);
        return;
    }
    if p.cooldown > 0 {
        return;
    }
    p.cooldown = n.period;
    let id = p.id;
    hurt_work(s, n.hit * bal.against(PestKind::Sunbeam, s.work.material) / 100, Who::Pest(id), px, py, ev);
}

/// Что делают земли и мокрые пятна в этот шаг.
fn ground_acts(s: &mut State, ev: &mut Vec<Event>) {
    // Сырость роняет пятна на ходу, если рядом нет соли; у работы, пока
    // бьёт её, не роняет. На соли теряет здоровье.
    let salts: Vec<(u32, i32, i32)> = s
        .lands
        .iter()
        .filter(|l| l.kind == LandKind::Salt)
        .map(|l| {
            let (x, y) = l.center();
            (l.id, x, y)
        })
        .collect();
    let m = coop::room_mods(s);
    let bal = s.balance.clone();
    let mut made = Vec::new();
    let at_work = |p: &Pest| dist(p.x, p.y, s.room.cx(), s.room.cy()) <= WORK_RADIUS + bal.pests.damp_range;
    for p in s.pests.iter_mut().filter(|p| p.kind == PestKind::Damp && p.hp > 0) {
        let near_salt = salts.iter().any(|&(_, x, y)| dist(p.x, p.y, x, y) <= bal.lands.salt_reach);
        if on_land(s.room, &s.lands, p.x, p.y, LandKind::Salt).is_some() && s.tick.is_multiple_of(bal.pests.salt_hurt_every.max(1) as u32) {
            let salt = on_land(s.room, &s.lands, p.x, p.y, LandKind::Salt).map_or(0, |i| s.lands[i].id);
            hurt_pest(p, &m, &bal, Who::Land(salt), bal.pests.salt_hurt, false, Src::Land, s.trace, ev);
        }
        p.drip = p.drip.saturating_sub(1);
        if p.drip == 0 {
            p.drip = bal.pests.drip_every.clamp(0, 65535) as u16;
            if !near_salt && !at_work(p) {
                made.push((p.x, p.y));
            }
        }
    }
    for (x, y) in made {
        if s.puddles.len() < bal.pests.puddles_max.max(0) as usize {
            s.puddles.push(Puddle { x, y, left: bal.pests.puddle_steps.clamp(0, 65535) as u16 });
            ev.push(Event::PuddleMade { x, y });
        }
    }

    // Пятна портят карту, которая в них стоит, и работу, если лежат у неё:
    // по одному урону, сколько бы пятен ни было, чтобы пятна не решали волну.
    s.puddles.retain_mut(|pd| {
        pd.left = pd.left.saturating_sub(1);
        pd.left > 0
    });
    if s.tick.is_multiple_of(bal.pests.puddle_hurt_every.max(1) as u32) {
        let r2 = i64::from(bal.pests.puddle_radius).pow(2);
        let puddles = &s.puddles;
        for f in s.squad.iter_mut().filter(|f| !f.fallen) {
            if puddles.iter().any(|pd| dist2(f.x, f.y, pd.x, pd.y) <= r2) {
                if s.trace {
                    ev.push(Event::Calc(Calc {
                        kind: CalcKind::Damage,
                        src: None,
                        by: Who::Puddle,
                        to: Who::Fighter(f.slot),
                        base: bal.pests.puddle_hurt,
                        steps: vec![],
                        dealt: bal.pests.puddle_hurt,
                        hp_before: f.hp,
                        hp_after: f.hp - bal.pests.puddle_hurt,
                    }));
                }
                f.hp -= bal.pests.puddle_hurt;
                ev.push(Event::Hit { by: Who::Puddle, to: Who::Fighter(f.slot), amount: bal.pests.puddle_hurt, x: f.x, y: f.y, ability: false });
            }
        }
    }
    if s.tick.is_multiple_of(bal.pests.puddle_work_every.max(1) as u32) {
        let near = s.puddles.iter().find(|pd| dist(pd.x, pd.y, s.room.cx(), s.room.cy()) <= WORK_RADIUS + bal.pests.puddle_work_reach).map(|pd| (pd.x, pd.y));
        if let Some((x, y)) = near {
            hurt_work(s, bal.pests.puddle_work_hurt, Who::Puddle, x, y, ev);
        }
    }

    // Мышеловки бьют мышь на своей клетке; коврик лечит стоящую на нём карту.
    for l in s.lands.iter_mut().filter(|l| l.kind == LandKind::Mousetrap) {
        l.ready = l.ready.saturating_sub(1);
        if l.ready > 0 || l.uses == 0 {
            continue;
        }
        let (cx, cy) = (i32::from(l.cx), i32::from(l.cy));
        if let Some(p) = s.pests.iter_mut().find(|p| {
            p.kind == PestKind::Mouse && p.hp > 0 && ground::cell_of(s.room, p.x, p.y) == (cx, cy)
        }) {
            hurt_pest(p, &m, &bal, Who::Land(l.id), bal.lands.trap_hit, false, Src::Land, s.trace, ev);
            ev.push(Event::Trapped { id: p.id });
            l.uses -= 1;
            l.ready = bal.lands.trap_reset.clamp(0, 65535) as u16;
        }
    }
    if s.tick.is_multiple_of(bal.lands.rug_heal_every.max(1) as u32) {
        for f in s.squad.iter_mut().filter(|f| !f.fallen && f.hp < f.max_hp) {
            if on_land(s.room, &s.lands, f.x, f.y, LandKind::Rug).is_some() {
                if s.trace {
                    let gain = bal.lands.rug_heal;
                    ev.push(Event::Calc(Calc { kind: CalcKind::Heal, src: None, by: Who::Fighter(f.slot), to: Who::Fighter(f.slot), base: gain, steps: vec![], dealt: gain, hp_before: f.hp, hp_after: f.hp + gain }));
                }
                f.hp += bal.lands.rug_heal;
            }
        }
    }
}

/// Вредители не встают друг на друга: каждая пара расталкивается поровну.
/// Моль и луч летят и с бегущими не толкаются.
fn push_apart(s: &mut State) {
    let bal = s.balance.clone();
    let n = s.pests.len();
    for a in 0..n {
        for b in (a + 1)..n {
            let (pa, pb) = (&s.pests[a], &s.pests[b]);
            if pa.kind.is_beam() || pb.kind.is_beam() || pa.kind == PestKind::SunBoss || pb.kind == PestKind::SunBoss {
                continue;
            }
            let (na, nb) = (bal.pest(pa.kind), bal.pest(pb.kind));
            if na.flies != nb.flies {
                continue;
            }
            let min = na.radius + nb.radius;
            let d2 = dist2(pa.x, pa.y, pb.x, pb.y);
            if d2 >= (min as i64) * (min as i64) {
                continue;
            }
            let d = isqrt(d2) as i32;
            let push = (min - d) / 2 + 1;
            let (dx, dy) = if d == 0 { (push, 0) } else { toward(pb.x, pb.y, pa.x, pa.y, push) };
            let (ax, ay) = clamp_room(s.room, pa.x + dx, pa.y + dy);
            let (bx, by) = clamp_room(s.room, pb.x - dx, pb.y - dy);
            (s.pests[a].x, s.pests[a].y) = (ax, ay);
            (s.pests[b].x, s.pests[b].y) = (bx, by);
        }
    }
}

/// Какое событие в этой волне: первая и волны с боссом без события, дальше по кругу.
fn plan_wave_event(s: &State) -> Option<WaveEvent> {
    if s.wave == 0 || boss::kind_in(s, s.wave).is_some() {
        return None;
    }
    let kind = [WaveEventKind::Swarm, WaveEventKind::Draft, WaveEventKind::Rush][usize::from(s.wave - 1) % 3];
    let side = [Side::Top, Side::Right, Side::Bottom, Side::Left][(usize::from(s.wave) * 3 + 1) % 4];
    let at = if s.timed() {
        // В харде волна по таймеру: событие на двух третях её длины.
        s.wave_end * 2 / 3
    } else {
        match kind {
            WaveEventKind::Swarm => 900,
            WaveEventKind::Draft => 1200,
            WaveEventKind::Rush => 0,
        }
    };
    Some(WaveEvent { kind, at, side, stage: 0 })
}

/// Вредителей, которые ещё придут или уже идут (без лучей и босса).
fn pests_left(s: &State) -> usize {
    s.spawns.len() + s.pests.iter().filter(|p| p.hp > 0 && p.kind.targetable() && p.kind != PestKind::SunBoss).count()
}

fn add_spawns(s: &mut State, at: u32, kind: PestKind, count: u32, side: Side) {
    for i in 0..count {
        s.spawns.push(Spawn::edge(at + i * 4, kind, side, waves::FULL));
    }
    s.spawns.sort_by_key(|sp| sp.at);
}

/// Событие волны: за `EVENT_WARN` шагов — предупреждение, потом само событие.
fn wave_events(s: &mut State, ev: &mut Vec<Event>) {
    let Some(mut e) = s.wave_event else { return };
    if e.stage >= 2 {
        return;
    }
    let left = pests_left(s);
    let rush = e.kind == WaveEventKind::Rush;
    // Раньше срока, если игрок быстро побил всех: ждать нечего.
    let due = if s.timed() {
        s.tick + EVENT_WARN >= e.at
    } else if rush {
        s.tick > 300 && left <= 3
    } else {
        s.tick + EVENT_WARN >= e.at || (s.tick > 300 && left <= 2)
    };
    if e.stage == 0 && due {
        e.stage = 1;
        if !rush {
            e.at = e.at.max(s.tick + EVENT_WARN);
        } else {
            e.at = s.tick + EVENT_WARN;
        }
        let start = e.at;
        match e.kind {
            WaveEventKind::Swarm => add_spawns(s, start, PestKind::Mouse, SWARM_COUNT, e.side),
            WaveEventKind::Rush => {
                for side in [Side::Top, Side::Right, Side::Bottom, Side::Left] {
                    add_spawns(s, start, PestKind::Mouse, 5, side);
                }
                add_spawns(s, start + 20, PestKind::Moth, 2, e.side);
            }
            WaveEventKind::Draft => {}
        }
        ev.push(Event::WaveEventWarned { kind: e.kind, side: e.side, steps: EVENT_WARN });
    } else if e.stage == 1 && s.tick >= e.at {
        e.stage = 2;
        ev.push(Event::WaveEventBegun { kind: e.kind, side: e.side });
        match e.kind {
            WaveEventKind::Draft => draft(s, e.side),
            WaveEventKind::Rush => s.charge = (s.charge + CHARGE_MAX / 2).min(CHARGE_MAX),
            WaveEventKind::Swarm => {}
        }
    }
    s.wave_event = Some(e);
}

/// Сквозняк со стороны `side`: карты и бегущие вредители сдвигаются от неё.
fn draft(s: &mut State, side: Side) {
    let (dx, dy) = match side {
        Side::Top => (0, 1),
        Side::Right => (-1, 0),
        Side::Bottom => (0, -1),
        Side::Left => (1, 0),
    };
    let push = DRAFT_FORCE / 3;
    for f in s.squad.iter_mut().filter(|f| !f.fallen) {
        f.kx += dx * push;
        f.ky += dy * push;
    }
    for p in s.pests.iter_mut().filter(|p| p.hp > 0 && p.kind.targetable() && !p.kind.flies()) {
        p.kx += dx * push;
        p.ky += dy * push;
    }
}

/// Матка раз в `QUEEN_EVERY` шагов выпускает моль рядом с собой, пока молей
/// на поле не больше `QUEEN_MOTHS_MAX`.
fn queens(s: &mut State) {
    let queens: Vec<(u32, i32, i32)> = s.pests.iter().filter(|p| p.kind == PestKind::Queen && p.hp > 0).map(|p| (p.id, p.x, p.y)).collect();
    for (id, x, y) in queens {
        let moths = s.pests.iter().filter(|p| p.kind == PestKind::Moth && p.hp > 0).count();
        if (s.tick + id) % QUEEN_EVERY != 0 || moths >= QUEEN_MOTHS_MAX {
            continue;
        }
        let new_id = s.next_id;
        s.next_id += 1;
        let hp = scaled_hp(s, PestKind::Moth);
        let target = choose_target(s, PestKind::Moth, x, y);
        let (wx, wy) = target_point(s, target);
        s.pests.push(Pest {
            id: new_id,
            kind: PestKind::Moth,
            x,
            y: (y + 300).min(s.room.h() - EDGE),
            hp,
            max_hp: hp,
            cooldown: 0,
            target,
            slow_left: 0,
            deep: 0,
            wx,
            wy,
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
    }
}

/// Пыль с пола попала в запас.
fn take_drop(s: &mut State, d: &DustPile, ev: &mut Vec<Event>) {
    // Совместная партия: пыль, которую никто не поднял, достаётся ближайшей карте.
    let slot = if s.players.is_empty() { s.control } else { coop::nearest_seat(s, d.x, d.y) as u8 };
    coop::credit(s, usize::from(slot), d.amount);
    ev.push(Event::Collected { slot, amount: d.amount, x: d.x, y: d.y });
}

/// Подбор пыли: карта подошла близко — взяла; рядом — пыль сама тянется;
/// за `DROP_LIFE` шагов никто не пришёл — пропала.
fn collect(s: &mut State, ev: &mut Vec<Event>) {
    if s.drops.is_empty() {
        return;
    }
    let alive: Vec<(u8, i32, i32)> = s.squad.iter().filter(|f| !f.fallen).map(|f| (f.slot, f.x, f.y)).collect();
    let mut kept = Vec::new();
    let mut taken = Vec::new();
    for mut d in std::mem::take(&mut s.drops) {
        d.left = d.left.saturating_sub(1);
        if d.left == 0 {
            continue;
        }
        if let Some(&(slot, fx, fy)) = alive.iter().min_by_key(|(_, x, y)| dist2(d.x, d.y, *x, *y)) {
            let gap = dist(d.x, d.y, fx, fy);
            if gap <= PICKUP_REACH {
                taken.push((slot, d));
                continue;
            }
            if gap <= MAGNET_REACH {
                let (dx, dy) = toward(d.x, d.y, fx, fy, MAGNET_SPEED.min(gap - PICKUP_REACH + 1));
                d.x += dx;
                d.y += dy;
            }
        }
        kept.push(d);
    }
    s.drops = kept;
    for (slot, d) in taken {
        coop::credit(s, usize::from(slot), d.amount);
        ev.push(Event::Collected { slot, amount: d.amount, x: d.x, y: d.y });
    }
}

/// Конец волны: вся пыль с пола уходит в запас, подбирать уже некому.
fn collect_all(s: &mut State, ev: &mut Vec<Event>) {
    s.weapon_drops.clear();
    weapons::end_wave(s);
    s.weapon_loot.clear();
    s.fires.clear();
    s.mines.clear();
    for d in std::mem::take(&mut s.drops) {
        take_drop(s, &d, ev);
    }
}

fn bury(s: &mut State, ev: &mut Vec<Event>) {
    let bonus = coop::room_mods(s).dust_per_kill;
    let bal = s.balance.clone();
    let hard = s.timed();
    let mut fallen: Vec<(i32, i32, i32)> = Vec::new();
    let mut weapon_rolls: Vec<(u32, PestKind, i32, i32)> = Vec::new();
    let (mut streak, mut streak_tick, tick) = (s.streak, s.streak_tick, s.tick);
    let mut charge = s.charge;
    let mut xp = s.xp;
    let mut best_streak = s.stat_streak;
    s.pests.retain(|p| {
        if p.hp > 0 {
            return true;
        }
        // Серия: каждое убийство в пределах окна продолжает её, каждое пятое даёт ещё пылинку.
        streak = if streak > 0 && tick.saturating_sub(streak_tick) <= STREAK_WINDOW { streak.saturating_add(1) } else { 1 };
        streak_tick = tick;
        best_streak = best_streak.max(streak);
        xp = xp.saturating_add(XP_PER_KILL);
        charge = (charge + if p.kind == PestKind::SunBoss { CHARGE_BOSS } else { CHARGE_PER_KILL }).min(CHARGE_MAX);
        let extra = i32::from(streak % STREAK_BONUS_EVERY == 0);
        let mut dust = bal.kill_dust(p.kind) + bonus + extra + i32::from(p.variant == VARIANT_BIG);
        if hard {
            dust = dust * bal.hard.dust_percent / 100;
        }
        fallen.push((p.x, p.y, dust));
        weapon_rolls.push((p.id, p.kind, p.x, p.y));
        // Унесённое вором падает рядом отдельной кучкой, без опыта и серии.
        fallen.push((p.x + 300, p.y, p.loot));
        ev.push(Event::PestDown { id: p.id, pest: p.kind, x: p.x, y: p.y, dust });
        ev.push(Event::Streak { n: streak });
        false
    });
    (s.streak, s.streak_tick) = (streak, streak_tick);
    s.charge = charge;
    s.xp = xp;
    s.stat_streak = best_streak;
    for (i, (x, y, amount)) in fallen.into_iter().filter(|d| d.2 > 0).enumerate() {
        // Номер из шага и порядка в нём: номера вредителей (`next_id`) не сдвигаются.
        let id = (s.tick << 6) + i as u32;
        s.drops.push(DustPile { id, x, y, amount, left: DROP_LIFE });
        ev.push(Event::Dropped { id, x, y, amount });
    }
    for (id, kind, x, y) in weapon_rolls {
        weapons::return_loot(s, id, x, y, ev);
        weapons::roll_drop(s, id, kind, x, y, ev);
    }
    while s.drops.len() > DROPS_MAX {
        let d = s.drops.remove(0);
        take_drop(s, &d, ev);
    }
    for f in &mut s.squad {
        if !f.fallen && f.hp <= 0 {
            f.hp = 0;
            f.fallen = true;
            f.shield = 0;
            s.stat_falls = s.stat_falls.saturating_add(1);
            ev.push(Event::Fell { slot: f.slot });
        }
    }
    if s.players.is_empty()
        && s.squad.get(s.control as usize).is_some_and(|f| f.fallen)
        && let Some(next) = next_alive(s, s.control) {
            s.control = next;
            ev.push(Event::Switched { slot: next });
        }
}

fn marks_for(hp: i32, max: i32) -> u8 {
    let (hp, max) = (hp.max(0) as i64, max.max(1) as i64);
    if hp * 4 > max * 3 {
        0
    } else if hp * 2 > max {
        1
    } else if hp * 4 > max {
        2
    } else {
        3
    }
}

/// Главный враг в волне: после неё земель можно поставить больше.
fn boss_wave(s: &State, wave: u8) -> bool {
    s.plan.get(wave as usize).is_some_and(|w| w.iter().any(|g| g.kind == PestKind::Cat))
}

fn settle(s: &mut State, ev: &mut Vec<Event>) {
    let marks = marks_for(s.work.hp, s.work.max_hp);
    if marks != s.work.marks {
        s.work.marks = marks;
        ev.push(Event::WorkMarked { marks });
    }
    // Работа пала или некому её защищать: волна проиграна.
    if s.work.hp <= 0 || s.squad.iter().all(|f| f.fallen) {
        collect_all(s, ev);
        end_boosts(s);
        s.boost_offer.clear();
        s.boost_queued = 0;
        s.work.hp = s.work.hp.max(0);
        s.phase = Phase::Lost;
        ev.push(Event::Lost);
        return;
    }
    // Хард: волна кончается по таймеру (и после гибели босса, если он в ней есть);
    // оставшиеся вредители исчезают, пыль за них не даётся.
    if s.timed() && s.tick >= s.wave_end && !boss::pending(s) && s.boss.is_none() {
        s.spawns.clear();
        s.pests.clear();
    }
    // Событие, которое ещё не сработало, держит волну открытой (в харде волну держит таймер).
    let event_waiting = !s.timed() && s.wave_event.is_some_and(|e| e.stage < 2);
    if s.spawns.is_empty() && s.pests.is_empty() && !boss::pending(s) && !event_waiting && (!s.timed() || s.tick >= s.wave_end) {
        collect_all(s, ev);
        end_boosts(s);
        // Невыбранные усиления не пропадают молча: каждое превращается в пыль.
        let lapsed = u32::from(!s.boost_offer.is_empty()) + u32::from(s.boost_queued);
        s.boost_offer.clear();
        s.boost_queued = 0;
        if lapsed > 0 {
            let dust = lapsed as i32 * BOOST_LAPSE_DUST;
            s.dust += dust;
            s.dust_earned += dust;
            ev.push(Event::BoostLapsed { count: lapsed as u8, dust });
        }
        let cleared = s.wave;
        // Оценка: три условия, по звезде за каждое.
        let flags = [s.work.hp >= s.stat_start_hp, s.stat_streak >= RATING_STREAK, s.stat_falls == 0];
        let stars = flags.iter().filter(|f| **f).count() as u8;
        s.ratings.push(stars);
        ev.push(Event::WaveRated { wave: cleared, stars, flags });
        let mut dust = s.balance.wave_dust(cleared);
        if s.timed() {
            dust = dust * s.balance.hard.dust_percent / 100;
        }
        coop::credit_each(s, dust);
        s.shots.clear();
        s.puddles.clear();
        s.wave += 1;
        ev.push(Event::WaveCleared { wave: cleared, dust });
        if s.wave >= s.waves {
            s.phase = Phase::Won;
            ev.push(Event::Won);
        } else {
            s.phase = Phase::Ready;
            let l = &s.balance.lands;
            let extra_lands = if s.players.is_empty() { i32::from(s.mods.extra_lands) } else { s.players.iter().map(|e| i32::from(e.mods.extra_lands)).sum() };
            let more = l.picks_per_wave + l.picks_boss_bonus * i32::from(boss_wave(s, cleared)) + extra_lands;
            s.land_picks = (i32::from(s.land_picks) + more).clamp(0, l.picks_max.max(0)) as u8;
            if s.players.is_empty() {
                for f in &mut s.squad {
                    f.points = f.points.saturating_add(1 + s.extra_points);
                    f.retaken = false;
                }
                s.more_used = 0;
                let every = s.balance.upgrades.free_every.clamp(1, 255) as u8;
                if (cleared + 1) % every == 0 {
                    s.free_points = s.free_points.saturating_add(1);
                }
                for i in 0..s.squad.len() {
                    roll_menu(s, i, &[]);
                }
            } else {
                // Совместная партия: каждому месту — свои очки, своё предложение и свой «Магазин».
                for k in 0..s.players.len() {
                    coop::with_seat(s, k, |s| {
                        let extra = s.extra_points;
                        let f = &mut s.squad[k];
                        f.points = f.points.saturating_add(1 + extra);
                        f.retaken = false;
                        s.more_used = 0;
                        let every = s.balance.upgrades.free_every.clamp(1, 255) as u8;
                        if (cleared + 1) % every == 0 {
                            s.free_points = s.free_points.saturating_add(1);
                        }
                        roll_menu(s, k, &[]);
                        s.offer = roll_offer(s);
                        s.shop = roll_shop(s);
                    });
                    s.players[k].gifted_wave = 0;
                }
            }
            if s.players.is_empty() {
                s.offer = roll_offer(s);
                s.shop = roll_shop(s);
            }
        }
    }
}

/// Награды, которые сейчас вообще можно предложить: что-то даёт, не убрано.
/// Починка — если работа ранена, «быстрее» — пока не дошло до предела; вылечить
/// — если кто-то ранен; земля — пока не набран предел.
fn reward_pool(s: &State) -> Vec<Reward> {
    REWARDS
        .into_iter()
        .chain(REWARDS_MORE)
        .filter(|r| !s.banned_rewards.contains(r))
        .filter(|r| match r {
            Reward::Repair => s.work.hp < s.work.max_hp || s.work.fire > 0,
            Reward::Quicker => i32::from(s.quick) < s.balance.rewards.quick_max,
            Reward::Mending => s.squad.iter().any(|f| f.fallen || f.hp < f.max_hp),
            Reward::LandPick => i32::from(s.land_picks) < s.balance.lands.picks_max,
            _ => true,
        })
        .collect()
}

/// Вынуть из `pool` до `size` вариантов по зерну `seed`. Сначала — не из
/// `avoid` (что уже показано), и только если их не хватает, добирает из него.
fn draw<T: Copy + PartialEq>(mut pool: Vec<T>, size: usize, seed: &mut u64, avoid: &[T]) -> Vec<T> {
    let (mut fresh, old): (Vec<T>, Vec<T>) = pool.drain(..).partition(|x| !avoid.contains(x));
    let mut out = Vec::new();
    while out.len() < size && !fresh.is_empty() {
        let i = (rng::next(seed) % fresh.len() as u64) as usize;
        out.push(fresh.remove(i));
    }
    let mut old = old;
    while out.len() < size && !old.is_empty() {
        let i = (rng::next(seed) % old.len() as u64) as usize;
        out.push(old.remove(i));
    }
    out
}

/// Три разные награды из зерна партии.
fn roll_offer(s: &mut State) -> Vec<Reward> {
    let (pool, size) = (reward_pool(s), s.balance.rewards.offer_size.max(1) as usize);
    draw(pool, size, &mut s.seed, &[])
}

/// Зерно «Других вариантов»: заводится из зерна партии при первом использовании
/// и дальше идёт своим ходом.
fn offer_rng(s: &mut State) -> u64 {
    if s.offer_seed == 0 {
        // Место 0 берёт то же зерно, что одиночная партия; остальные — своё.
        let mix = s.seat.map_or(0, |k| u64::from(k).wrapping_mul(0x9E37_79B9_7F4A_7C15));
        s.offer_seed = s.seed ^ 0x5F37_59DF_5F37_59DF ^ mix | 1;
    }
    s.offer_seed
}

fn item_open(s: &State, item: Item) -> bool {
    !item.locked() || s.unlocked_items.contains(&item)
}

/// Можно ли сейчас поставить землю на клетку: тот же ответ, что даст
/// [`Command::Place`] (без проверки пыли и открытости вида).
pub fn can_place(s: &State, cx: i32, cy: i32) -> bool {
    s.land_picks > 0 && ground::can_place(s.room, &s.lands, cx, cy, s.balance.lands.lands_max)
}

pub fn land_open(s: &State, land: LandKind) -> bool {
    !land.locked() || s.unlocked_lands.contains(&land)
}

/// Сколько раз предмет уже куплен.
pub fn owned(s: &State, item: Item) -> u8 {
    s.bought.iter().filter(|&&b| b == item).count() as u8
}

/// Предметы «Магазина», которые сейчас можно предложить: открытые, не купленные
/// до предела, не убранные.
fn shop_pool(s: &State) -> Vec<Item> {
    let stack_max = s.balance.economy.stack_max.clamp(0, 255) as u8;
    // На двоих и троих героя и помощников нет: у каждого места своя карта, такие предметы пропали бы зря.
    let crowd = s.players.len() >= 2;
    shop::ALL
        .into_iter()
        .filter(|&i| !(crowd && matches!(i, Item::HeroSpeed | Item::HeroHealth | Item::HelperReach | Item::HelperArmor)))
        .filter(|&i| item_open(s, i) && owned(s, i) < stack_max && !s.banned_items.contains(&i))
        .collect()
}

/// Четыре разных предмета из открытых и не купленных до предела.
fn roll_shop(s: &mut State) -> Vec<Item> {
    let (pool, size) = (shop_pool(s), s.balance.economy.offer_size.max(1) as usize);
    draw(pool, size, &mut s.seed, &[])
}

// ── Между волнами ───────────────────────────────────────────────────────

/// Что игрок делает между волнами. Каждая команда проверяется здесь же: сервер
/// применяет тот же код и сам решает, можно ли.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "type")]
pub enum Command {
    /// Взять награду из трёх.
    Reward { index: u8 },
    /// Купить предмет «Магазина» по номеру в предложенных.
    Buy { index: u8 },
    /// Вылечить отряд полностью.
    Heal,
    /// Починить работу.
    Repair,
    /// Поставить другую карту на место помощника.
    Replace { slot: u8, card: Member },
    /// Вернуть последнее взятое улучшение: очко возвращается, цена растёт.
    /// Раз на карту в паузе между волнами.
    Retake { slot: u8 },
    /// Поставить землю на клетку.
    Place { land: LandKind, cx: u8, cy: u8 },
    /// Взять улучшение из предложения карты.
    Pick { slot: u8, index: u8 },
    /// Очко карты на любое открытое улучшение (пока `upgrades.pickAny` не ноль).
    Take { slot: u8, up: upgrades::Up },
    /// Свободное очко отряда на любое открытое улучшение карты.
    Free { slot: u8, up: upgrades::Up },
    /// Заново подобрать улучшения карты за пыль (цена как у «Других вариантов»).
    MoreUpgrades { slot: u8 },
    /// Убрать показанное улучшение из предложений карты до конца партии; место
    /// занимает другое. Считается в тот же предел, что «Убрать вариант».
    RemoveUpgrade { slot: u8, index: u8 },
    /// Заново подобрать награды или предметы «Магазина» за пыль. Каждое
    /// следующее нажатие в паузе дороже.
    MoreOptions { of: OfferKind },
    /// Убрать показанный вариант: он не выпадет до конца партии. Место
    /// занимает другой.
    Remove { of: OfferKind, index: u8 },
    /// Продать купленный предмет (номер в `bought`) за часть цены.
    Sell { index: u8 },
    /// Купить оружие картой `slot` (`weapons::buy`).
    /// `replace` — номер найденного оружия в слотах, которое продаётся ради этой покупки (слотов нет или то же оружие уже найдено).
    BuyWeapon {
        kind: weapons::WeaponKind,
        slot: u8,
        #[serde(default)]
        replace: Option<u8>,
    },
    /// Продать купленное оружие картой `slot` под номером `index` в её слотах.
    SellWeapon { slot: u8, index: u8 },
    /// Выбросить найденное оружие между волнами: слот свободен, пыль не возвращается.
    DiscardWeapon { slot: u8, index: u8 },
    /// Совместная партия: передать пыль другому месту (только между волнами).
    Gift { to: u8, amount: i32 },
}

/// Почему команда не прошла: слово для страницы и сервера.
pub type Refusal = &'static str;

pub fn repair_price(s: &State) -> i32 {
    s.balance.economy.repair_price + s.balance.economy.repair_step * i32::from(s.repairs)
}

fn pay(s: &mut State, price: i32) -> Result<(), Refusal> {
    if s.dust < price {
        return Err("noDust");
    }
    s.dust -= price;
    Ok(())
}

/// Новый уровень обороны карты посреди партии (сервер начислил опыт за
/// волну): ступени этого уровня открываются сразу, числа пересчитываются.
/// Уровень только растёт.
pub fn level_up(s: &mut State, slot: u8, level: u8) {
    let m = coop::owner_mods(&s.mods, &s.players, s.seat, usize::from(slot)).clone();
    let (q, b) = (coop::owner_quick(s.quick, &s.players, s.seat, usize::from(slot)), s.balance.clone());
    if let Some(f) = s.squad.get_mut(slot as usize) {
        let level = level.clamp(1, level::LEVEL_MAX);
        if level > f.card.level {
            f.card.level = level;
            refit(f, &m, q, &b);
        }
    }
    sync_team(s);
}

fn refit_all(s: &mut State) {
    let b = s.balance.clone();
    for i in 0..s.squad.len() {
        let m = coop::owner_mods(&s.mods, &s.players, s.seat, i).clone();
        let q = coop::owner_quick(s.quick, &s.players, s.seat, i);
        refit(&mut s.squad[i], &m, q, &b);
    }
}

/// Применить команду между волнами. Вне фазы `Ready` и при нехватке пыли —
/// отказ, состояние не меняется.
pub fn command(mut s: State, cmd: &Command) -> Result<(State, Vec<Event>), Refusal> {
    if s.phase != Phase::Ready {
        return Err("notBetweenWaves");
    }
    let ev = match cmd {
        Command::Reward { index } => {
            let Some(&reward) = s.offer.get(*index as usize) else { return Err("noSuchReward") };
            let r = s.balance.rewards.clone();
            match reward {
                Reward::Repair => {
                    s.work.hp = (s.work.hp + r.repair).min(s.work.max_hp);
                    s.work.fire = 0;
                }
                Reward::Quicker => s.quick += 1,
                Reward::Damage => s.mods.all_hit += r.damage,
                Reward::Armor => s.mods.all_armor += r.armor,
                Reward::Health => s.mods.all_health += r.health,
                Reward::Reach => s.mods.all_reach += r.reach,
                Reward::Speed => s.mods.all_speed += r.speed,
                Reward::Mending => {
                    for f in s.squad.iter_mut().filter(|f| s.seat.is_none_or(|k| f.slot == k)) {
                        f.fallen = false;
                        f.hp = f.max_hp;
                    }
                }
                Reward::Insight => {
                    for f in s.squad.iter_mut().filter(|f| s.seat.is_none_or(|k| f.slot == k)) {
                        f.points = f.points.saturating_add(1);
                    }
                }
                Reward::LandPick => {
                    s.land_picks = (i32::from(s.land_picks) + 1).clamp(0, s.balance.lands.picks_max.max(0)) as u8;
                }
                Reward::WorkArmor => s.work.armor += 1,
                Reward::WorkShield => s.mods.work_shield += s.balance.items.work_shield as u16,
            }
            s.offer.clear();
            s.rewards.push(reward);
            refit_all(&mut s);
            vec![Event::RewardTaken { reward }]
        }
        Command::Buy { index } => {
            let Some(&item) = s.shop.get(*index as usize) else { return Err("noSuchItem") };
            let price = s.balance.price(item);
            pay(&mut s, price)?;
            s.shop.remove(*index as usize);
            s.bought.push(item);
            buy(&mut s, item);
            refit_all(&mut s);
            vec![Event::Bought { item, price }]
        }
        Command::Pick { slot, index } => {
            let (m, q, bal) = (s.mods.clone(), s.quick, s.balance.clone());
            let Some(f) = s.squad.get_mut(*slot as usize) else { return Err("noSuchCard") };
            if f.points == 0 {
                return Err("noPoints");
            }
            let Some(&up) = f.menu.get(*index as usize) else { return Err("noSuchUpgrade") };
            f.ups.push(up);
            f.points -= 1;
            f.menu.clear();
            refit(f, &m, q, &bal);
            let rank = upgrades::rank_of(&f.ups, up);
            work_up(&mut s, up, 1);
            if s.squad[*slot as usize].points > 0 {
                roll_menu(&mut s, *slot as usize, &[]);
            }
            vec![Event::Picked { slot: *slot, up, rank }]
        }
        Command::Take { slot, up } => {
            let (m, q, bal) = (s.mods.clone(), s.quick, s.balance.clone());
            if bal.upgrades.pick_any == 0 {
                return Err("pickFromOffer");
            }
            let Some(f) = s.squad.get(*slot as usize) else { return Err("noSuchCard") };
            if f.points == 0 {
                return Err("noPoints");
            }
            if !upgrades_open(&s, *slot as usize).contains(up) {
                return Err("upgradeClosed");
            }
            let f = &mut s.squad[*slot as usize];
            f.ups.push(*up);
            f.points -= 1;
            f.menu.clear();
            refit(f, &m, q, &bal);
            let rank = upgrades::rank_of(&f.ups, *up);
            work_up(&mut s, *up, 1);
            vec![Event::Picked { slot: *slot, up: *up, rank }]
        }
        Command::Free { slot, up } => {
            let (m, q, bal) = (s.mods.clone(), s.quick, s.balance.clone());
            if s.free_points == 0 {
                return Err("noFreePoints");
            }
            if !upgrades_open(&s, *slot as usize).contains(up) {
                return Err("upgradeClosed");
            }
            let f = &mut s.squad[*slot as usize];
            f.ups.push(*up);
            // Предложение карты пересобирается: взятое могло в нём стоять.
            let rank = upgrades::rank_of(&f.ups, *up);
            refit(f, &m, q, &bal);
            work_up(&mut s, *up, 1);
            s.free_points -= 1;
            if !s.squad[*slot as usize].menu.is_empty() {
                roll_menu(&mut s, *slot as usize, &[]);
            }
            vec![Event::Picked { slot: *slot, up: *up, rank }]
        }
        Command::MoreUpgrades { slot } => {
            let ef = s.balance.effects.clone();
            let price = ef.more_price + ef.more_step * i32::from(s.more_used);
            let Some(f) = s.squad.get(*slot as usize) else { return Err("noSuchCard") };
            if f.menu.is_empty() {
                return Err("nothingToChange");
            }
            pay(&mut s, price)?;
            let shown = s.squad[*slot as usize].menu.clone();
            roll_menu(&mut s, *slot as usize, &shown);
            s.more_used = s.more_used.saturating_add(1);
            vec![Event::MoreOptions { of: OfferKind::Rewards, price }]
        }
        Command::MoreOptions { of } => {
            let ef = s.balance.effects.clone();
            let price = ef.more_price + ef.more_step * i32::from(s.more_used);
            match of {
                OfferKind::Rewards if s.offer.is_empty() => return Err("nothingToChange"),
                _ => {}
            }
            pay(&mut s, price)?;
            let mut seed = offer_rng(&mut s);
            match of {
                OfferKind::Rewards => {
                    let (pool, size) = (reward_pool(&s), s.balance.rewards.offer_size.max(1) as usize);
                    s.offer = draw(pool, size, &mut seed, &s.offer.clone());
                }
                OfferKind::Shop => {
                    let (pool, size) = (shop_pool(&s), s.balance.economy.offer_size.max(1) as usize);
                    s.shop = draw(pool, size, &mut seed, &s.shop.clone());
                }
            }
            s.offer_seed = seed;
            s.more_used = s.more_used.saturating_add(1);
            vec![Event::MoreOptions { of: *of, price }]
        }
        Command::RemoveUpgrade { slot, index } => {
            if banned_total(&s) as i32 >= s.balance.effects.remove_max {
                return Err("removeMax");
            }
            let Some(f) = s.squad.get(*slot as usize) else { return Err("noSuchCard") };
            let Some(&gone) = f.menu.get(*index as usize) else { return Err("noSuchUpgrade") };
            let slot_i = *slot as usize;
            s.squad[slot_i].banned.push(gone);
            s.squad[slot_i].menu.remove(*index as usize);
            // Одно новое на место убранного: не показанное и не убранное.
            let shown = s.squad[slot_i].menu.clone();
            let banned = s.squad[slot_i].banned.clone();
            let pool: Vec<upgrades::Up> = upgrades_open(&s, slot_i).into_iter().filter(|u| !shown.contains(u) && !banned.contains(u)).collect();
            if !pool.is_empty() {
                let mut seed = offer_rng(&mut s);
                let i = (rng::next(&mut seed) % pool.len() as u64) as usize;
                s.offer_seed = seed;
                s.squad[slot_i].menu.push(pool[i]);
            }
            vec![Event::RemovedUpgrade { slot: *slot, up: gone }]
        }
        Command::Remove { of, index } => {
            let banned = banned_total(&s);
            if banned as i32 >= s.balance.effects.remove_max {
                return Err("removeMax");
            }
            let i = *index as usize;
            let mut seed = offer_rng(&mut s);
            match of {
                OfferKind::Rewards => {
                    if i >= s.offer.len() {
                        return Err("noSuchReward");
                    }
                    let gone = s.offer.remove(i);
                    s.banned_rewards.push(gone);
                    let shown = s.offer.clone();
                    let more = draw(reward_pool(&s), 1, &mut seed, &shown);
                    s.offer.extend(more.into_iter().filter(|r| !shown.contains(r)));
                }
                OfferKind::Shop => {
                    if i >= s.shop.len() {
                        return Err("noSuchItem");
                    }
                    let gone = s.shop.remove(i);
                    s.banned_items.push(gone);
                    let shown = s.shop.clone();
                    let more = draw(shop_pool(&s), 1, &mut seed, &shown);
                    s.shop.extend(more.into_iter().filter(|r| !shown.contains(r)));
                }
            }
            s.offer_seed = seed;
            vec![Event::Removed { of: *of, index: *index }]
        }
        Command::Sell { index } => {
            let Some(&item) = s.bought.get(*index as usize) else { return Err("noSuchItem") };
            if matches!(item, Item::WorkArmor | Item::ExtraLand) {
                return Err("cannotSell");
            }
            let refund = s.balance.price(item) * s.balance.effects.sell_percent.clamp(0, 100) / 100;
            s.bought.remove(*index as usize);
            unbuy(&mut s, item);
            s.dust += refund;
            refit_all(&mut s);
            vec![Event::Sold { item, refund }]
        }
        Command::BuyWeapon { kind, slot, replace } => weapons::buy(&mut s, *kind, *slot, *replace)?,
        Command::DiscardWeapon { slot, index } => weapons::discard(&mut s, *slot, *index)?,
        Command::SellWeapon { slot, index } => weapons::sell(&mut s, *slot, *index)?,
        Command::Gift { .. } => return Err("coopOnly"),
        Command::Heal => {
            let mine = |f: &&Fighter| s.seat.is_none_or(|k| f.slot == k);
            if s.squad.iter().filter(mine).all(|f| !f.fallen && f.hp >= f.max_hp) {
                return Err("nobodyHurt");
            }
            let price = s.balance.economy.heal_price;
            pay(&mut s, price)?;
            for f in s.squad.iter_mut().filter(|f| s.seat.is_none_or(|k| f.slot == k)) {
                f.fallen = false;
                f.hp = f.max_hp;
            }
            vec![Event::SquadHealed { price }]
        }
        Command::Repair => {
            if s.work.hp >= s.work.max_hp && s.work.fire == 0 {
                return Err("workWhole");
            }
            let price = repair_price(&s);
            pay(&mut s, price)?;
            let before = s.work.hp;
            s.work.hp = (s.work.hp + s.balance.economy.repair_amount).min(s.work.max_hp);
            s.work.fire = 0;
            s.repairs += 1;
            vec![Event::Repaired { amount: s.work.hp - before, price }]
        }
        Command::Replace { slot, card } => {
            if *slot == 0 || *slot as usize >= s.squad.len() {
                return Err("onlyHelpers");
            }
            let price = s.balance.economy.replace_price;
            pay(&mut s, price)?;
            let bal = s.balance.clone();
            let mut c = card.clone();
            c.level = c.level.clamp(1, level::LEVEL_MAX);
            let points = s.squad[*slot as usize].points;
            let mut f = fighter(s.room, *slot, c, &s.mods, s.quick, &bal);
            f.points = points;
            // Убранные улучшения остаются убранными: иначе замена помощника обнуляла бы предел
            // «Убрать вариант» (не больше `remove_max` за партию) и убранное возвращалось бы.
            f.banned = s.squad[*slot as usize].banned.clone();
            // Оружие остаётся у места: помощник ушёл, а слоты и купленное — нет.
            f.weapons = std::mem::take(&mut s.squad[*slot as usize].weapons);
            refit(&mut f, &s.mods, s.quick, &bal);
            s.squad[*slot as usize] = f;
            weapons::fit_slots(&mut s, *slot);
            if !s.squad[*slot as usize].banned.is_empty() && !s.squad[*slot as usize].menu.is_empty() {
                roll_menu(&mut s, *slot as usize, &[]);
            }
            vec![Event::Replaced { slot: *slot, price }]
        }
        Command::Retake { slot } => {
            let (m, q, bal) = (s.mods.clone(), s.quick, s.balance.clone());
            let price = bal.effects.retake_price + bal.effects.retake_step * i32::from(s.retakes);
            let Some(f) = s.squad.get(*slot as usize) else { return Err("noSuchCard") };
            if f.ups.is_empty() {
                return Err("nothingToTake");
            }
            if f.retaken {
                return Err("retakenAlready");
            }
            if s.dust < price {
                return Err("noDust");
            }
            s.dust -= price;
            let f = &mut s.squad[*slot as usize];
            let gone = f.ups.pop();
            f.points = f.points.saturating_add(1);
            f.retaken = true;
            refit(f, &m, q, &bal);
            if let Some(up) = gone {
                work_up(&mut s, up, -1);
            }
            s.retakes = s.retakes.saturating_add(1);
            if s.squad[*slot as usize].menu.is_empty() {
                roll_menu(&mut s, *slot as usize, &[]);
            }
            vec![Event::Retaken { slot: *slot, price }]
        }
        Command::Place { land, cx, cy } => {
            if s.land_picks == 0 {
                return Err("noLandPicks");
            }
            if !land_open(&s, *land) {
                return Err("landClosed");
            }
            if !ground::can_place(s.room, &s.lands, i32::from(*cx), i32::from(*cy), s.balance.lands.lands_max) {
                return Err("cellTaken");
            }
            let id = s.next_id;
            s.next_id += 1;
            let (hp, uses) = match land {
                LandKind::Lamp => (s.balance.lands.lamp_hp, 0),
                LandKind::Mousetrap => (0, s.balance.lands.trap_uses.clamp(0, 255) as u8),
                _ => (0, 0),
            };
            s.lands.push(Land { id, kind: *land, cx: *cx, cy: *cy, hp, uses, ready: 0 });
            s.land_picks -= 1;
            vec![Event::Placed { land: *land, cx: *cx, cy: *cy }]
        }
    };
    // Ступень следов следует за здоровьем и после починки.
    s.work.marks = marks_for(s.work.hp, s.work.max_hp);
    sync_team(&mut s);
    Ok((s, ev))
}

fn buy(s: &mut State, item: Item) {
    let it = s.balance.items.clone();
    let max = s.balance.lands.picks_max.max(0);
    let m = &mut s.mods;
    match item {
        Item::ArmorAll => m.all_armor += it.armor_all,
        Item::HealthAll => m.all_health += it.health_all,
        Item::DamageAll => m.all_hit += it.damage_all,
        Item::HelperReach => m.helper_reach += it.helper_reach,
        Item::HelperArmor => m.helper_armor += it.helper_armor,
        Item::HeroSpeed => m.hero_speed += it.hero_speed,
        Item::HeroHealth => m.hero_health += it.hero_health,
        Item::WorkShield => m.work_shield += it.work_shield as u16,
        Item::WorkArmor => s.work.armor += it.work_armor,
        Item::StillGuard => m.still_guard += it.still_guard,
        Item::ShieldLonger => m.shield_extra += it.shield_longer as u16,
        Item::HealMore => m.heal_percent += it.heal_more,
        Item::AreaWider => m.area_extra += it.area_wider,
        Item::SlowLonger => m.slow_extra += it.slow_longer as u16,
        Item::Quicker => m.quick_items += 1,
        Item::ExtraLand => {
            m.extra_lands += it.extra_land as u8;
            s.land_picks = (i32::from(s.land_picks) + it.extra_land).clamp(0, max) as u8;
        }
        Item::MothNet => m.vs_moth += it.moth_net,
        Item::MouseBane => m.vs_mouse += it.mouse_bane,
        Item::Sponge => m.vs_damp += it.sponge,
        Item::Curtain => m.beam_slow += it.curtain,
        Item::CatBell => m.cat_slow += it.cat_bell,
        Item::Thorns => m.thorns += it.thorns,
        Item::DustMagnet => m.dust_per_kill += it.dust_magnet,
        Item::Pierce => m.pierce += it.pierce as u8,
    }
}

/// Снять действие предмета (обратное `buy`). Предметы, меняющие не только
/// числа (`WorkArmor`, `ExtraLand`), не продаются и сюда не попадают.
fn unbuy(s: &mut State, item: Item) {
    let it = s.balance.items.clone();
    let m = &mut s.mods;
    match item {
        Item::ArmorAll => m.all_armor -= it.armor_all,
        Item::HealthAll => m.all_health -= it.health_all,
        Item::DamageAll => m.all_hit -= it.damage_all,
        Item::HelperReach => m.helper_reach -= it.helper_reach,
        Item::HelperArmor => m.helper_armor -= it.helper_armor,
        Item::HeroSpeed => m.hero_speed -= it.hero_speed,
        Item::HeroHealth => m.hero_health -= it.hero_health,
        Item::WorkShield => m.work_shield = m.work_shield.saturating_sub(it.work_shield as u16),
        Item::StillGuard => m.still_guard -= it.still_guard,
        Item::ShieldLonger => m.shield_extra = m.shield_extra.saturating_sub(it.shield_longer as u16),
        Item::HealMore => m.heal_percent -= it.heal_more,
        Item::AreaWider => m.area_extra -= it.area_wider,
        Item::SlowLonger => m.slow_extra = m.slow_extra.saturating_sub(it.slow_longer as u16),
        Item::Quicker => m.quick_items = m.quick_items.saturating_sub(1),
        Item::MothNet => m.vs_moth -= it.moth_net,
        Item::MouseBane => m.vs_mouse -= it.mouse_bane,
        Item::Sponge => m.vs_damp -= it.sponge,
        Item::Curtain => m.beam_slow -= it.curtain,
        Item::CatBell => m.cat_slow -= it.cat_bell,
        Item::Thorns => m.thorns -= it.thorns,
        Item::DustMagnet => m.dust_per_kill -= it.dust_magnet,
        Item::Pierce => m.pierce = m.pierce.saturating_sub(it.pierce as u8),
        Item::WorkArmor | Item::ExtraLand => {}
    }
}

/// Взять награду `index` из предложенных (прежнее имя; то же, что
/// [`Command::Reward`]). Вне выбора ничего не меняет.
pub fn choose_reward(s: State, index: usize) -> (State, Vec<Event>) {
    let before = s.clone();
    command(s, &Command::Reward { index: index as u8 }).unwrap_or((before, Vec::new()))
}

/// Кто выйдет в волне и откуда: для показа следующей волны.
pub fn preview(s: &State, wave: u8) -> Vec<waves::Group> {
    wave_groups(s, wave)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn isqrt_exact() {
        for n in [0i64, 1, 2, 3, 4, 15, 16, 17, 99_999_999, 1 << 40] {
            let r = isqrt(n);
            assert!(r * r <= n && (r + 1) * (r + 1) > n, "{n}");
        }
    }

    #[test]
    fn marks_by_share() {
        assert_eq!(marks_for(100, 100), 0);
        assert_eq!(marks_for(75, 100), 1);
        assert_eq!(marks_for(50, 100), 2);
        assert_eq!(marks_for(25, 100), 3);
        assert_eq!(marks_for(0, 100), 3);
    }

    #[test]
    fn segment_distance() {
        assert_eq!(segment_dist2(0, 5, -10, 0, 10, 0), 25);
        assert_eq!(segment_dist2(20, 0, -10, 0, 10, 0), 100);
    }
}

/// Пересчитать то, что отряд даёт сам себе: бонусы за состав. Вызывается в конце
/// каждой команды между волнами и после нового уровня. Числа карт
/// пересчитываются, только если что-то изменилось.
pub fn sync_team(s: &mut State) {
    let cards: Vec<&card::CardStats> = s.squad.iter().map(|f| &f.card.stats).collect();
    let bonuses = team::active(&cards);
    let teams: Vec<team::Team> = (0..s.squad.len() as u8).map(|i| team::team_of(i, &bonuses, &s.balance)).collect();
    let same = s.bonuses == bonuses && s.squad.iter().zip(&teams).all(|(f, t)| f.team == *t);
    if same {
        return;
    }
    s.bonuses = bonuses;
    for (f, t) in s.squad.iter_mut().zip(teams) {
        f.team = t;
    }
    refit_all(s);
}

/// Улучшения, которые карта `slot` может взять сейчас.
pub fn upgrades_open(s: &State, slot: usize) -> Vec<upgrades::Up> {
    let Some(f) = s.squad.get(slot) else { return Vec::new() };
    let u = &s.balance.upgrades;
    upgrades::available(&f.actions, f.card.level, &f.ups, u.combo_need.clamp(1, 255) as u8, u.rank_max.clamp(1, 255) as u8, u.chain_order > 0)
}

/// Сколько вариантов уже убрано за партию: награды, предметы «Магазина» и улучшения.
pub fn banned_total(s: &State) -> usize {
    s.banned_rewards.len() + s.banned_items.len() + s.squad.iter().map(|f| f.banned.len()).sum::<usize>()
}

/// Подобрать карте `slot` улучшения на выбор. Зерно — отдельное зерно
/// предложений, чтобы не сдвигать случай внутри волны.
fn roll_menu(s: &mut State, slot: usize, avoid: &[upgrades::Up]) {
    let banned = s.squad[slot].banned.clone();
    let open: Vec<upgrades::Up> = upgrades_open(s, slot).into_iter().filter(|u| !banned.contains(u)).collect();
    let mut seed = offer_rng(s);
    let size = s.balance.upgrades.menu_size.clamp(1, 8) as usize;
    let menu = upgrades::menu(&open, &s.squad[slot].ups, avoid, size, &mut seed);
    s.offer_seed = seed;
    s.squad[slot].menu = menu;
}

/// Улучшения «Здоровье работы» и «Броня работы»: меняют работу.
/// `dir` — 1 при взятии, −1 при снятии: те же числа, поэтому ничего не накапливается.
fn work_up(s: &mut State, up: upgrades::Up, dir: i32) {
    let g = s.balance.upgrades.clone();
    match up {
        upgrades::Up::Health => {
            let delta = s.work_base.max(1) * g.gen_health / 100 * dir;
            s.work.max_hp = (s.work.max_hp + delta).max(1);
            s.work.hp = (s.work.hp + delta).clamp(1, s.work.max_hp);
        }
        upgrades::Up::Armor => s.work.armor = (s.work.armor + g.gen_armor * dir).max(0),
        _ => {}
    }
}
