//! Бонусы за состав (план роста, этап 5).

mod common;

use common::{card, setup};
use defence_core::card::CardStats;
use defence_core::team::{self, SquadBonus};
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

fn squad_game(cards: Vec<CardStats>) -> State {
    let mut st = setup(1, 3, 1, false);
    st.squad = cards.into_iter().map(|c| Member::new(c, 1)).collect();
    new_game(&st)
}

#[test]
fn a_bonus_changes_the_numbers() {
    let cards = vec![with("people", 1, ""), with("people", 3, ""), with("mages", 1, "")];
    let plain = squad_game(vec![with("", 1, ""), with("", 1, "heal"), with("", 1, "slow")]);
    let boosted = squad_game(cards);
    assert!(boosted.squad[0].max_hp > plain.squad[0].max_hp, "здоровье одной расы выше");
    assert!(boosted.squad[2].hit > plain.squad[2].hit || boosted.squad[2].max_hp >= plain.squad[2].max_hp);
    assert!(!boosted.bonuses.is_empty());
    assert!(plain.bonuses.is_empty(), "без расы, разной дальности и одинаковых помощников бонусов нет");
}

#[test]
fn replacing_a_helper_changes_the_bonus() {
    let mut s = squad_game(vec![with("people", 1, ""), with("people", 3, ""), with("mages", 1, "")]);
    assert!(s.bonuses.iter().any(|a| a.kind == SquadBonus::SameRace));
    s.phase = Phase::Ready;
    s.dust = 1000;
    s = command(s, &Command::Replace { slot: 1, card: Member::new(with("gnomes", 3, ""), 1) }).unwrap().0;
    assert!(s.bonuses.iter().all(|a| a.kind != SquadBonus::SameRace), "помощник другой расы — бонуса нет");
    assert_eq!(s.squad[0].team.health, 0);
}

#[test]
fn an_empty_bonus_is_not_written_into_the_save() {
    let s = squad_game(vec![with("", 1, ""), with("", 1, "heal"), with("", 1, "slow")]);
    let json = serde_json::to_string(&s).unwrap();
    assert!(!json.contains("\"bonuses\"") && !json.contains("\"team\""));
}
