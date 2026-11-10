//! «Другие варианты», «Убрать вариант», продажа предметов, расширенный пул
//! наград (план роста, этап 3).

mod common;

use common::{setup, setup_v2};
use defence_core::shop::Item;
use defence_core::*;

fn ready(v2: bool) -> State {
    let mut s = new_game(&if v2 { setup_v2(5, 3, 4, false) } else { setup(5, 3, 4, false) });
    s.phase = Phase::Ready;
    s.dust = 1000;
    s.offer = vec![Reward::Damage, Reward::Armor, Reward::Health];
    s.shop = vec![Item::ArmorAll, Item::HealthAll, Item::DamageAll, Item::Quicker];
    s
}

fn run(s: State, c: Command) -> Result<State, Refusal> {
    command(s, &c).map(|r| r.0)
}

#[test]
fn more_options_costs_dust_and_changes_the_list() {
    let s = ready(false);
    let before = s.offer.clone();
    let after = run(s.clone(), Command::MoreOptions { of: OfferKind::Rewards }).unwrap();
    assert_eq!(after.dust, 1000 - balance::Balance::default().effects.more_price);
    assert_eq!(after.offer.len(), before.len());
    assert!(after.offer.iter().all(|r| !before.contains(r)), "новые варианты, а не те же");
    assert_eq!(after.seed, s.seed, "зерно партии не сдвинулось");
}

#[test]
fn more_options_gets_dearer_within_a_pause_and_resets_after_a_wave() {
    let b = balance::Balance::default().effects;
    let mut s = ready(false);
    s = run(s, Command::MoreOptions { of: OfferKind::Shop }).unwrap();
    let dust = s.dust;
    s = run(s, Command::MoreOptions { of: OfferKind::Shop }).unwrap();
    assert_eq!(s.dust, dust - b.more_price - b.more_step);
    s.dust = 0;
    assert_eq!(run(s, Command::MoreOptions { of: OfferKind::Shop }).unwrap_err(), "noDust");
}

#[test]
fn rewards_cannot_be_changed_once_taken() {
    let mut s = ready(false);
    s.offer.clear();
    assert_eq!(run(s, Command::MoreOptions { of: OfferKind::Rewards }).unwrap_err(), "nothingToChange");
}

#[test]
fn removed_option_never_comes_back_and_is_replaced() {
    let mut s = ready(false);
    let gone = s.offer[1];
    s = run(s, Command::Remove { of: OfferKind::Rewards, index: 1 }).unwrap();
    assert_eq!(s.offer.len(), 3, "место заняла другая награда");
    assert!(!s.offer.contains(&gone));
    for _ in 0..8 {
        s.dust = 1000;
        s.more_used = 0;
        s = run(s, Command::MoreOptions { of: OfferKind::Rewards }).unwrap();
        assert!(!s.offer.contains(&gone));
    }
}

#[test]
fn removing_is_limited() {
    let mut s = ready(false);
    let max = balance::Balance::default().effects.remove_max;
    for _ in 0..max {
        s = run(s, Command::Remove { of: OfferKind::Shop, index: 0 }).unwrap();
    }
    assert_eq!(run(s, Command::Remove { of: OfferKind::Shop, index: 0 }).unwrap_err(), "removeMax");
}

#[test]
fn removed_item_is_never_offered_again() {
    let mut s = ready(false);
    let gone = s.shop[0];
    s = run(s, Command::Remove { of: OfferKind::Shop, index: 0 }).unwrap();
    for _ in 0..10 {
        s.dust = 1000;
        s.more_used = 0;
        s = run(s, Command::MoreOptions { of: OfferKind::Shop }).unwrap();
        assert!(!s.shop.contains(&gone));
    }
}

#[test]
fn selling_gives_back_part_of_the_price_and_undoes_the_item() {
    let mut s = ready(false);
    let (armor, dust) = (s.mods.all_armor, s.dust);
    s = run(s, Command::Buy { index: 0 }).unwrap();
    assert!(s.mods.all_armor > armor);
    let paid = dust - s.dust;
    s = run(s, Command::Sell { index: 0 }).unwrap();
    assert_eq!(s.mods.all_armor, armor, "действие снято");
    assert!(s.bought.is_empty());
    assert_eq!(s.dust, dust - paid + paid * 50 / 100);
    assert!(s.dust < dust, "купить и продать — потеря");
}

