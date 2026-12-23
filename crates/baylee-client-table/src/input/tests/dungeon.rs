//! A dungeon's map under keys and presses: nothing is sent by the first
//! one, and the map a player opens to look at sends nothing at all.
use super::press;
use crate::Duel;
use crate::input::dungeon::{keys, press_answer, press_card};
use baylee_client_core::prefs::Keymap;
use baylee_client_core::test_support::{ViewBuilder, token};
use baylee_core::dungeon::Dungeon;
use baylee_core::ids::{ObjectId, PlayerId};
use baylee_core::mana::ManaCost;
use baylee_core::types::TypeSet;
use baylee_engine::choice::{CastModeDesc, CastModeKind, Pending, PlayerAction};
use bevy::prelude::KeyCode;

fn asking(kinds: &[CastModeKind]) -> Duel {
    let mut duel = Duel::default();
    let mut view = ViewBuilder::new(3).build();
    for (seat, name) in [(0, "Undercity"), (2, "Tomb of Annihilation — Oubliette")] {
        let mut card = token(90 + seat, u8::try_from(seat).unwrap(), name, 0, 0);
        card.types = TypeSet::DUNGEON;
        view.command[seat as usize] = vec![card];
    }
    duel.receive_view(view);
    if !kinds.is_empty() {
        duel.receive_choice(Pending::ChooseCastMode {
            player: PlayerId::new(0),
            object: ObjectId::new(90, 0),
            options: (0..)
                .zip(kinds)
                .map(|(index, kind)| CastModeDesc {
                    index,
                    kind: *kind,
                    cost: ManaCost::ZERO,
                })
                .collect(),
        });
    }
    duel
}

fn rooms() -> [CastModeKind; 2] {
    [1, 2].map(|room| CastModeKind::DungeonRoom {
        dungeon: Dungeon::Undercity,
        room,
    })
}

fn key(duel: &mut Duel, code: KeyCode) -> bool {
    let held = press(code);
    keys(crate::keys::Fired::of(&held, &Keymap::standard()), duel)
}

fn chosen(duel: &Duel) -> Option<usize> {
    duel.interaction.as_ref().unwrap().chosen_index()
}

#[test]
fn the_keys_choose_a_room_and_then_enter_it() {
    let mut duel = asking(&rooms());
    assert!(crate::hud::sheet_asked(&duel), "the map opens by itself");
    assert!(key(&mut duel, KeyCode::Space));
    assert_eq!((chosen(&duel), duel.outbox().len()), (Some(0), 0));
    assert!(key(&mut duel, KeyCode::KeyD));
    assert_eq!(chosen(&duel), Some(1));
    assert!(key(&mut duel, KeyCode::ArrowLeft));
    assert_eq!(chosen(&duel), Some(0));
    assert!(key(&mut duel, KeyCode::ArrowRight));
    assert!(key(&mut duel, KeyCode::Enter));
    assert_eq!(duel.outbox(), [PlayerAction::ChooseMode(1)]);
}

#[test]
fn a_press_chooses_and_the_second_on_the_same_room_enters_it() {
    let mut duel = asking(&rooms());
    assert!(press_answer(&mut duel, 0));
    assert!(press_answer(&mut duel, 1));
    assert_eq!((chosen(&duel), duel.outbox().len()), (Some(1), 0));
    assert!(press_answer(&mut duel, 7), "no such room, and no other row");
    assert_eq!(chosen(&duel), Some(1));
    assert!(press_answer(&mut duel, 1));
    assert_eq!(duel.outbox(), [PlayerAction::ChooseMode(1)]);
}

#[test]
fn a_dungeon_to_enter_is_chosen_the_same_way() {
    let mut duel = asking(&Dungeon::ALL.map(CastModeKind::Dungeon));
    assert!(key(&mut duel, KeyCode::KeyD));
    assert!(key(&mut duel, KeyCode::KeyD));
    assert_eq!((chosen(&duel), duel.outbox().len()), (Some(1), 0));
    assert!(key(&mut duel, KeyCode::Space));
    assert_eq!(duel.outbox(), [PlayerAction::ChooseMode(1)]);
}

#[test]
fn a_map_opened_to_look_is_read_and_shut_again() {
    let mut duel = asking(&[]);
    assert!(!key(&mut duel, KeyCode::KeyD), "no map, no key taken");
    assert!(!press_card(&mut duel, ObjectId::new(5, 0)));
    let theirs = ObjectId::new(92, 0);
    assert!(press_card(&mut duel, theirs));
    assert_eq!(duel.dungeons.open, Some(PlayerId::new(2)));
    assert!(key(&mut duel, KeyCode::KeyD));
    assert_eq!(duel.dungeons.read, Some(4), "from the Oubliette on");
    assert!(!key(&mut duel, KeyCode::Space), "a look answers nothing");
    assert!(press_card(&mut duel, theirs), "its card shuts it");
    assert_eq!(duel.dungeons.open, None);
    assert!(duel.outbox().is_empty());
}

#[test]
fn a_question_folded_away_opens_again_from_the_dungeons_card() {
    let mut duel = asking(&rooms());
    let seq = duel.decision_seq();
    duel.decision_fold.toggle(seq);
    assert!(!key(&mut duel, KeyCode::KeyD), "a folded map takes no key");
    assert!(press_card(&mut duel, ObjectId::new(90, 0)));
    assert!(!duel.decision_fold.is_folded(duel.decision_seq()));
    assert_eq!(
        duel.dungeons.open, None,
        "one map, and it is the question's"
    );
}
