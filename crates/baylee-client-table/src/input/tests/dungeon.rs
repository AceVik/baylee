//! A dungeon's map under keys and presses: nothing is sent by the first
//! one, and the map a player opens to look at sends nothing at all.
use super::press;
use crate::Duel;
use crate::input::dungeon::{keys, press_answer, press_card, show};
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

/// The map stands on the log's rung, so whatever stands before it has the
/// keys first, through the table's whole keyboard system: a letter typed
/// into the graveyard's filter is a letter, and a chooser's rows are walked.
#[test]
fn a_map_opened_to_look_takes_no_key_from_what_stands_before_it() {
    use super::dialog_keys::{a_key, under_the_keyboard};
    let d = || bevy::input::keyboard::Key::Character("d".into());
    let mut duel = asking(&[]);
    assert!(press_card(&mut duel, ObjectId::new(92, 0)));
    duel.browser.open();
    duel.browser.start_typing();
    let (mut app, window) = under_the_keyboard(duel);
    a_key(&mut app, window, KeyCode::KeyD, d(), Some("d"));
    let mut duel = app.world_mut().resource_mut::<Duel>();
    assert_eq!((duel.browser.filter(), duel.dungeons.read), ("d", None));
    duel.browser.stop_typing();
    a_key(&mut app, window, KeyCode::KeyD, d(), Some("d"));
    let duel = app.world_mut().resource_mut::<Duel>().into_inner();
    assert_eq!((duel.browser.filter(), duel.dungeons.read), ("d", Some(4)));
    duel.ability_menu = Some(ObjectId::new(5, 0));
    assert!(!key(duel, KeyCode::KeyD), "the ability sheet has the keys");
    duel.ability_menu = None;
    duel.granted_menu.open = true;
    assert!(!key(duel, KeyCode::KeyD), "the granted actions have them");
    duel.granted_menu.open = false;
    assert!(key(duel, KeyCode::KeyD));
}

/// A question that comes while the graveyard's filter is typed into: the rest
/// of the word goes on into the filter, its space included, and no room is
/// taken, let alone entered.
#[test]
fn a_map_that_comes_up_mid_word_is_not_answered_by_the_word() {
    use super::dialog_keys::{a_key, under_the_keyboard};
    use bevy::input::keyboard::Key;
    let mut duel = asking(&rooms());
    duel.browser.open();
    duel.browser.start_typing();
    let (mut app, window) = under_the_keyboard(duel);
    a_key(
        &mut app,
        window,
        KeyCode::KeyD,
        Key::Character("d".into()),
        Some("d"),
    );
    a_key(&mut app, window, KeyCode::Space, Key::Space, Some(" "));
    let mut duel = app.world_mut().resource_mut::<Duel>();
    assert_eq!((chosen(&duel), duel.outbox().len()), (None, 0));
    assert!(duel.browser.filter().starts_with('d'));
    duel.browser.stop_typing();
    a_key(
        &mut app,
        window,
        KeyCode::KeyD,
        Key::Character("d".into()),
        Some("d"),
    );
    assert_eq!(chosen(app.world().resource::<Duel>()), Some(0));
}

/// A room's badge pressed while a question stands opens no map behind it,
/// which would come up once the question is answered; folded away, the
/// question's own comes back.
#[test]
fn no_map_opens_behind_a_question() {
    let mut duel = asking(&rooms());
    let folded = |duel: &Duel| duel.decision_fold.is_folded(duel.decision_seq());
    show(&mut duel, Some(PlayerId::new(2)));
    assert_eq!((duel.dungeons.open, folded(&duel)), (None, false));
    duel.fold_decision();
    show(&mut duel, Some(PlayerId::new(2)));
    assert_eq!((duel.dungeons.open, folded(&duel)), (None, false));
}

/// Both digits of a hurried "2, 2" reach a map folded to its pill: the first
/// opens it, the second takes the room, and neither enters it.
#[test]
fn a_digit_on_a_folded_map_opens_it_and_takes_nothing() {
    let mut duel = asking(&rooms());
    duel.fold_decision();
    assert!(press_answer(&mut duel, 1));
    assert!(!duel.decision_fold.is_folded(duel.decision_seq()));
    assert_eq!((chosen(&duel), duel.outbox().len()), (None, 0));
    assert!(press_answer(&mut duel, 1));
    assert_eq!((chosen(&duel), duel.outbox().len()), (Some(1), 0));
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
