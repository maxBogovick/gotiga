//! Уровень обороны карты (TASKS-WORK-DEFENCE.md § 2): растёт за опыт навсегда, до
//! [`LEVEL_MAX`], и действует только в этом режиме. Улучшения, которые карта берёт
//! в партии, — в `upgrades.rs`.

pub const LEVEL_MAX: u8 = 10;

/// Опыт, нужный для уровня `level`: от уровня `l` до `l + 1` — 60 × `l`.
pub fn xp_for(level: u8) -> u32 {
    let l = u32::from(level.clamp(1, LEVEL_MAX));
    60 * (l - 1) * l / 2
}

/// Уровень обороны по накопленному опыту.
pub fn level_for(xp: u32) -> u8 {
    (1..=LEVEL_MAX).rev().find(|&l| xp >= xp_for(l)).unwrap_or(1)
}

/// Опыт каждой карты отряда за выигранную волну `wave` (с нуля).
pub fn wave_xp(wave: u8) -> u32 {
    10 + 2 * (u32::from(wave) + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_grow_and_stop() {
        assert_eq!(level_for(0), 1);
        assert_eq!(level_for(59), 1);
        assert_eq!(level_for(60), 2);
        assert_eq!(level_for(1_000_000), LEVEL_MAX);
        assert!((1..LEVEL_MAX).all(|l| xp_for(l) < xp_for(l + 1)));
    }
}
