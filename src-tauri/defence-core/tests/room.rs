//! Размер комнаты: «Масштаб комнаты» ниже 100 % делает её больше, работа остаётся в центре.

mod common;

use common::setup;
use defence_core::*;

#[test]
fn percent_gives_even_cells_and_base_room_at_100() {
    assert_eq!(Room::for_percent(0), Room::default());
    assert_eq!(Room::for_percent(100), Room::default());
    assert_eq!(Room::for_percent(150), Room::default());
    let r = Room::for_percent(70);
    assert_eq!((r.cols, r.rows), (22, 14));
    for p in 40..100u16 {
        let r = Room::for_percent(p);
        assert!(r.cols % 2 == 0 && r.rows % 2 == 0, "{p}: {r:?}");
        assert!(r.cols >= 16 && r.cols <= 40 && r.rows >= 10 && r.rows <= 24, "{p}: {r:?}");
    }
}

#[test]
fn big_room_keeps_work_in_the_centre_and_pests_enter_at_its_edges() {
    let s = new_game(&defence_core::Setup { room_percent: 70, ..setup(7, 3, 4, false) });
    assert_eq!(s.room, Room::for_percent(70));
    let (s, ev) = begin_wave(s);
    // Карты стоят у работы в новом центре.
    assert_eq!((s.squad[0].x, s.squad[0].y), (s.room.cx(), s.room.cy() + 1800));
    assert!(ev.iter().any(|e| matches!(e, Event::WaveBegun { .. })));
}

#[test]
fn bot_plays_a_big_room_to_the_end() {
    let r = bot::run(&defence_core::Setup { room_percent: 70, ..setup(11, 3, 5, false) });
    assert!(r.cleared > 0 || !r.waves.is_empty());
}

#[test]
fn base_room_state_is_not_serialised() {
    let s = new_game(&setup(5, 3, 4, false));
    assert!(!serde_json::to_string(&s).unwrap().contains("\"room\""));
    let big = new_game(&defence_core::Setup { room_percent: 70, ..setup(5, 3, 4, false) });
    let back: State = serde_json::from_str(&serde_json::to_string(&big).unwrap()).unwrap();
    assert_eq!(back.room, big.room);
}
