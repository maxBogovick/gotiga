//! «Магазин» между волнами: предметы за пыль, набранную в этой партии
//! (TASKS-WORK-DEFENCE.md § 2). Список закрыт. Четыре на выбор после каждой
//! волны, подбор — зерном партии; цена видна до покупки. Пыль за деньги не
//! продаётся, работы автора здесь не появляются никогда (§ 1).
//!
//! Купленное действует до конца партии и копится в [`Mods`]: движок читает
//! оттуда, а не ищет купленное по списку каждый шаг.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Item {
    /// +1 к броне всех карт (в числах режима +2).
    ArmorAll,
    /// +10 к здоровью всех карт.
    HealthAll,
    /// +1 к урону всех карт.
    DamageAll,
    /// +400 к радиусу удара помощников.
    HelperReach,
    /// +2 к броне помощников.
    HelperArmor,
    /// +15 к скорости героя.
    HeroSpeed,
    /// +20 к здоровью героя.
    HeroHealth,
    /// Работа не получает урона первые 5 секунд волны.
    WorkShield,
    /// +1 к броне работы.
    WorkArmor,
    /// Стоящая карта получает ещё +2 к броне.
    StillGuard,
    /// Щит держится на 2 секунды дольше.
    ShieldLonger,
    /// Лечение на 50 % сильнее.
    HealMore,
    /// Удар по площади и бросок шире на 400.
    AreaWider,
    /// Замедление на 1,5 секунды дольше.
    SlowLonger,
    /// Способности готовы на 10 % раньше.
    Quicker,
    /// +1 земля к расстановке после каждой волны.
    ExtraLand,
    /// +50 % урона по моли.
    MothNet,
    /// +50 % урона по мышам.
    MouseBane,
    /// +50 % урона по сырости.
    Sponge,
    /// Луч солнца идёт вдвое медленнее.
    Curtain,
    // Открываются печатью за пройденные 10 волн (`locked`).
    /// Кот на 25 % медленнее.
    CatBell,
    /// Вредитель, ударивший карту, получает 2 урона.
    Thorns,
    /// +1 пыль за каждого побитого вредителя.
    DustMagnet,
    /// Выстрел пробивает одного вредителя и летит дальше.
    Pierce,
}

pub const ALL: [Item; 24] = [
    Item::ArmorAll,
    Item::HealthAll,
    Item::DamageAll,
    Item::HelperReach,
    Item::HelperArmor,
    Item::HeroSpeed,
    Item::HeroHealth,
    Item::WorkShield,
    Item::WorkArmor,
    Item::StillGuard,
    Item::ShieldLonger,
    Item::HealMore,
    Item::AreaWider,
    Item::SlowLonger,
    Item::Quicker,
    Item::ExtraLand,
    Item::MothNet,
    Item::MouseBane,
    Item::Sponge,
    Item::Curtain,
    Item::CatBell,
    Item::Thorns,
    Item::DustMagnet,
    Item::Pierce,
];


impl Item {
    /// Цена по умолчанию в пыли этой партии (в партии — `Balance::price`).
    pub fn price(self) -> i32 {
        crate::balance::Balance::default().price(self)
    }

    /// Закрыт, пока печать за пройденные 10 волн его не открыла.
    pub fn locked(self) -> bool {
        matches!(self, Item::CatBell | Item::Thorns | Item::DustMagnet | Item::Pierce)
    }
}

