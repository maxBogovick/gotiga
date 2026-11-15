//! Чтение чисел `Balance` движком: то, что раньше делали зашитые таблицы
//! (`PestKind::numbers`, `Action::cooldown`, `Item::price`, `shop::kill_dust`).

use crate::balance::{Balance, Field};
use crate::shop::Item;
use crate::{Action, Material, PestKind, PestNumbers};

impl Balance {
    /// Числа вредителя вида `kind`. «Летит» от чисел не зависит.
    pub fn pest(&self, kind: PestKind) -> PestNumbers {
        let p = &self.pests;
        let n = |hp, armor, speed, hit, period: i32, range, radius, knockback| PestNumbers {
            hp,
            armor,
            speed,
            hit,
            period: period.clamp(0, i32::from(u16::MAX)) as u16,
            range,
            radius,
            flies: kind.flies(),
            knockback,
        };
        match kind {
            PestKind::Mouse => n(p.mouse_hp, p.mouse_armor, p.mouse_speed, p.mouse_hit, p.mouse_period, p.mouse_range, p.mouse_radius, p.mouse_knockback),
            PestKind::Moth => n(p.moth_hp, p.moth_armor, p.moth_speed, p.moth_hit, p.moth_period, p.moth_range, p.moth_radius, 0),
            // Новые виды считаются от чисел мыши и моли: свои числа в админке не заведены.
            PestKind::Thief => n(p.mouse_hp * 6 / 10, p.mouse_armor, p.mouse_speed * 14 / 10, (p.mouse_hit / 2).max(1), p.mouse_period, p.mouse_range, p.mouse_radius, 0),
            PestKind::Alpha => n(p.mouse_hp * 5, p.mouse_armor + 1, p.mouse_speed * 7 / 10, p.mouse_hit * 2, p.mouse_period, p.mouse_range, p.mouse_radius * 14 / 10, p.mouse_knockback * 2),
            PestKind::Queen => n(p.moth_hp * 4, p.moth_armor, p.moth_speed * 6 / 10, p.moth_hit, p.moth_period, p.moth_range, p.moth_radius * 14 / 10, 0),
            PestKind::Damp => n(p.damp_hp, p.damp_armor, p.damp_speed, p.damp_hit, p.damp_period, p.damp_range, p.damp_radius, 0),
            // У луча нет здоровья для ударов, брони и размера: они от чисел не зависят.
            PestKind::Sunbeam => n(1, 0, p.sunbeam_speed, p.sunbeam_hit, p.sunbeam_period, p.sunbeam_range, 300, 0),
            PestKind::Cat => n(p.cat_hp, p.cat_armor, p.cat_speed, p.cat_hit, p.cat_period, p.cat_range, p.cat_radius, p.cat_knockback),
            // Босс стоит на месте и сам не бьёт: у него только здоровье и броня.
            PestKind::SunBoss => n(p.sun_boss_hp, p.sun_boss_armor, 0, 0, 0, 0, 700, 0),
            PestKind::FireBeam => n(1, 0, p.fire_beam_speed, p.fire_beam_hit, p.fire_beam_period, p.fire_beam_range, 300, 0),
        }
    }

    /// Урон вредителя по работе из этого материала, в процентах.
    pub fn against(&self, kind: PestKind, m: Material) -> i32 {
        let p = &self.pests;
        match (kind, m) {
            (PestKind::Moth | PestKind::Queen, Material::Cloth) => p.vs_moth_cloth,
            (PestKind::Mouse | PestKind::Thief | PestKind::Alpha, Material::Wood) => p.vs_mouse_wood,
            (PestKind::Cat, Material::Ceramic) => p.vs_cat_ceramic,
            (PestKind::Damp, Material::Wood | Material::Metal) => p.vs_damp_wood_metal,
            (PestKind::Damp, Material::Cloth) => p.vs_damp_cloth,
            (PestKind::Sunbeam | PestKind::FireBeam, Material::Resin) => p.vs_beam_resin,
            (PestKind::Sunbeam | PestKind::FireBeam, Material::Cloth) => p.vs_beam_cloth,
            _ => 100,
        }
    }

