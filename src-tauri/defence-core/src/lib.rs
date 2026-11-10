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

pub mod balance;
mod balance_calc;
pub mod boss;
pub mod bot;
pub mod card;
pub mod condition;
pub mod ground;
pub mod replay;
pub mod rng;
pub mod shop;
pub mod stats;
pub mod team;
pub mod tree;
pub mod upgrades;
pub mod waves;

use serde::{Deserialize, Serialize};

use ground::{Land, LandKind};
use shop::{Item, Mods};
use tree::{Finishes, Fx, Tree, Upgrade};

pub const STEPS_PER_SECOND: u32 = 30;
/// Комната: 16 × 10 клеток.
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PestKind {
    Mouse,
    Moth,
    /// Сырость: медленная, идёт к работе, оставляет мокрые пятна.
    Damp,
    /// Луч солнца: не убивается, гаснет, когда на линии до работы стоит карта.
    Sunbeam,
    Cat,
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
/// Добавляются к наградам, когда в отряде есть карта с деревом версии 2.
const REWARDS_V2: [Reward; 5] =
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
    /// Бит вида вредителя в маске (`Mods::danger_mask`).
    pub fn bit(self) -> u16 {
        1 << (self as u16)
    }

    /// Летит: не толкается с остальными, ширмы и ленту не замечает.
    pub fn flies(self) -> bool {
        matches!(self, PestKind::Moth | PestKind::Sunbeam | PestKind::SunBoss | PestKind::FireBeam)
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

/// Карта отряда: показатели с полки, уровень обороны и дерево. Дерева нет —
/// берётся черновик ([`tree::draft`]).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Member {
    #[serde(flatten)]
    pub stats: card::CardStats,
    #[serde(default)]
    pub level: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tree: Option<Tree>,
    /// Два финала четвёртой ступени каждой ветки. Есть — дерево версии 2
    /// (эффекты способностей, выбор финала, свои пороги ступеней); нет — как
    /// раньше.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finishes: Option<Finishes>,
    /// Улучшения версии 3 (`upgrades.rs`): пул вместо дерева.
    #[serde(default, skip_serializing_if = "is_false")]
    pub pool: bool,
}

impl From<card::CardStats> for Member {
    fn from(stats: card::CardStats) -> Self {
        Member { stats, level: 1, tree: None, finishes: None, pool: false }
    }
}

impl Member {
    /// Карта с деревом версии 2: черновик по способностям карты.
    pub fn v2(stats: card::CardStats, level: u8) -> Self {
        let (tree, finishes) = tree::draft2(&stats);
        Member { stats, level, tree: Some(tree), finishes: Some(finishes), pool: false }
    }

    pub fn is_v2(&self) -> bool {
        self.finishes.is_some()
    }

    /// Карта с улучшениями версии 3.
    pub fn v3(stats: card::CardStats, level: u8) -> Self {
        Member { stats, level, tree: None, finishes: None, pool: true }
    }

    pub fn is_v3(&self) -> bool {
        self.pool
    }

    pub fn tree(&self) -> Tree {
        self.tree.unwrap_or_else(|| tree::draft(&self.stats))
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
    /// Ступень «Тяжёлый».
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
    /// Числа режима из админки. Нет — числа по умолчанию (те же, что были
    /// зашиты в движок).
    #[serde(default)]
    pub balance: balance::Balance,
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
    /// Карта, из которой собраны числа: по ней они пересчитываются ([`refit`]).
    pub card: Member,
    /// Сколько ступеней взято в каждой ветке дерева в этой партии.
    pub taken: [u8; 3],
    /// Очки дерева, ещё не потраченные.
    pub points: u8,
    /// Сколько общих усилений взято за очки в этой партии.
    #[serde(default)]
    pub boosts: u8,
    /// Откат способностей в процентах от обычного.
    pub cut: [i32; 3],
    /// Сила способностей в процентах.
    pub power: [i32; 3],
    /// Прибавка к броне, пока карта стоит.
    pub guard: i32,
    /// Какой финал взят в каждой ветке: 0 — никакой, 1 или 2 (дерево версии 2).
    #[serde(default, skip_serializing_if = "is_zero3")]
    pub finish: [u8; 3],
    /// Эффекты способностей, которые дают взятые ступени (пересчитывается).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fx: Vec<Fx>,
    /// Очко уже возвращено в этой паузе между волнами.
    #[serde(default, skip_serializing_if = "is_false")]
    pub retaken: bool,
    /// Что добавили бонусы за состав (`team.rs`); пересчитывает `sync_team`.
    #[serde(default, skip_serializing_if = "team::Team::is_zero")]
    pub team: team::Team,
    /// Взятые улучшения версии 3 по порядку взятия; ранг — сколько раз встречается.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ups: Vec<upgrades::Up>,
    /// Улучшения на выбор сейчас (до выбора).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub menu: Vec<upgrades::Up>,
}

fn is_zero3(v: &[u8; 3]) -> bool {
    *v == [0; 3]
}

fn is_false(v: &bool) -> bool {
    !*v
}

impl Fighter {
    pub fn has(&self, fx: Fx) -> bool {
        self.fx.contains(&fx)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "kind", content = "id")]
pub enum Target {
    Work,
    Fighter(u8),
    /// Лампа (номер земли).
    Land(u32),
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
    /// Замедлен эффектом «Замедление»: пока замедлен, получает больше урона.
    #[serde(default, skip_serializing_if = "is_false")]
    pub brittle: bool,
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
    /// Сколько шагов замедляет вредителей там, куда упал (эффект «Бросок»).
    #[serde(default, skip_serializing_if = "is_zero16")]
    pub slow: u16,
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
    /// Номер волны с нуля: идущей или следующей.
    pub wave: u8,
    pub waves: u8,
    pub phase: Phase,
    pub work: Work,
    pub squad: Vec<Fighter>,
    /// Какой картой управляет игрок.
    pub control: u8,
    pub pests: Vec<Pest>,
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
    /// Босс идущей волны, пока он жив (`boss.rs`).
    #[serde(default)]
    pub boss: Option<boss::Boss>,
    /// Босс этой волны уже вышел: волна не кончается, пока он не вышел.
    #[serde(default)]
    pub boss_called: bool,
    /// Какой босс в конце идущей или следующей волны (для расписания на странице).
    #[serde(default)]
    pub boss_next: Option<PestKind>,
    /// Числа, с которыми партия началась (`Setup::balance`, поправленные
    /// «Тяжёлым»). Идущая партия доигрывается с ними, что бы ни сохранил админ.
    #[serde(default, skip_serializing_if = "is_light")]
    pub balance: std::sync::Arc<balance::Balance>,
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
    Spawned { id: u32, pest: PestKind, side: Side },
    /// `ability` — урон способностью, а не обычным ударом.
    Hit { by: Who, to: Who, amount: i32, x: i32, y: i32, ability: bool },
    Healed { slot: u8, amount: i32 },
    /// `dust` — сколько пыли за него.
    PestDown { id: u32, pest: PestKind, x: i32, y: i32, dust: i32 },
    Fell { slot: u8 },
    Switched { slot: u8 },
    Acted { slot: u8, action: Action, x: i32, y: i32 },
    WorkMarked { marks: u8 },
    /// `dust` — пыль за волну, без пыли за вредителей.
    WaveCleared { wave: u8, dust: i32 },
    RewardTaken { reward: Reward },
    Bought { item: Item, price: i32 },
    Upgraded { slot: u8, branch: u8, upgrade: Upgrade },
    Boosted { slot: u8 },
    Finished { slot: u8, branch: u8, upgrade: Upgrade },
    /// Ступень возвращена; `price` — сколько заплачено.
    Retaken { slot: u8, branch: u8, price: i32 },
    /// Взято улучшение версии 3; `rank` — какой теперь у него ранг.
    Picked { slot: u8, up: upgrades::Up, rank: u8 },
    /// «Другие варианты»: список заменён, `price` заплачено.
    MoreOptions { of: OfferKind, price: i32 },
    /// Вариант убран до конца партии.
    Removed { of: OfferKind, index: u8 },
    /// Предмет продан, `refund` возвращено.
    Sold { item: Item, refund: i32 },
    Placed { land: LandKind, cx: u8, cy: u8 },
    Repaired { amount: i32, price: i32 },
    SquadHealed { price: i32 },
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

fn clamp_room(x: i32, y: i32) -> (i32, i32) {
    (x.clamp(EDGE, ROOM_W - EDGE), y.clamp(EDGE, ROOM_H - EDGE))
}

/// Карта не заходит на работу.
fn off_work(x: i32, y: i32) -> (i32, i32) {
    let min = WORK_RADIUS + FIGHTER_RADIUS;
    let d = dist(x, y, CENTER_X, CENTER_Y);
    if d >= min {
        return (x, y);
    }
    if d == 0 {
        return (CENTER_X, CENTER_Y + min);
    }
    let (dx, dy) = toward(CENTER_X, CENTER_Y, x, y, min);
    (CENTER_X + dx, CENTER_Y + dy)
}

/// Где карты стоят в начале волны: герой под работой, помощники по бокам.
pub fn home(slot: u8) -> (i32, i32) {
    match slot {
        0 => (CENTER_X, CENTER_Y + 1800),
        1 => (CENTER_X - 1700, CENTER_Y),
        _ => (CENTER_X + 1700, CENTER_Y),
    }
}

fn on_land(lands: &[Land], x: i32, y: i32, kind: LandKind) -> Option<usize> {
    let (cx, cy) = ground::cell_of(x, y);
    lands.iter().position(|l| l.kind == kind && i32::from(l.cx) == cx && i32::from(l.cy) == cy)
}

// ── Числа карты ─────────────────────────────────────────────────────────

/// Пересчитать числа карты: показатели, уровень обороны, взятые ступени
/// дерева, награды и купленное. Здоровье, которое прибавилось, прибавляется
/// и к нынешнему; потерянное не возвращается.
pub fn refit(f: &mut Fighter, m: &Mods, quick: u8, b: &balance::Balance) {
    let n = card::numbers(b, &f.card.stats);
    let lvl = i32::from(f.card.level.clamp(1, tree::LEVEL_MAX));
    let boosts = i32::from(f.boosts.min(b.rewards.boost_max.clamp(0, 255) as u8));
    let grow = |v: i32| v * (100 + b.heroes.level_growth * (lvl - 1) + b.rewards.boost_percent * boosts) / 100;
    let mut max_hp = grow(n.max_hp);
    let mut hit = grow(n.hit);
    let mut armor = n.armor;
    let mut radius = n.radius;
    let mut speed = n.speed;
    let mut cut = [100; 3];
    let mut power = [100; 3];
    let mut guard = b.heroes.still_armor + m.still_guard;
    let t = f.card.tree();
    let fin = f.card.finishes;
    let team = f.team;
    let ef = &b.effects;
    let mut fx: Vec<Fx> = Vec::new();
    for (bi, branch) in t.iter().enumerate() {
        for (si, up) in branch.iter().take(f.taken[bi].min(tree::STEPS as u8) as usize).enumerate() {
            // Четвёртая ступень дерева версии 2 — один из двух финалов: тот, что взят.
            let up = match (fin, si == tree::STEPS - 1) {
                (Some(fin), true) => match f.finish[bi] {
                    1 | 2 => fin[bi][f.finish[bi] as usize - 1],
                    _ => continue,
                },
                _ => *up,
            };
            match up {
                Upgrade::Fx(x) => fx.push(x),
                Upgrade::Vs => {}
                Upgrade::Hit => hit += b.rewards.tree_hit,
                Upgrade::Health => max_hp += b.rewards.tree_health,
                Upgrade::Armor => armor += b.rewards.tree_armor,
                Upgrade::Reach => radius += b.rewards.tree_reach,
                Upgrade::Speed => speed += b.rewards.tree_speed,
                Upgrade::StillGuard => guard += b.rewards.tree_still_guard,
                Upgrade::Faster(k) => cut[(k as usize).min(2)] -= b.rewards.tree_faster,
                Upgrade::Stronger(k) => power[(k as usize).min(2)] += b.rewards.tree_stronger,
            }
        }
    }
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
    // Улучшения версии 3: общие дают числа сразу, остальные читает `act`.
    for &u in &f.ups {
        let g = &b.upgrades;
        match u {
            upgrades::Up::Hit => hit += g.gen_hit,
            // «Здоровье работы» и «Броня работы» меняют работу, а не карту: `work_up`.
            upgrades::Up::Reach => radius += g.gen_reach,
            upgrades::Up::Speed => speed += g.gen_speed,
            upgrades::Up::Stand => guard += g.gen_stand,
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
    f.fx = fx;
}

fn fighter(slot: u8, mut card: Member, m: &Mods, quick: u8, b: &balance::Balance) -> Fighter {
    // Дерево — в состоянии всегда, черновик тоже: страница показывает ровно
    // то, что применит движок, и не строит черновик сама.
    card.tree = Some(card.tree());
    let (x, y) = home(slot);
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
        card,
        taken: [0; 3],
        points: 0,
        boosts: 0,
        cut: [100; 3],
        power: [100; 3],
        guard: b.heroes.still_armor,
        finish: [0; 3],
        fx: Vec::new(),
        retaken: false,
        team: team::Team::default(),
        ups: Vec::new(),
        menu: Vec::new(),
    };
    refit(&mut f, m, quick, b);
    f
}

// ── Начало ──────────────────────────────────────────────────────────────

pub fn new_game(setup: &Setup) -> State {
    let mods = Mods::default();
    let mut bal = setup.balance.clone().clamped().for_play(setup.hard);
    let squad: Vec<Fighter> = setup
        .squad
        .iter()
        .take(3)
        .enumerate()
        .map(|(i, c)| {
            let mut c = c.clone();
            c.level = c.level.clamp(1, tree::LEVEL_MAX);
            fighter(i as u8, c, &mods, 0, &bal)
        })
        .collect();
    let levels: u32 = squad.iter().map(|f| u32::from(f.card.level)).sum();
    let squad_level = (levels / squad.len().max(1) as u32).max(1) as u8;
    let mut plan = setup.waves.clone().filter(|w| !w.is_empty()).unwrap_or_else(waves::built_in);
    if let Some(limit) = setup.wave_limit {
        plan.truncate(limit.max(1) as usize);
    } else if setup.endless {
        plan = waves::endless(&plan, bal.effects.endless_waves.clamp(1, 60) as usize, bal.effects.endless_count_step);
    }
    let mut work_health = setup.work.health;
    if let Some(c) = setup.condition {
        condition::apply(c, &mut bal, &mut plan, &mut work_health);
    }
    let extra_points = condition::extra_points(setup.condition, &bal);
    let max = work_health.max(1);
    let squad_len = squad.len();
    let mut s = State {
        tick: 0,
        wave: 0,
        waves: plan.len() as u8,
        phase: Phase::Ready,
        work: Work { hp: max, max_hp: max, armor: setup.work.armor.max(0), material: setup.work.material, marks: 0, fire: 0, quench: 0 },
        squad,
        control: 0,
        pests: Vec::new(),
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
        extra_points,
        free_points: 0,
        work_base: max,
        lands: Vec::new(),
        land_picks: bal.lands.picks_start.clamp(0, 255) as u8,
        puddles: Vec::new(),
        work_shield: 0,
        unlocked_items: setup.unlocked_items.clone(),
        unlocked_lands: setup.unlocked_lands.clone(),
        boss: None,
        boss_called: false,
        boss_next: None,
        balance: std::sync::Arc::new(bal),
    };
    if setup.condition.is_some() {
        // Условие поменяло числа после того, как карты построены.
        refit_all(&mut s);
    }
    sync_team(&mut s);
    s
}

/// Расписание волны с учётом ступени «Тяжёлый».
fn wave_groups(s: &State, wave: u8) -> Vec<waves::Group> {
    let groups = s.plan.get(wave as usize).cloned().unwrap_or_default();
    if s.hard { waves::harder(&groups, s.balance.hard.count_percent) } else { groups }
}

/// Начать следующую волну. Павшие встают с половиной здоровья, стоявшие
/// сохраняют своё; все карты возвращаются на свои места; здоровье работы не
/// меняется. Пока награда не взята, волна не начинается.
pub fn begin_wave(mut s: State) -> (State, Vec<Event>) {
    if s.phase != Phase::Ready || !s.offer.is_empty() {
        return (s, Vec::new());
    }
    for f in &mut s.squad {
        let (x, y) = home(f.slot);
        f.x = x;
        f.y = y;
        if f.fallen {
            f.fallen = false;
            f.hp = (f.max_hp * s.balance.heroes.revive_percent / 100).max(1);
        }
        f.ready = [0; 3];
        f.cooldown = 0;
        f.still = 0;
        f.shield = 0;
        f.shield_left = 0;
    }
    s.control = 0;
    s.tick = 0;
    s.pests.clear();
    s.shots.clear();
    s.puddles.clear();
    s.shop.clear();
    s.boss = None;
    s.boss_called = false;
    s.boss_next = boss::kind_for(s.wave);
    s.work_shield = s.mods.work_shield;
    s.spawns = wave_groups(&s, s.wave)
        .iter()
        .flat_map(|g| (0..g.count as u32).map(move |i| Spawn { at: g.at + i * waves::GAP, kind: g.kind, side: g.side, speed: g.speed }))
        .collect();
    s.spawns.sort_by_key(|sp| sp.at);
    s.phase = Phase::Fighting;
    let wave = s.wave;
    (s, vec![Event::WaveBegun { wave }])
}

// ── Шаг ─────────────────────────────────────────────────────────────────

pub fn step(mut s: State, input: &Input) -> (State, Vec<Event>) {
    let mut ev = Vec::new();
    if s.phase != Phase::Fighting {
        return (s, ev);
    }
    s.tick += 1;
    s.work_shield = s.work_shield.saturating_sub(1);

    spawn_due(&mut s, &mut ev);
    boss::call(&mut s, &mut ev);
    boss::act(&mut s, &mut ev);
    play_input(&mut s, input, &mut ev);
    fighters_strike(&mut s, &mut ev);
    move_shots(&mut s, &mut ev);
    pests_act(&mut s, &mut ev);
    ground_acts(&mut s, &mut ev);
    boss::burn(&mut s, input, &mut ev);
    push_apart(&mut s);
    bury(&mut s, &mut ev);
    settle(&mut s, &mut ev);
    stats::tally(&mut s, &ev);

    (s, ev)
}

/// Точка входа вредителя с этой стороны комнаты.
pub(crate) fn entry(seed: &mut u64, side: Side, spread: i32) -> (i32, i32) {
    let off = rng::spread(seed, spread);
    match side {
        Side::Top => (CENTER_X + off, EDGE),
        Side::Bottom => (CENTER_X + off, ROOM_H - EDGE),
        Side::Left => (EDGE, CENTER_Y + off * 3 / 5),
        Side::Right => (ROOM_W - EDGE, CENTER_Y + off * 3 / 5),
    }
}

/// Здоровье вредителя в этой волне: с каждой волной крепче, сильный отряд и
/// ступень «Тяжёлый» прибавляют сверху.
pub(crate) fn scaled_hp(s: &State, kind: PestKind) -> i32 {
    let b = &s.balance;
    let beyond = if s.endless { i32::from(s.wave).saturating_sub(9).max(0) * b.effects.endless_hp_step } else { 0 };
    let growth = 100 + b.growth.wave * s.wave as i32 + b.growth.level * (i32::from(s.squad_level) - 1) + beyond;
    let hp = b.pest(kind).hp * growth / 100;
    if s.hard { hp * b.hard.hp_percent / 100 } else { hp }
}

fn spawn_due(s: &mut State, ev: &mut Vec<Event>) {
    while s.spawns.first().is_some_and(|sp| sp.at <= s.tick) {
        let sp = s.spawns.remove(0);
        let (x, y) = entry(&mut s.seed, sp.side, s.balance.pests.entry_spread);
        let hp = scaled_hp(s, sp.kind);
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
            brittle: false,
            wx,
            wy,
            blocked: 0,
            drip: s.balance.pests.drip_every.clamp(0, 65535) as u16,
            life: s.balance.pests.sunbeam_life.clamp(0, 65535) as u16,
            speed: sp.speed,
        });
        ev.push(Event::Spawned { id, pest: sp.kind, side: sp.side });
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
    for (i, f) in s.squad.iter_mut().enumerate() {
        if f.fallen {
            continue;
        }
        let mut dx = 0;
        let mut dy = 0;
        if i == c {
            if input.held & HELD_UP != 0 {
                dy -= 1;
            }
            if input.held & HELD_DOWN != 0 {
                dy += 1;
            }
            if input.held & HELD_LEFT != 0 {
                dx -= 1;
            }
            if input.held & HELD_RIGHT != 0 {
                dx += 1;
            }
        }
        if dx == 0 && dy == 0 {
            f.still = f.still.saturating_add(1);
            continue;
        }
        f.still = 0;
        // По диагонали не быстрее, чем по прямой: 707/1000 ≈ 1/√2.
        let v = if dx != 0 && dy != 0 { f.speed * 707 / 1000 } else { f.speed };
        let (x, y) = clamp_room(f.x + dx * v, f.y + dy * v);
        (f.x, f.y) = off_work(x, y);
    }

    let (ax, ay) = clamp_room(input.aim_x, input.aim_y);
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
        let mut cut = s.squad[c].cut[k];
        let (heavy, quick) = (s.balance.effects.heavy_cut, s.balance.effects.dash_quick_cut);
        let f = &s.squad[c];
        if (action == Action::Shot && f.has(Fx::ShotHeavy)) || (action == Action::Throw && f.has(Fx::ThrowHeavy)) {
            cut += heavy;
        }
        if action == Action::Dash && f.has(Fx::DashQuick) {
            cut -= quick;
        }
        let cut = cut.clamp(20, 200) as u32;
        s.squad[c].ready[k] = (u32::from(s.balance.cooldown(action)) * cut / 100) as u16;
    }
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
    let close = |r: i32| {
        at_aim(NEAR_AIM).any(|p| dist2(p.x, p.y, f.x, f.y) <= (r as i64) * (r as i64))
    };
    let mut bits = 0;
    for (k, &action) in f.actions.iter().enumerate() {
        if f.ready[k] > 0 {
            continue;
        }
        let fire = match action {
            Action::Shot => aimed > 0 && to_aim <= 9000,
            Action::Throw => aimed > 0 && to_aim <= 9000,
            Action::Dash => aimed > 0 && to_aim <= 3400,
            Action::Area => close(s.balance.abilities.area_radius + s.mods.area_extra),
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
    let m = s.mods.clone();
    let bal = s.balance.clone();
    let ab = &bal.abilities;
    let ef = &bal.effects;
    let fxs = s.squad[c].fx.clone();
    let has = |x: Fx| fxs.contains(&x);
    // Улучшения версии 3: ранг каждого и числа за ранг.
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
            let fx_pierce = if has(Fx::ShotPierce) { ef.shot_pierce.clamp(0, 255) as u8 } else { 0 }
                + if has(Fx::ShotRicochet) { ef.shot_ricochet.clamp(0, 255) as u8 } else { 0 }
                + (rk(Up::ShotPierce) * g.shot_pierce).clamp(0, 255) as u8;
            let mut damage = hit * ab.shot_damage / 100;
            if has(Fx::ShotHeavy) {
                damage = more(damage, ef.heavy_percent);
            }
            // «Дальний выстрел» летит дальше и бьёт сильнее (половина прибавки к дальности).
            damage = more(damage, rk(Up::ShotRange) * g.shot_range_percent / 2);
            s.shots.push(Shot {
                id,
                slot,
                x: fx,
                y: fy,
                vx,
                vy,
                left: more(ab.shot_life, rk(Up::ShotRange) * g.shot_range_percent).clamp(1, 65535) as u16,
                damage,
                area: 0,
                pierce: m.pierce.saturating_add(fx_pierce),
                last: 0,
                // Сочетание «Замедляющий выстрел»: задетый замедляется.
                slow: if rk(Up::SlowingShot) > 0 { (g.slowing_shot_steps * rk(Up::SlowingShot)).clamp(0, 65535) as u16 } else { 0 },
            });
        }
        Action::Throw => {
            let d = dist(fx, fy, ax, ay).max(1);
            let left = (d / ab.throw_step.max(1)).clamp(1, ab.throw_max_steps.max(1)) as u16;
            let (vx, vy) = toward(fx, fy, ax, ay, d / left as i32);
            let id = s.next_id;
            s.next_id += 1;
            let mut area = ab.throw_radius + m.area_extra;
            if has(Fx::ThrowWide) {
                area = more(area, ef.wide_percent);
            }
            let mut damage = hit * ab.throw_damage / 100;
            if has(Fx::ThrowHeavy) {
                damage = more(damage, ef.heavy_percent);
            }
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
                slow: if has(Fx::ThrowSlow) { ef.throw_slow_steps.clamp(0, 65535) as u16 } else { 0 },
            });
        }
        Action::Area => {
            let mut r = ab.area_radius + m.area_extra;
            if has(Fx::AreaWide) {
                r = more(r, ef.wide_percent);
            }
            r = more(r, rk(Up::AreaWide) * g.area_wide_percent);
            area_damage(s, Who::Fighter(slot), fx, fy, r, hit * ab.area_damage / 100, ev);
            if rk(Up::AreaKnock) > 0 {
                knock_back(s, fx, fy, r, g.area_knock * rk(Up::AreaKnock));
            }
            if rk(Up::StickyWave) > 0 {
                let steps = (g.sticky_wave_steps * rk(Up::StickyWave)).clamp(0, 65535) as u16;
                let r2 = (r as i64) * (r as i64);
                for p in s.pests.iter_mut().filter(|p| p.kind.targetable() && dist2(p.x, p.y, fx, fy) <= r2) {
                    p.slow_left = p.slow_left.max(steps);
                }
            }
            if has(Fx::AreaKnock) {
                knock_back(s, fx, fy, r, ef.knock_back);
            }
            if has(Fx::AreaStun) {
                let steps = ef.stun_steps.clamp(0, 65535) as u16;
                let r2 = (r as i64) * (r as i64);
                for p in s.pests.iter_mut().filter(|p| p.kind.targetable() && dist2(p.x, p.y, fx, fy) <= r2) {
                    p.slow_left = p.slow_left.max(steps);
                }
            }
        }
        Action::Dash => {
            let mut max = ab.dash_length;
            if has(Fx::DashLong) {
                max = more(max, ef.dash_long_percent);
            }
            max = more(max, rk(Up::DashLong) * g.dash_long_percent);
            // «Рывок длиннее» ещё и бьёт сильнее (половина прибавки к длине).
            let hit = more(hit, rk(Up::DashLong) * g.dash_long_percent / 2);
            let len = dist(fx, fy, ax, ay).min(max);
            let (dx, dy) = toward(fx, fy, ax, ay, len);
            let (x, y) = clamp_room(fx + dx, fy + dy);
            let (x, y) = off_work(x, y);
            s.squad[c].x = x;
            s.squad[c].y = y;
            area_damage(s, Who::Fighter(slot), x, y, ab.dash_radius, hit * ab.dash_damage / 100, ev);
            if has(Fx::DashTwice) {
                area_damage(s, Who::Fighter(slot), fx, fy, ab.dash_radius, hit * ab.dash_damage / 100, ev);
            }
            if rk(Up::DashTwice) > 0 {
                let part = hit * ab.dash_damage / 100 * (g.dash_twice_percent * rk(Up::DashTwice)).min(300) / 100;
                area_damage(s, Who::Fighter(slot), fx, fy, ab.dash_radius, part, ev);
            }
            if rk(Up::StickyTrail) > 0 {
                let steps = (g.sticky_trail_steps * rk(Up::StickyTrail)).clamp(0, 65535) as u16;
                let r2 = (ab.dash_radius as i64) * (ab.dash_radius as i64);
                for p in s.pests.iter_mut().filter(|p| {
                    p.kind.targetable() && (dist2(p.x, p.y, fx, fy) <= r2 || dist2(p.x, p.y, x, y) <= r2)
                }) {
                    p.slow_left = p.slow_left.max(steps);
                }
            }
        }
        Action::Shield => {
            let (long, strong) = (has(Fx::ShieldLong), has(Fx::ShieldStrong));
            let shield_rank = rk(Up::ShieldStrong);
            for f in s.squad.iter_mut().filter(|f| !f.fallen && dist(f.x, f.y, fx, fy) <= ab.shield_radius) {
                let mut amount = f.max_hp / ab.shield_divisor.max(1) * power / 100;
                if strong {
                    amount = more(amount, ef.shield_strong_percent);
                }
                amount = more(amount, shield_rank * g.shield_strong_percent);
                let mut steps = ab.shield_steps.clamp(0, 65535) as u16 + m.shield_extra;
                if long {
                    steps = more(i32::from(steps), ef.shield_long_percent).clamp(0, 65535) as u16;
                }
                f.shield = amount;
                f.shield_left = steps;
            }
        }
        Action::Heal => {
            let mut radius = ab.heal_radius;
            if has(Fx::HealWide) {
                radius = more(radius, ef.wide_percent);
            }
            let low = has(Fx::HealLow);
            let mut total = 0;
            for f in s.squad.iter_mut().filter(|f| !f.fallen && dist(f.x, f.y, fx, fy) <= radius) {
                let mut want = f.max_hp / ab.heal_divisor.max(1) * power / 100 * (100 + m.heal_percent) / 100;
                if low && f.hp * 2 < f.max_hp {
                    want = more(want, ef.heal_low_percent);
                }
                let amount = want.min(f.max_hp - f.hp);
                if amount > 0 {
                    f.hp += amount;
                    total += amount;
                    ev.push(Event::Healed { slot: f.slot, amount });
                }
            }
            if has(Fx::HealWork) && total > 0 {
                let gain = (total * ef.work_heal_percent / 100).min(s.work.max_hp - s.work.hp).max(0);
                s.work.hp += gain;
            }
        }
        Action::Slow => {
            let mut steps = (ab.slow_steps * power / 100) as u16 + m.slow_extra;
            if has(Fx::SlowLong) {
                steps = more(i32::from(steps), ef.slow_long_percent).clamp(0, 65535) as u16;
            }
            steps = more(i32::from(steps), rk(Up::SlowLong) * g.slow_long_percent).clamp(0, 65535) as u16;
            let mut radius = ab.slow_radius;
            if has(Fx::SlowWide) {
                radius = more(radius, ef.wide_percent);
            }
            radius = more(radius, rk(Up::SlowWide) * g.slow_wide_percent);
            let brittle = has(Fx::SlowBrittle);
            for p in s.pests.iter_mut().filter(|p| p.kind.targetable() && dist(p.x, p.y, ax, ay) <= radius) {
                p.slow_left = steps;
                p.brittle = brittle;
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
        let (dx, dy) = toward(x, y, p.x, p.y, by);
        let (nx, ny) = clamp_room(p.x + dx, p.y + dy);
        (p.x, p.y) = off_work(nx, ny);
    }
}

/// Прибавка урона по виду вредителя от купленного.
fn versus(m: &Mods, kind: PestKind) -> i32 {
    let danger = if m.danger_mask & kind.bit() != 0 { m.danger } else { 0 };
    danger + match kind {
        PestKind::Moth => m.vs_moth,
        PestKind::Mouse => m.vs_mouse,
        PestKind::Damp => m.vs_damp,
        _ => 0,
    }
}

fn hurt_pest(p: &mut Pest, m: &Mods, b: &balance::Balance, by: Who, amount: i32, ability: bool, ev: &mut Vec<Event>) {
    if p.hp <= 0 || !p.kind.targetable() {
        return;
    }
    let mut amount = amount * (100 + versus(m, p.kind)) / 100;
    if p.brittle && p.slow_left > 0 {
        amount = amount * (100 + b.effects.brittle_percent) / 100;
    }
    let dealt = (amount - b.pest(p.kind).armor).max(1);
    p.hp -= dealt;
    ev.push(Event::Hit { by, to: Who::Pest(p.id), amount: dealt, x: p.x, y: p.y, ability });
}

fn area_damage(s: &mut State, by: Who, x: i32, y: i32, r: i32, amount: i32, ev: &mut Vec<Event>) {
    let r2 = (r as i64) * (r as i64);
    let (m, b) = (&s.mods, &s.balance);
    for p in s.pests.iter_mut().filter(|p| dist2(p.x, p.y, x, y) <= r2) {
        hurt_pest(p, m, b, by, amount, true, ev);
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
            hurt_pest(&mut s.pests[j], &s.mods, &s.balance, Who::Fighter(i as u8), hit, false, ev);
            s.squad[i].cooldown = period;
        }
    }
}

fn move_shots(s: &mut State, ev: &mut Vec<Event>) {
    let mut shots = std::mem::take(&mut s.shots);
    shots.retain_mut(|sh| {
        sh.x += sh.vx;
        sh.y += sh.vy;
        sh.left = sh.left.saturating_sub(1);
        if sh.area > 0 {
            if sh.left == 0 {
                area_damage(s, Who::Fighter(sh.slot), sh.x, sh.y, sh.area, sh.damage, ev);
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
        let (m, b) = (&s.mods, &s.balance);
        let reach = i64::from(b.abilities.shot_hit_radius);
        let near = s.pests.iter_mut().find(|p| {
            p.hp > 0 && p.kind.targetable() && p.id != sh.last && dist2(p.x, p.y, sh.x, sh.y) <= reach * reach
        });
        if let Some(p) = near {
            hurt_pest(p, m, b, Who::Fighter(sh.slot), sh.damage, true, ev);
            if sh.slow > 0 {
                p.slow_left = p.slow_left.max(sh.slow);
            }
            if sh.pierce == 0 {
                return false;
            }
            sh.pierce -= 1;
            sh.last = p.id;
        }
        let inside = (0..=ROOM_W).contains(&sh.x) && (0..=ROOM_H).contains(&sh.y);
        sh.left > 0 && inside
    });
    s.shots = shots;
}

/// Цель по виду: моль — к работе или к лампе рядом, сырость и луч — к работе,
/// мышь — на ближайшую карту, кот — за героем. Когда стоящих карт нет, все
/// идут к работе.
fn choose_target(s: &State, kind: PestKind, x: i32, y: i32) -> Target {
    let alive = |i: usize| s.squad.get(i).is_some_and(|f| !f.fallen);
    match kind {
        PestKind::Moth => s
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
        PestKind::Damp | PestKind::Sunbeam | PestKind::FireBeam | PestKind::SunBoss => Target::Work,
        PestKind::Cat if alive(0) => Target::Fighter(0),
        PestKind::Cat | PestKind::Mouse => s
            .squad
            .iter()
            .filter(|f| !f.fallen)
            .min_by_key(|f| (dist2(f.x, f.y, x, y), f.slot))
            .map_or(Target::Work, |f| Target::Fighter(f.slot)),
    }
}

fn target_point(s: &State, t: Target) -> (i32, i32) {
    match t {
        Target::Work => (CENTER_X, CENTER_Y),
        Target::Fighter(i) => s.squad.get(i as usize).map_or((CENTER_X, CENTER_Y), |f| (f.x, f.y)),
        Target::Land(id) => s.lands.iter().find(|l| l.id == id).map_or((CENTER_X, CENTER_Y), |l| l.center()),
    }
}

fn target_gone(s: &State, t: Target) -> bool {
    match t {
        Target::Work => false,
        Target::Fighter(i) => s.squad.get(i as usize).is_none_or(|f| f.fallen),
        Target::Land(id) => s.lands.iter().all(|l| l.id != id),
    }
}

fn pests_act(s: &mut State, ev: &mut Vec<Event>) {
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
                ground::waypoint(&s.lands, px, py, tx, ty)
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
            };
        let taped = !n.flies && on_land(&s.lands, px, py, LandKind::Tape).is_some();
        let cat_slow = if kind == PestKind::Cat { s.mods.cat_slow } else { 0 };
        let p = &mut s.pests[j];
        (p.wx, p.wy) = (wx, wy);
        p.cooldown = p.cooldown.saturating_sub(1);
        let slowed = p.slow_left > 0;
        p.slow_left = p.slow_left.saturating_sub(1);
        let d_target = dist(px, py, tx, ty);
        if !to_target || d_target > reach + ARRIVED {
            let mut speed = n.speed * (100 - cat_slow).max(bal.pests.min_speed_percent) / 100;
            if slowed {
                speed = speed * bal.pests.slowed_percent / 100;
            }
            if taped {
                speed = speed * bal.lands.tape_percent / 100;
            }
            speed = speed * i32::from(p.speed) / 100;
            let d = dist(px, py, wx, wy);
            let left = if to_target { d - reach } else { d };
            let (dx, dy) = toward(px, py, wx, wy, speed.max(1).min(left.max(0)));
            (p.x, p.y) = clamp_room(px + dx, py + dy);
            continue;
        }
        if p.cooldown > 0 {
            continue;
        }
        p.cooldown = n.period;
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
    match target {
        Target::Work => hurt_work(s, n.hit * bal.against(kind, s.work.material) / 100, Who::Pest(id), px, py, ev),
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
            let rug = on_land(&s.lands, s.squad[i as usize].x, s.squad[i as usize].y, LandKind::Rug).is_some();
            let f = &mut s.squad[i as usize];
            let guard = if i32::from(f.still) >= bal.heroes.still_steps { f.guard } else { 0 } + if rug { bal.lands.rug_armor } else { 0 };
            let mut amount = (n.hit - f.armor - guard).max(1);
            let soaked = amount.min(f.shield);
            f.shield -= soaked;
            amount -= soaked;
            let reflected = if f.has(Fx::ShieldReflect) { soaked * bal.effects.reflect_percent / 100 } else { 0 };
            f.hp -= amount;
            ev.push(Event::Hit { by: Who::Pest(id), to: Who::Fighter(i), amount, x: f.x, y: f.y, ability: false });
            if n.knockback > 0 {
                let (dx, dy) = toward(px, py, f.x, f.y, n.knockback);
                let (x, y) = clamp_room(f.x + dx, f.y + dy);
                (f.x, f.y) = off_work(x, y);
            }
            if reflected > 0 {
                let m = s.mods.clone();
                hurt_pest(&mut s.pests[j], &m, &bal, Who::Fighter(i), reflected, false, ev);
            }
            let thorns = s.mods.thorns;
            if thorns > 0 {
                let m = s.mods.clone();
                hurt_pest(&mut s.pests[j], &m, &bal, Who::Fighter(i), thorns, false, ev);
            }
        }
    }
}

fn hurt_work(s: &mut State, amount: i32, by: Who, x: i32, y: i32, ev: &mut Vec<Event>) {
    if s.work_shield > 0 {
        return;
    }
    let amount = (amount - s.work.armor).max(1);
    s.work.hp -= amount;
    ev.push(Event::Hit { by, to: Who::Work, amount, x, y, ability: false });
}

/// Луч солнца идёт от окна к работе по прямой и жжёт её, пока на линии между
/// окном и работой не встанет карта (на `BEAM_OUT` шагов) или ширма (сразу).
fn beam_act(s: &mut State, j: usize, ev: &mut Vec<Event>) {
    let bal = s.balance.clone();
    let n = bal.pest(PestKind::Sunbeam);
    let (px, py) = (s.pests[j].x, s.pests[j].y);
    let (ox, oy) = (s.pests[j].wx, s.pests[j].wy);
    let screened = ground::screen_between(&s.lands, ox, oy, CENTER_X, CENTER_Y);
    let r2 = (i64::from(bal.pests.sunbeam_block) + FIGHTER_RADIUS as i64).pow(2);
    let covered = s
        .squad
        .iter()
        .any(|f| !f.fallen && segment_dist2(f.x, f.y, ox, oy, CENTER_X, CENTER_Y) <= r2);
    let p = &mut s.pests[j];
    p.blocked = if covered { p.blocked + 1 } else { p.blocked.saturating_sub(2) };
    p.life = p.life.saturating_sub(1);
    if screened || i32::from(p.blocked) >= bal.pests.sunbeam_out || p.life == 0 {
        p.hp = 0;
        return;
    }
    p.cooldown = p.cooldown.saturating_sub(1);
    let reach = n.range + WORK_RADIUS;
    let d = dist(px, py, CENTER_X, CENTER_Y);
    if d > reach + ARRIVED {
        let speed = (n.speed / (1 + s.mods.beam_slow) * i32::from(p.speed) / 100).max(1);
        let (dx, dy) = toward(px, py, CENTER_X, CENTER_Y, speed.min(d - reach));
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
    let m = s.mods.clone();
    let bal = s.balance.clone();
    let mut made = Vec::new();
    let at_work = |p: &Pest| dist(p.x, p.y, CENTER_X, CENTER_Y) <= WORK_RADIUS + bal.pests.damp_range;
    for p in s.pests.iter_mut().filter(|p| p.kind == PestKind::Damp && p.hp > 0) {
        let near_salt = salts.iter().any(|&(_, x, y)| dist(p.x, p.y, x, y) <= bal.lands.salt_reach);
        if on_land(&s.lands, p.x, p.y, LandKind::Salt).is_some() && s.tick.is_multiple_of(bal.pests.salt_hurt_every.max(1) as u32) {
            let salt = on_land(&s.lands, p.x, p.y, LandKind::Salt).map_or(0, |i| s.lands[i].id);
            hurt_pest(p, &m, &bal, Who::Land(salt), bal.pests.salt_hurt, false, ev);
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
                f.hp -= bal.pests.puddle_hurt;
                ev.push(Event::Hit { by: Who::Puddle, to: Who::Fighter(f.slot), amount: bal.pests.puddle_hurt, x: f.x, y: f.y, ability: false });
            }
        }
    }
    if s.tick.is_multiple_of(bal.pests.puddle_work_every.max(1) as u32) {
        let near = s.puddles.iter().find(|pd| dist(pd.x, pd.y, CENTER_X, CENTER_Y) <= WORK_RADIUS + bal.pests.puddle_work_reach).map(|pd| (pd.x, pd.y));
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
            p.kind == PestKind::Mouse && p.hp > 0 && ground::cell_of(p.x, p.y) == (cx, cy)
        }) {
            hurt_pest(p, &m, &bal, Who::Land(l.id), bal.lands.trap_hit, false, ev);
            ev.push(Event::Trapped { id: p.id });
            l.uses -= 1;
            l.ready = bal.lands.trap_reset.clamp(0, 65535) as u16;
        }
    }
    if s.tick.is_multiple_of(bal.lands.rug_heal_every.max(1) as u32) {
        for f in s.squad.iter_mut().filter(|f| !f.fallen && f.hp < f.max_hp) {
            if on_land(&s.lands, f.x, f.y, LandKind::Rug).is_some() {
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
            let (ax, ay) = clamp_room(pa.x + dx, pa.y + dy);
            let (bx, by) = clamp_room(pb.x - dx, pb.y - dy);
            (s.pests[a].x, s.pests[a].y) = (ax, ay);
            (s.pests[b].x, s.pests[b].y) = (bx, by);
        }
    }
}

