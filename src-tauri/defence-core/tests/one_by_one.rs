//! Проверка по одному: каждое улучшение, предмет, награда и усиление даёт то, что обещает каталог.

use defence_core::one_by_one;

#[test]
fn every_upgrade_does_what_the_catalog_promises() {
    let all = one_by_one::probe_all();
    let mut bad = Vec::new();
    for p in &all {
        println!("{} {:?} ранг {}: {}", if p.ok { "ok " } else { "ПЛОХО" }, p.up, p.rank, p.note);
        if !p.ok {
            bad.push(format!("{:?} ранг {}: {}", p.up, p.rank, p.note));
        }
    }
    assert!(all.len() >= 90, "проверено {} опытов", all.len());
    assert!(bad.is_empty(), "улучшения не делают обещанного:\n{}", bad.join("\n"));
}

fn show(name: &str, checks: &[one_by_one::Check]) {
    let mut bad = Vec::new();
    for c in checks {
        println!("{} {name} {}: {}", if c.ok { "ok " } else { "ПЛОХО" }, c.name, c.note);
        if !c.ok {
            bad.push(format!("{}: {}", c.name, c.note));
        }
    }
    assert!(bad.is_empty(), "{name} не делают обещанного:\n{}", bad.join("\n"));
}

#[test]
fn every_shop_item_does_what_the_catalog_promises() {
    let checks = one_by_one::probe_items();
    assert_eq!(checks.len(), defence_core::shop::ALL.len());
    show("предметы", &checks);
}

#[test]
fn every_reward_does_what_the_catalog_promises() {
    let checks = one_by_one::probe_rewards();
    assert_eq!(checks.len(), 12);
    show("награды", &checks);
}

#[test]
fn every_boost_does_what_the_catalog_promises() {
    let checks = one_by_one::probe_boosts();
    assert_eq!(checks.len(), defence_core::Boost::ALL.len());
    show("усиления", &checks);
}

/// Проверка по одному берёт улучшение при тех числах, что заданы, а не при умолчаниях:
/// правка баланса, которая делает улучшение мёртвым, видна сразу.
#[test]
fn the_lab_sees_an_upgrade_made_dead_by_the_numbers() {
    use defence_core::balance::Balance;
    use defence_core::upgrades::Up;
    let normal = Balance::default();
    assert!(one_by_one::probe(Up::ShotStrong, 1, &normal).ok);
    let mut dead = Balance::default();
    dead.upgrades.shot_strong_percent = 0;
    let p = one_by_one::probe(Up::ShotStrong, 1, &dead);
    assert!(!p.ok, "улучшение с нулевым процентом признано рабочим: {}", p.note);
    let mut weak = Balance::default();
    weak.upgrades.shot_pierce = 0;
    assert!(!one_by_one::probe(Up::ShotPierce, 1, &weak).ok);
    // Предметы и награды берут числа из баланса тоже: предмет без прибавки — находка.
    let mut free = Balance::default();
    free.items.armor_all = 0;
    let checks = one_by_one::probe_items_with(&free);
    assert!(!checks.iter().find(|c| c.name == "ArmorAll").unwrap().ok);
    assert_eq!(one_by_one::probe_all(), one_by_one::probe_all_with(&Balance::default()));
}
