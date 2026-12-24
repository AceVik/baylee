use super::*;
use baylee_cards::draft::{DraftRoom, DraftSource};
use baylee_core::generated::index::{FOREST, GRIZZLY_BEARS, PLAINS, WASTES};
use baylee_draft::Draft;

fn pod() -> Draft {
    let source = DraftSource::Cube {
        cards: vec!["90 Grizzly Bears".to_owned()],
    };
    Draft::new(&source, vec![false, true], 17).unwrap()
}

fn snapshot(draft: &Draft, id: &str) -> DraftLobby {
    DraftLobby {
        current: Some(DraftTable {
            room: DraftRoom {
                id: id.into(),
                name: "Pod".into(),
                seats: 2,
                players: vec!["Me".into(), "Bot".into()],
                product: None,
                locked: false,
            },
            host: true,
            view: draft.view(0),
            game_id: None,
            seconds_left: Some(20),
            round: 0,
            rounds: 1,
            opponent: None,
            waiting: false,
            done: false,
        }),
        ..DraftLobby::default()
    }
}

#[test]
fn a_click_targets_the_shown_pick_and_no_later_one() {
    let mut draft = pod();
    let mut desk = DraftDesk::default();
    let first = snapshot(&draft, "a");
    desk.sync(&first);
    assert!(!desk.add(PLAINS));
    assert!(desk.submit().is_none());
    let shown = first.current.as_ref().unwrap();
    assert!(pick(shown, 15).is_none());
    let DraftRequest::Act { id, action } = pick(shown, 0).unwrap() else {
        panic!()
    };
    assert_eq!(id, "a");
    draft.act(0, action.clone()).unwrap();
    assert!(draft.act(0, action).is_err());
    let next = snapshot(&draft, "a");
    let DraftRequest::Act { action, .. } = pick(next.current.as_ref().unwrap(), 0).unwrap() else {
        panic!()
    };
    draft.act(0, action).unwrap();
    assert_eq!(draft.view(0).unwrap().pick, 3);
}

#[test]
fn poll_preserves_edits_but_submission_freezes_the_authoritative_deck() {
    let mut draft = pod();
    for _ in 0..45 {
        draft.timeout();
    }
    let mut desk = DraftDesk::default();
    let mut before = snapshot(&draft, "a");
    desk.sync(&before);
    assert!(desk.editable());
    assert!(pick(before.current.as_ref().unwrap(), 0).is_none());
    assert_eq!(desk.count(GRIZZLY_BEARS), 23);
    assert_eq!(desk.available(GRIZZLY_BEARS), 22);
    assert!(!desk.add(WASTES));
    assert!(desk.remove(FOREST));
    assert!(desk.submit().is_none());
    before.current.as_mut().unwrap().seconds_left = Some(8);
    desk.sync(&before);
    assert_eq!(desk.count(FOREST), 16);
    assert!(desk.add(PLAINS));
    let DraftRequest::Act { action, .. } = desk.submit().unwrap() else {
        panic!()
    };
    draft.act(0, action).unwrap();
    desk.sync(&snapshot(&draft, "a"));
    desk.sync(&before);
    assert!(!desk.editable());
    assert!(desk.submit().is_none());
    assert!(!desk.add(PLAINS));
    assert!(!desk.remove(FOREST));
    assert_eq!(desk.main(), draft.view(0).unwrap().main);
    assert_eq!(desk.count(PLAINS), 1);
}

#[test]
fn duplicate_limits_and_land_station_follow_the_current_room() {
    let mut draft = pod();
    for _ in 0..45 {
        draft.timeout();
    }
    let mut desk = DraftDesk::default();
    desk.sync(&snapshot(&draft, "a"));
    for _ in 0..22 {
        assert!(desk.add(GRIZZLY_BEARS));
    }
    assert!(!desk.add(GRIZZLY_BEARS));
    assert!(desk.remove(GRIZZLY_BEARS));
    assert!(desk.add(GRIZZLY_BEARS));
    desk.reset();
    assert_eq!(desk.main().len(), 40);
    for _ in 40..MAX_MAIN {
        assert!(desk.add(PLAINS));
    }
    assert!(!desk.add(FOREST));
    desk.sync(&snapshot(&draft, "b"));
    assert_eq!(desk.main().len(), 40);
    assert_eq!(desk.count(PLAINS), 0);
    desk.sync(&DraftLobby::default());
    assert!(desk.main().is_empty());
    assert!(desk.submit().is_none());
}

/// A client that was closed while its player built goes on with that deck,
/// and never with one of another draft or one nobody could have drafted.
#[test]
fn a_deck_from_before_a_restart_is_taken_up() {
    let mut draft = pod();
    let mut picking = DraftDesk::default();
    picking.sync(&snapshot(&draft, "a"));
    picking.restore(vec![FOREST; 40]);
    assert!(picking.main().is_empty(), "nothing is built yet");
    while draft.phase() == DraftPhase::Picking {
        draft.timeout();
    }
    let building = snapshot(&draft, "a");
    let mut desk = DraftDesk::default();
    desk.sync(&building);
    let suggested = desk.main().to_vec();
    let drafted = draft.view(0).unwrap().pool.len();
    for wrong in [
        vec![GRIZZLY_BEARS; drafted + 1],
        vec![WASTES; 40],
        vec![FOREST; MAX_MAIN + 1],
    ] {
        desk.restore(wrong);
        assert_eq!(desk.main(), suggested);
    }
    let mine = [vec![GRIZZLY_BEARS; 3], vec![FOREST; 2]].concat();
    desk.restore(mine.clone());
    assert_eq!(desk.main(), mine, "a deck that is not finished as well");
    // The next reading of the same draft leaves it alone.
    desk.sync(&building);
    assert_eq!(desk.main(), mine);
}