    /// Пыль за побитого вредителя.
    pub fn kill_dust(&self, kind: PestKind) -> i32 {
        let e = &self.economy;
        match kind {
            PestKind::Mouse => e.kill_dust_mouse,
            PestKind::Moth => e.kill_dust_moth,
            PestKind::Thief => e.kill_dust_mouse + 1,
            PestKind::Alpha => (e.kill_dust_cat / 2).max(3),
            PestKind::Queen => e.kill_dust_moth * 3,
            PestKind::Damp => e.kill_dust_damp,
            PestKind::Sunbeam => e.kill_dust_sunbeam,
            PestKind::Cat => e.kill_dust_cat,
            PestKind::SunBoss => e.kill_dust_sun_boss,
            PestKind::FireBeam => e.kill_dust_fire_beam,
        }
    }

    /// Пыль за выигранную волну `wave` (с нуля).
    pub fn wave_dust(&self, wave: u8) -> i32 {
        self.economy.wave_dust_base + self.economy.wave_dust_step * i32::from(wave)
    }

    /// Перезарядка способности в шагах.
    pub fn cooldown(&self, a: Action) -> u16 {
        let b = &self.abilities;
        let v = match a {
            Action::Shot => b.cooldown_shot,
            Action::Dash => b.cooldown_dash,
            Action::Area => b.cooldown_area,
            Action::Throw => b.cooldown_throw,
            Action::Slow => b.cooldown_slow,
            Action::Shield => b.cooldown_shield,
            Action::Heal => b.cooldown_heal,
        };
        v.clamp(0, i32::from(u16::MAX)) as u16
    }

    /// Цена предмета «Магазина».
    pub fn price(&self, item: Item) -> i32 {
        let e = &self.economy;
        match item {
            Item::ArmorAll => e.price_armor_all,
            Item::HealthAll => e.price_health_all,
            Item::DamageAll => e.price_damage_all,
            Item::HelperReach => e.price_helper_reach,
            Item::HelperArmor => e.price_helper_armor,
            Item::HeroSpeed => e.price_hero_speed,
            Item::HeroHealth => e.price_hero_health,
            Item::WorkShield => e.price_work_shield,
            Item::WorkArmor => e.price_work_armor,
            Item::StillGuard => e.price_still_guard,
            Item::ShieldLonger => e.price_shield_longer,
            Item::HealMore => e.price_heal_more,
            Item::AreaWider => e.price_area_wider,
            Item::SlowLonger => e.price_slow_longer,
            Item::Quicker => e.price_quicker,
            Item::ExtraLand => e.price_extra_land,
            Item::MothNet => e.price_moth_net,
            Item::MouseBane => e.price_mouse_bane,
            Item::Sponge => e.price_sponge,
            Item::Curtain => e.price_curtain,
            Item::CatBell => e.price_cat_bell,
            Item::Thorns => e.price_thorns,
            Item::DustMagnet => e.price_dust_magnet,
            Item::Pierce => e.price_pierce,
        }
    }

    /// Числа в жёстких пределах: сервер и страница не пропускают за них ничего.
    pub fn clamped(mut self) -> Self {
        self.clamp_hard();
        self
    }

    /// Числа харда вписаны в сами числа: скорости, лучи, огонь и цены
    /// умножены на его проценты. Здоровье и размер групп движок читает из
    /// `hard` отдельно. Вызывается один раз при начале партии.
    pub fn for_play(mut self, hard: bool) -> Self {
        if !hard {
            return self;
        }
        let h = self.hard.clone();
        let mul = |v: &mut i32, pct: i32| *v = *v * pct / 100;
        let p = &mut self.pests;
        for v in [&mut p.mouse_speed, &mut p.moth_speed, &mut p.damp_speed, &mut p.cat_speed] {
            mul(v, h.speed_percent);
        }
        for v in [&mut p.sunbeam_speed, &mut p.fire_beam_speed] {
            mul(v, h.beam_speed_percent);
        }
        let b = &mut self.boss;
        for v in [&mut b.intro, &mut b.period_1, &mut b.period_2, &mut b.period_3] {
            *v = *v * 100 / h.beam_rate_percent.max(1);
        }
        mul(&mut b.burn_hit, h.fire_percent);
        for v in [
            &mut self.weapons.price_crossbow,
            &mut self.weapons.price_shotgun,
            &mut self.weapons.price_boomerang,
            &mut self.weapons.price_ice,
            &mut self.weapons.price_chain,
            &mut self.weapons.price_pots,
            &mut self.weapons.price_laser,
            &mut self.weapons.price_mines,
            &mut self.weapons.price_flame,
            &mut self.weapons.price_ram,
            &mut self.weapons.price_magnet,
        ] {
            mul(v, h.price_percent);
        }
        let e = &mut self.economy;
        let prices = [
            &mut e.heal_price,
            &mut e.repair_price,
            &mut e.repair_step,
            &mut e.replace_price,
            &mut e.price_armor_all,
            &mut e.price_health_all,
            &mut e.price_damage_all,
            &mut e.price_helper_reach,
            &mut e.price_helper_armor,
            &mut e.price_hero_speed,
            &mut e.price_hero_health,
            &mut e.price_work_shield,
            &mut e.price_work_armor,
            &mut e.price_still_guard,
            &mut e.price_shield_longer,
            &mut e.price_heal_more,
            &mut e.price_area_wider,
            &mut e.price_slow_longer,
            &mut e.price_quicker,
            &mut e.price_extra_land,
            &mut e.price_moth_net,
            &mut e.price_mouse_bane,
            &mut e.price_sponge,
            &mut e.price_curtain,
            &mut e.price_cat_bell,
            &mut e.price_thorns,
            &mut e.price_dust_magnet,
            &mut e.price_pierce,
        ];
        for v in prices {
            mul(v, h.price_percent);
        }
        self
    }

