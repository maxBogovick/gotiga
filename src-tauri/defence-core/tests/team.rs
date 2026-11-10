//! Бонусы за состав и ступень «Против опасных работе» (план роста, этап 5).

mod common;

use common::{card, setup, setup_v2};
use defence_core::card::CardStats;
use defence_core::team::{self, SquadBonus};
use defence_core::tree::Upgrade;
use defence_core::*;

fn with(race: &str, reach: i32, verb: &str) -> CardStats {
    let mut c = card(5, 6, 1, reach, verb);
    c.race = race.to_string();
    c
}

fn kinds(cards: &[CardStats]) -> Vec<SquadBonus> {
    let refs: Vec<&CardStats> = cards.iter().collect();
    team::active(&refs).into_iter().map(|a| a.kind).collect()
}

#[test]
fn same_race_needs_two_of_a_race() {
    let two = [with("people", 1, ""), with("people", 3, ""), with("mages", 1, "")];
    assert!(kinds(&two).contains(&SquadBonus::SameRace));
    let apart = [with("people", 1, ""), with("gnomes", 3, ""), with("mages", 1, "")];
    assert!(!kinds(&apart).contains(&SquadBonus::SameRace));
    let none = [with("", 1, ""), with("", 3, ""), with("", 1, "")];
    assert!(!kinds(&none).contains(&SquadBonus::SameRace), "без расы бонуса нет");
}

#[test]
fn bonuses_follow_the_squad() {
    let apart = [with("people", 1, ""), with("gnomes", 3, ""), with("mages", 1, "")];
    let k = kinds(&apart);
    assert!(k.contains(&SquadBonus::NearAndFar));
    assert!(k.contains(&SquadBonus::ThreeRaces));
    let melee_only = [with("people", 1, ""), with("gnomes", 1, ""), with("mages", 1, "")];
    assert!(!kinds(&melee_only).contains(&SquadBonus::NearAndFar));
    let cover = [with("people", 1, "shield"), with("gnomes", 3, "heal"), with("mages", 1, "")];
    assert!(kinds(&cover).contains(&SquadBonus::ShieldAndHeal));
    let twins = [with("people", 1, ""), with("gnomes", 3, "heal"), with("mages", 1, "heal")];
    assert!(kinds(&twins).contains(&SquadBonus::TwinHelpers));
    let one = [with("people", 1, ""), with("gnomes", 3, "heal"), with("mages", 1, "slow")];
    assert!(!kinds(&one).contains(&SquadBonus::TwinHelpers));
}

fn squad_game(cards: Vec<CardStats>, v2: bool) -> State {
    let mut st = setup(1, 3, 1, false);
    st.squad = cards.into_iter().map(|c| if v2 { Member::v2(c, 1) } else { Member::from(c) }).collect();
    new_game(&st)
}

#[test]
fn a_bonus_changes_the_numbers_and_only_in_version_two() {
    let cards = vec![with("people", 1, ""), with("people", 3, ""), with("mages", 1, "")];
    let plain = squad_game(vec![with("", 1, ""), with("", 3, ""), with("", 1, "")], true);
    let boosted = squad_game(cards.clone(), true);
    assert!(boosted.squad[0].max_hp > plain.squad[0].max_hp, "здоровье одной расы выше");
    assert!(boosted.squad[2].hit > plain.squad[2].hit || boosted.squad[2].max_hp >= plain.squad[2].max_hp);
    assert!(!boosted.bonuses.is_empty());
    let old = squad_game(cards, false);
    assert!(old.bonuses.is_empty(), "прежнее дерево бонусов не получает");
}

#[test]
fn replacing_a_helper_changes_the_bonus() {
    let mut s = squad_game(vec![with("people", 1, ""), with("people", 3, ""), with("mages", 1, "")], true);
    assert!(s.bonuses.iter().any(|a| a.kind == SquadBonus::SameRace));
    s.phase = Phase::Ready;
    s.dust = 1000;
    s = command(s, &Command::Replace { slot: 1, card: Member::v2(with("gnomes", 3, ""), 1) }).unwrap().0;
    assert!(s.bonuses.iter().all(|a| a.kind != SquadBonus::SameRace), "помощник другой расы — бонуса нет");
    assert_eq!(s.squad[0].team.health, 0);
}

#[test]
fn melee_cards_get_the_danger_step_instead_of_speed() {
    let (t, _) = tree::draft2(&card(5, 6, 1, 1, ""));
    assert_eq!(t[2][1], Upgrade::Vs);
    let (t, _) = tree::draft2(&card(5, 6, 1, 3, ""));
    assert_eq!(t[2][1], Upgrade::Reach, "дальняя карта по-прежнему растёт в дальности");
}

#[test]
fn the_danger_step_hits_what_hurts_this_material() {
    let go = |take: bool| {
        let mut st = setup_v2(1, 3, 10, false);
        st.work.material = Material::Cloth;
        st.squad = vec![Member::v2(card(5, 6, 1, 1, ""), 10), Member::v2(card(4, 5, 0, 3, "slow"), 10), Member::v2(card(3, 7, 0, 2, "heal"), 10)];
        let mut s = new_game(&st);
        s.phase = Phase::Ready;
        s.squad[0].points = 9;
        if take {
            for _ in 0..2 {
                s = command(s, &Command::Upgrade { slot: 0, branch: 2 }).unwrap().0;
            }
        }
        (s.mods.danger, s.mods.danger_mask & PestKind::Moth.bit() != 0, s.mods.danger_mask & PestKind::Mouse.bit() != 0)
    };
    let (none, ..) = go(false);
    let (danger, moth, mouse) = go(true);
    assert_eq!(none, 0);
    assert_eq!(danger, balance::Balance::default().effects.vs_danger_percent);
    assert!(moth, "моль опасна ткани");
    assert!(!mouse, "мышь ткани не опаснее обычного");
}

#[test]
fn bonuses_do_not_write_into_old_saves() {
    let s = squad_game(vec![with("", 1, ""), with("", 3, ""), with("", 1, "")], false);
    let json = serde_json::to_string(&s).unwrap();
    assert!(!json.contains("\"bonuses\"") && !json.contains("\"team\"") && !json.contains("danger"));
}