fn bury(s: &mut State, ev: &mut Vec<Event>) {
    let bonus = s.mods.dust_per_kill;
    let bal = s.balance.clone();
    let mut gained = 0;
    s.pests.retain(|p| {
        if p.hp > 0 {
            return true;
        }
        let dust = bal.kill_dust(p.kind) + bonus;
        gained += dust;
        ev.push(Event::PestDown { id: p.id, pest: p.kind, x: p.x, y: p.y, dust });
        false
    });
    s.dust += gained;
    s.dust_earned += gained;
    for f in &mut s.squad {
        if !f.fallen && f.hp <= 0 {
            f.hp = 0;
            f.fallen = true;
            f.shield = 0;
            ev.push(Event::Fell { slot: f.slot });
        }
    }
    if s.squad.get(s.control as usize).is_some_and(|f| f.fallen)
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
        s.work.hp = s.work.hp.max(0);
        s.phase = Phase::Lost;
        ev.push(Event::Lost);
        return;
    }
    if s.spawns.is_empty() && s.pests.is_empty() && !boss::pending(s) {
        let cleared = s.wave;
        let dust = s.balance.wave_dust(cleared);
        s.dust += dust;
        s.dust_earned += dust;
        s.shots.clear();
        s.puddles.clear();
        s.wave += 1;
        ev.push(Event::WaveCleared { wave: cleared, dust });
        if s.wave >= s.waves {
            s.phase = Phase::Won;
            ev.push(Event::Won);
        } else {
            s.phase = Phase::Ready;
            for f in &mut s.squad {
                f.points = f.points.saturating_add(1 + s.extra_points);
                f.retaken = false;
            }
            s.more_used = 0;
            if s.squad.iter().any(|f| f.card.is_v3()) {
                let every = s.balance.upgrades.free_every.clamp(1, 255) as u8;
                if (cleared + 1) % every == 0 {
                    s.free_points = s.free_points.saturating_add(1);
                }
                for i in 0..s.squad.len() {
                    if s.squad[i].card.is_v3() {
                        roll_menu(s, i, &[]);
                    }
                }
            }
            let l = &s.balance.lands;
            let more = l.picks_per_wave + l.picks_boss_bonus * i32::from(boss_wave(s, cleared)) + i32::from(s.mods.extra_lands);
            s.land_picks = (i32::from(s.land_picks) + more).clamp(0, l.picks_max.max(0)) as u8;
            s.offer = roll_offer(s);
            s.shop = roll_shop(s);
        }
    }
}