    /// Описание числа по пути.
    pub fn field(path: &str) -> Option<Field> {
        Self::fields().into_iter().find(|f| f.path == path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_default_is_inside_its_ranges() {
        let b = Balance::default();
        for f in Balance::fields() {
            assert_eq!(b.get(&f.path), Some(f.default), "{}: по умолчанию не то число", f.path);
            assert!(f.hard.0 <= f.soft.0 && f.soft.1 <= f.hard.1, "{}: мягкий диапазон вне жёсткого", f.path);
            assert!((f.hard.0..=f.hard.1).contains(&f.default), "{}: значение по умолчанию за жёстким пределом", f.path);
            assert!(f.hard.1 <= 100_000, "{}: слишком большой жёсткий предел", f.path);
        }
    }

    #[test]
    fn against_reads_the_numbers() {
        let mut b = Balance::default();
        assert_eq!(b.against(PestKind::Mouse, Material::Wood), 125);
        assert_eq!(b.against(PestKind::Cat, Material::Ceramic), 150);
        assert_eq!(b.against(PestKind::Cat, Material::Wood), 100);
        b.set("pests.vsMouseWood", 300);
        b.set("pests.vsCatCeramic", 40);
        assert_eq!(b.against(PestKind::Mouse, Material::Wood), 300);
        assert_eq!(b.against(PestKind::Cat, Material::Ceramic), 40);
    }

    #[test]
    fn defaults_agree_with_the_constants_kept_elsewhere() {
        let b = Balance::default();
        assert_eq!(b.economy.heal_price, crate::shop::HEAL_PRICE);
        assert_eq!(b.economy.repair_price, crate::shop::REPAIR_PRICE);
        assert_eq!(b.economy.repair_step, crate::shop::REPAIR_STEP);
        assert_eq!(b.economy.repair_amount, crate::shop::REPAIR_AMOUNT);
        assert_eq!(b.economy.replace_price, crate::shop::REPLACE_PRICE);
        assert_eq!(b.lands.lands_max, crate::ground::LANDS_MAX as i32);
        assert_eq!(b.lands.lamp_hp, crate::ground::LAMP_HP);
        assert_eq!(b.lands.trap_uses, i32::from(crate::ground::TRAP_USES));
        assert_eq!(b.lands.trap_hit, crate::ground::TRAP_HIT);
        assert_eq!(b.lands.trap_reset, i32::from(crate::ground::TRAP_RESET));
        assert_eq!(b.lands.lamp_pull, crate::ground::LAMP_PULL);
    }

    #[test]
    fn paths_are_unique() {
        let mut seen = std::collections::HashSet::new();
        for f in Balance::fields() {
            assert!(seen.insert(f.path.clone()), "повтор: {}", f.path);
        }
    }

    #[test]
    fn clamped_pulls_numbers_back() {
        let mut b = Balance::default();
        b.set("pests.mouseSpeed", 0);
        b.set("boss.beamLife", 9_999_999);
        let b = b.clamped();
        assert_eq!(b.get("pests.mouseSpeed"), Some(1));
        assert_eq!(b.get("boss.beamLife"), Balance::field("boss.beamLife").map(|f| f.hard.1));
    }

    #[test]
    fn partial_json_keeps_the_rest_default() {
        let b = Balance::default();
        assert_eq!(b.get("boss.intro"), Some(90));
        assert_eq!(b.get("nothing.here"), None);
    }
}