/// Купленное и взятое за партию, сведённое в числа. Всё по умолчанию ноль.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Mods {
    /// Прибавки всем картам: от наград и предметов.
    pub all_hit: i32,
    pub all_armor: i32,
    pub all_health: i32,
    pub all_reach: i32,
    pub all_speed: i32,
    /// Прибавки только помощникам или только герою.
    pub helper_reach: i32,
    pub helper_armor: i32,
    pub hero_speed: i32,
    pub hero_health: i32,
    /// Шагов в начале волны, пока работа не получает урона.
    pub work_shield: u16,
    pub still_guard: i32,
    pub shield_extra: u16,
    pub heal_percent: i32,
    pub area_extra: i32,
    pub slow_extra: u16,
    /// Сколько раз ускорены способности предметом (по 10 %).
    pub quick_items: u8,
    pub dust_per_kill: i32,
    pub extra_lands: u8,
    /// Прибавка урона в процентах по моли, мышам и сырости.
    pub vs_moth: i32,
    pub vs_mouse: i32,
    pub vs_damp: i32,
    /// Луч солнца медленнее: делитель скорости.
    pub beam_slow: i32,
    /// Кот медленнее, в процентах скорости.
    pub cat_slow: i32,
    pub thorns: i32,
    pub pierce: u8,
    /// Ступень «Против опасных работе»: на сколько процентов сильнее урон по
    /// вредителям из `danger_mask` (считает `sync_team`, не покупка).
    #[serde(skip_serializing_if = "is_zero")]
    pub danger: i32,
    /// Какие вредители опасны материалу работы: бит `PestKind::bit`.
    #[serde(skip_serializing_if = "is_zero")]
    pub danger_mask: u16,
}

fn is_zero<T: Default + PartialEq>(v: &T) -> bool {
    *v == T::default()
}

/// Пыль за побитого вредителя по умолчанию (в партии — `Balance::kill_dust`).
pub fn kill_dust(kind: crate::PestKind) -> i32 {
    crate::balance::Balance::default().kill_dust(kind)
}

/// Пыль за выигранную волну `wave` (с нуля) по умолчанию.
pub fn wave_dust(wave: u8) -> i32 {
    crate::balance::Balance::default().wave_dust(wave)
}

/// Цены услуг по умолчанию; в партии их читают из `Balance::economy`.
pub const HEAL_PRICE: i32 = 6;
pub const REPAIR_PRICE: i32 = 10;
pub const REPAIR_STEP: i32 = 5;
pub const REPAIR_AMOUNT: i32 = 20;
pub const REPLACE_PRICE: i32 = 15;

/// Цены и пороги для страницы: она показывает их до покупки и не держит своей
/// таблицы.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Catalog {
    pub items: Vec<(Item, i32)>,
    pub heal: i32,
    pub repair: i32,
    pub repair_step: i32,
    pub repair_amount: i32,
    pub replace: i32,
    /// С какого уровня обороны открыта ступень ветки.
    pub step_level: [u8; crate::tree::STEPS],
    /// То же для дерева версии 2.
    pub step_level_v2: [u8; crate::tree::STEPS],
    /// Цена «Вернуть очко» и на сколько растёт.
    pub retake: i32,
    pub retake_step: i32,
    /// «Другие варианты»: первая цена и на сколько растёт за нажатие в паузе.
    pub more: i32,
    pub more_step: i32,
    /// Сколько вариантов можно убрать за партию.
    pub remove_max: i32,
    /// Сколько процентов цены возвращает продажа предмета.
    pub sell_percent: i32,
    /// Улучшения версии 3: темы, сочетание, наибольший ранг и уровень открытия.
    pub upgrades: Vec<crate::upgrades::Info>,
    /// Сколько общих усилений за партию и сколько процентов даёт каждое.
    pub boost_max: u8,
    pub boost_percent: i32,
    /// Очко карты тратится на любое открытое улучшение, а не на одно из трёх.
    pub pick_any: bool,
}

/// Цены и пороги по числам партии (`State::balance`).
pub fn catalog(b: &crate::balance::Balance) -> Catalog {
    Catalog {
        items: ALL.iter().map(|&i| (i, b.price(i))).collect(),
        heal: b.economy.heal_price,
        repair: b.economy.repair_price,
        repair_step: b.economy.repair_step,
        repair_amount: b.economy.repair_amount,
        replace: b.economy.replace_price,
        step_level: b.step_levels(),
        step_level_v2: b.step_levels_v2(),
        retake: b.effects.retake_price,
        retake_step: b.effects.retake_step,
        more: b.effects.more_price,
        more_step: b.effects.more_step,
        remove_max: b.effects.remove_max,
        sell_percent: b.effects.sell_percent,
        upgrades: crate::upgrades::info(b),
        boost_max: b.rewards.boost_max.clamp(0, 255) as u8,
        boost_percent: b.rewards.boost_percent,
        pick_any: b.upgrades.pick_any > 0,
    }
}