/// Награды, которые сейчас вообще можно предложить: что-то даёт, не убрано.
/// Починка — если работа ранена, «быстрее» — пока не дошло до предела; вылечить
/// — если кто-то ранен; земля — пока не набран предел.
fn reward_pool(s: &State) -> Vec<Reward> {
    let v2 = s.squad.iter().any(|f| f.card.is_v2());
    let extra: &[Reward] = if v2 { &REWARDS_V2 } else { &[] };
    REWARDS
        .into_iter()
        .chain(extra.iter().copied())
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
        s.offer_seed = s.seed ^ 0x5F37_59DF_5F37_59DF | 1;
    }
    s.offer_seed
}

fn item_open(s: &State, item: Item) -> bool {
    !item.locked() || s.unlocked_items.contains(&item)
}

/// Дописать в прочитанное состояние то, чего не было у партий, сохранённых
/// раньше: дерево карты (черновик). Правила партии не меняет.
pub fn fill_trees(mut s: State) -> State {
    for f in &mut s.squad {
        if f.card.tree.is_none() {
            f.card.tree = Some(f.card.tree());
        }
    }
    s
}

/// Можно ли сейчас поставить землю на клетку: тот же ответ, что даст
/// [`Command::Place`] (без проверки пыли и открытости вида).
pub fn can_place(s: &State, cx: i32, cy: i32) -> bool {
    s.land_picks > 0 && ground::can_place(&s.lands, cx, cy, s.balance.lands.lands_max)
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
    shop::ALL
        .into_iter()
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
    /// Взять следующую ступень ветки дерева.
    Upgrade { slot: u8, branch: u8 },
    /// Потратить очко на общее усиление карты (+3 % здоровья и удара).
    Boost { slot: u8 },
    /// Четвёртая ступень ветки у карты с деревом версии 2: взять финал `pick`
    /// (0 или 1 из двух).
    Finish { slot: u8, branch: u8, pick: u8 },
    /// Вернуть последнюю взятую ступень ветки: очко возвращается, цена растёт.
    /// Раз на карту в паузе между волнами.
    Retake { slot: u8, branch: u8 },
    /// Поставить землю на клетку.
    Place { land: LandKind, cx: u8, cy: u8 },
    /// Взять улучшение из предложения карты (версия 3).
    Pick { slot: u8, index: u8 },
    /// Очко карты на любое открытое улучшение (версия 3, пока `upgrades.pickAny` не ноль).
    Take { slot: u8, up: upgrades::Up },
    /// Свободное очко отряда на любое открытое улучшение карты.
    Free { slot: u8, up: upgrades::Up },
    /// Заново подобрать улучшения карты за пыль (цена как у «Других вариантов»).
    MoreUpgrades { slot: u8 },
    /// Заново подобрать награды или предметы «Магазина» за пыль. Каждое
    /// следующее нажатие в паузе дороже.
    MoreOptions { of: OfferKind },
    /// Убрать показанный вариант: он не выпадет до конца партии. Место
    /// занимает другой.
    Remove { of: OfferKind, index: u8 },
    /// Продать купленный предмет (номер в `bought`) за часть цены.
    Sell { index: u8 },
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
    let (m, q, b) = (s.mods.clone(), s.quick, s.balance.clone());
    if let Some(f) = s.squad.get_mut(slot as usize) {
        let level = level.clamp(1, tree::LEVEL_MAX);
        if level > f.card.level {
            f.card.level = level;
            refit(f, &m, q, &b);
        }
    }
    sync_team(s);
}

