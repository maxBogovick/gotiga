//! Случай из зерна партии: splitmix64. Повтор с тем же зерном даёт те же числа
//! на любом процессоре, потому что здесь только целые операции.

pub fn next(seed: &mut u64) -> u64 {
    *seed = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *seed;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Целое в `[-spread, spread]`.
pub fn spread(seed: &mut u64, spread: i32) -> i32 {
    if spread <= 0 {
        return 0;
    }
    let width = (spread as u64) * 2 + 1;
    (next(seed) % width) as i32 - spread
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_same_numbers() {
        let (mut a, mut b) = (42u64, 42u64);
        for _ in 0..100 {
            assert_eq!(next(&mut a), next(&mut b));
        }
    }

    #[test]
    fn spread_stays_inside() {
        let mut s = 7u64;
        for _ in 0..1000 {
            let v = spread(&mut s, 2500);
            assert!((-2500..=2500).contains(&v));
        }
    }
}