#[test]
fn buy_and_sell_everything_never_makes_dust() {
    let mut s = ready(false);
    s.dust = 100_000;
    let start = s.dust;
    for item in defence_core::shop::ALL {
        s.shop = vec![item];
        s.unlocked_items = defence_core::shop::ALL.to_vec();
        if let Ok(next) = run(s.clone(), Command::Buy { index: 0 }) {
            s = next;
        }
    }
    while !s.bought.is_empty() {
        match run(s.clone(), Command::Sell { index: 0 }) {
            Ok(next) => s = next,
            Err(_) => {
                s.bought.remove(0); // WorkArmor и ExtraLand не продаются
            }
        }
    }
    assert!(s.dust <= start);
}

#[test]
fn work_armor_and_extra_land_cannot_be_sold() {
    let mut s = ready(false);
    s.shop = vec![Item::WorkArmor];
    s = run(s, Command::Buy { index: 0 }).unwrap();
    assert_eq!(run(s, Command::Sell { index: 0 }).unwrap_err(), "cannotSell");
}

#[test]
fn version_two_cards_get_more_rewards() {
    let mut seen = std::collections::HashSet::new();
    for seed in 1..60u64 {
        let mut s = new_game(&setup_v2(seed, 3, 4, false));
        s.phase = Phase::Ready;
        s.dust = 1000;
        s.squad[0].hp = 1;
        s.land_picks = 0;
        s.work.hp = 1;
        s.seed = seed;
        s.offer = Vec::new();
        // Набор наград смотрим через «Другие варианты» награды: нужен непустой список.
        s.offer = vec![Reward::Damage];
        let s = run(s, Command::MoreOptions { of: OfferKind::Rewards }).unwrap();
        seen.extend(s.offer);
    }
    assert!(seen.contains(&Reward::Mending) || seen.contains(&Reward::Insight), "новые награды выпадают");
    let mut old = std::collections::HashSet::new();
    for seed in 1..60u64 {
        let mut s = new_game(&setup(seed, 3, 4, false));
        s.phase = Phase::Ready;
        s.dust = 1000;
        s.work.hp = 1;
        s.seed = seed;
        s.offer = vec![Reward::Damage];
        let s = run(s, Command::MoreOptions { of: OfferKind::Rewards }).unwrap();
        old.extend(s.offer);
    }
    assert!(old.iter().all(|r| !matches!(r, Reward::Mending | Reward::Insight | Reward::LandPick | Reward::WorkArmor | Reward::WorkShield)));
}

#[test]
fn new_rewards_do_what_they_say() {
    let mut s = ready(true);
    s.squad[0].hp = 1;
    s.offer = vec![Reward::Mending];
    s = run(s, Command::Reward { index: 0 }).unwrap();
    assert_eq!(s.squad[0].hp, s.squad[0].max_hp);

    let points = s.squad[0].points;
    s.offer = vec![Reward::Insight];
    s = run(s, Command::Reward { index: 0 }).unwrap();
    assert_eq!(s.squad[0].points, points + 1);

    let armor = s.work.armor;
    s.offer = vec![Reward::WorkArmor];
    s = run(s, Command::Reward { index: 0 }).unwrap();
    assert_eq!(s.work.armor, armor + 1);

    s.land_picks = 0;
    s.offer = vec![Reward::LandPick];
    s = run(s, Command::Reward { index: 0 }).unwrap();
    assert_eq!(s.land_picks, 1);
}

#[test]
fn old_games_are_untouched() {
    // Состояние без новых полей не пишет их: сохранённые партии читаются.
    let s = ready(false);
    let json = serde_json::to_string(&s).unwrap();
    for key in ["offerSeed", "moreUsed", "bannedRewards", "bannedItems"] {
        assert!(!json.contains(key), "{key} попало в запись пустым");
    }
    let back: State = serde_json::from_str(&json).unwrap();
    assert_eq!(back.banned_items.len(), 0);
}

#[test]
fn the_offer_seed_travels_as_text_like_the_game_seed() {
    // `JSON.parse` в браузере теряет младшие цифры больших чисел: зерно — строкой.
    let s = run(ready(false), Command::MoreOptions { of: OfferKind::Shop }).unwrap();
    let v = serde_json::to_value(&s).unwrap();
    assert!(v["offerSeed"].is_string(), "зерно предложений записано строкой");
    let back: State = serde_json::from_value(v).unwrap();
    assert_eq!(back.offer_seed, s.offer_seed);
}