fn refit_all(s: &mut State) {
    let (m, q, b) = (s.mods.clone(), s.quick, s.balance.clone());
    for f in &mut s.squad {
        refit(f, &m, q, &b);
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
                    for f in &mut s.squad {
                        f.fallen = false;
                        f.hp = f.max_hp;
                    }
                }
                Reward::Insight => {
                    for f in &mut s.squad {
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
            if !f.card.is_v3() {
                return Err("noUpgrades");
            }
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
            if !f.card.is_v3() {
                return Err("noUpgrades");
            }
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
        Command::Remove { of, index } => {
            let banned = s.banned_rewards.len() + s.banned_items.len();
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
        Command::Heal => {
            if s.squad.iter().all(|f| !f.fallen && f.hp >= f.max_hp) {
                return Err("nobodyHurt");
            }
            let price = s.balance.economy.heal_price;
            pay(&mut s, price)?;
            for f in &mut s.squad {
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
            c.level = c.level.clamp(1, tree::LEVEL_MAX);
            let (points, boosts) = (s.squad[*slot as usize].points, s.squad[*slot as usize].boosts);
            let mut f = fighter(*slot, c, &s.mods, s.quick, &bal);
            f.points = points;
            f.boosts = boosts;
            refit(&mut f, &s.mods, s.quick, &bal);
            s.squad[*slot as usize] = f;
            vec![Event::Replaced { slot: *slot, price }]
        }
        Command::Upgrade { slot, branch } => {
            let (m, q, bal) = (s.mods.clone(), s.quick, s.balance.clone());
            let Some(f) = s.squad.get_mut(*slot as usize) else { return Err("noSuchCard") };
            let b = *branch as usize;
            if b >= tree::BRANCHES {
                return Err("noSuchBranch");
            }
            if f.points == 0 {
                return Err("noPoints");
            }
            if f.taken[b] >= bal.opened_for(f.card.level, f.card.is_v2()) {
                return Err("stepClosed");
            }
            if f.card.is_v2() && f.taken[b] as usize == tree::STEPS - 1 {
                // Финал выбирают из двух: для этого своя команда.
                return Err("chooseFinish");
            }
            let upgrade = f.card.tree()[b][f.taken[b] as usize];
            f.taken[b] += 1;
            f.points -= 1;
            refit(f, &m, q, &bal);
            vec![Event::Upgraded { slot: *slot, branch: *branch, upgrade }]
        }
        Command::Finish { slot, branch, pick } => {
            let (m, q, bal) = (s.mods.clone(), s.quick, s.balance.clone());
            let Some(f) = s.squad.get_mut(*slot as usize) else { return Err("noSuchCard") };
            let b = *branch as usize;
            if b >= tree::BRANCHES {
                return Err("noSuchBranch");
            }
            let Some(fin) = f.card.finishes else { return Err("noFinish") };
            if *pick > 1 {
                return Err("noSuchFinish");
            }
            if f.taken[b] as usize != tree::STEPS - 1 {
                return Err("stepNotNext");
            }
            if f.points == 0 {
                return Err("noPoints");
            }
            if f.taken[b] >= bal.opened_for(f.card.level, true) {
                return Err("stepClosed");
            }
            let upgrade = fin[b][*pick as usize];
            f.taken[b] += 1;
            f.finish[b] = *pick + 1;
            f.points -= 1;
            refit(f, &m, q, &bal);
            vec![Event::Finished { slot: *slot, branch: *branch, upgrade }]
        }
        Command::Retake { slot, branch } => {
            let (m, q, bal) = (s.mods.clone(), s.quick, s.balance.clone());
            let price = bal.effects.retake_price + bal.effects.retake_step * i32::from(s.retakes);
            let Some(f) = s.squad.get_mut(*slot as usize) else { return Err("noSuchCard") };
            if f.card.is_v3() {
                // Версия 3: снимается последнее взятое улучшение, ветки нет.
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
                return Ok((s, vec![Event::Retaken { slot: *slot, branch: 0, price }]));
            }
            let b = *branch as usize;
            if b >= tree::BRANCHES {
                return Err("noSuchBranch");
            }
            if f.taken[b] == 0 {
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
            f.taken[b] -= 1;
            if f.taken[b] as usize == tree::STEPS - 1 {
                f.finish[b] = 0;
            }
            f.points = f.points.saturating_add(1);
            f.retaken = true;
            refit(f, &m, q, &bal);
            s.retakes = s.retakes.saturating_add(1);
            vec![Event::Retaken { slot: *slot, branch: *branch, price }]
        }
        Command::Boost { slot } => {
            let (m, q, bal) = (s.mods.clone(), s.quick, s.balance.clone());
            let Some(f) = s.squad.get_mut(*slot as usize) else { return Err("noSuchCard") };
            if f.points == 0 {
                return Err("noPoints");
            }
            if i32::from(f.boosts) >= bal.rewards.boost_max {
                return Err("boostMax");
            }
            f.boosts += 1;
            f.points -= 1;
            refit(f, &m, q, &bal);
            vec![Event::Boosted { slot: *slot }]
        }
        Command::Place { land, cx, cy } => {
            if s.land_picks == 0 {
                return Err("noLandPicks");
            }
            if !land_open(&s, *land) {
                return Err("landClosed");
            }
            if !ground::can_place(&s.lands, i32::from(*cx), i32::from(*cy), s.balance.lands.lands_max) {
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

/// Пересчитать то, что отряд даёт сам себе: бонусы за состав и ступень «Против
/// опасных работе». Вызывается в конце каждой команды между волнами и после
/// нового уровня. Числа карт пересчитываются, только если что-то изменилось.
/// Работает у отряда с картой версии 2; прежние партии не трогает.
pub fn sync_team(s: &mut State) {
    if !s.squad.iter().any(|f| f.card.is_v2()) {
        return;
    }
    let cards: Vec<&card::CardStats> = s.squad.iter().map(|f| &f.card.stats).collect();
    let bonuses = team::active(&cards);
    let teams: Vec<team::Team> = (0..s.squad.len() as u8).map(|i| team::team_of(i, &bonuses, &s.balance)).collect();
    let taken_vs = s
        .squad
        .iter()
        .map(|f| {
            let t = f.card.tree();
            (0..tree::BRANCHES)
                .flat_map(|b| t[b].iter().take(f.taken[b].min(tree::STEPS as u8) as usize).filter(|u| **u == Upgrade::Vs))
                .count() as i32
        })
        .sum::<i32>();
    let danger = taken_vs * s.balance.effects.vs_danger_percent;
    let mask = ALL_PESTS
        .iter()
        .filter(|&&k| team::dangerous(k, s.work.material, &s.balance))
        .fold(0u16, |m, k| m | k.bit());
    let same = s.bonuses == bonuses
        && s.squad.iter().zip(&teams).all(|(f, t)| f.team == *t)
        && s.mods.danger == danger
        && s.mods.danger_mask == mask;
    if same {
        return;
    }
    s.bonuses = bonuses;
    for (f, t) in s.squad.iter_mut().zip(teams) {
        f.team = t;
    }
    s.mods.danger = danger;
    s.mods.danger_mask = if danger > 0 { mask } else { 0 };
    refit_all(s);
}

const ALL_PESTS: [PestKind; 7] = [
    PestKind::Mouse,
    PestKind::Moth,
    PestKind::Damp,
    PestKind::Sunbeam,
    PestKind::Cat,
    PestKind::SunBoss,
    PestKind::FireBeam,
];

/// Улучшения, которые карта `slot` может взять сейчас (версия 3).
pub fn upgrades_open(s: &State, slot: usize) -> Vec<upgrades::Up> {
    let Some(f) = s.squad.get(slot) else { return Vec::new() };
    let u = &s.balance.upgrades;
    upgrades::available(&f.actions, f.card.level, &f.ups, u.combo_need.clamp(1, 255) as u8, u.rank_max.clamp(1, 255) as u8, u.chain_order > 0)
}

/// Подобрать карте `slot` улучшения на выбор. Зерно — отдельное зерно
/// предложений, чтобы не сдвигать случай внутри волны.
fn roll_menu(s: &mut State, slot: usize, avoid: &[upgrades::Up]) {
    let open = upgrades_open(s, slot);
    let mut seed = offer_rng(s);
    let size = s.balance.upgrades.menu_size.clamp(1, 8) as usize;
    let menu = upgrades::menu(&open, &s.squad[slot].ups, avoid, size, &mut seed);
    s.offer_seed = seed;
    s.squad[slot].menu = menu;
}

/// Улучшения «Здоровье работы» и «Броня работы» (версия 3): меняют работу.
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
