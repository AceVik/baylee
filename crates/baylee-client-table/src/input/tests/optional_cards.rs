//! Cards none of which has to be taken, and the key that must not say so.
//!
//! "You may reveal a Swamp or Forest card from your hand. If you don't, this
//! land enters tapped" is asked in the moment the land was played, which is
//! the moment a player walks on with the pass key. That press sent the empty
//! answer: the land came down tapped, nothing on screen said it had asked,
//! and the player reported that no choice was offered (a Necroblossom Snarl
//! with a Swamp and an Overgrown Tomb in hand). The same held for every "you
//! may" about cards. None is still an answer, with a key and a button of its
//! own.

#[allow(clippy::wildcard_imports)] // this module's own vocabulary
use super::*;

use super::dialog_keys::{a_key, under_the_keyboard};
use baylee_engine::choice::ChoicePrompt;
use bevy::input::ButtonInput;
use bevy::input::keyboard::Key;
use bevy::input::keyboard::KeyboardInput;
use bevy::prelude::*;

/// "You may" about two cards, asked for `prompt`'s reason.
fn asked(prompt: ChoicePrompt) -> crate::Duel {
    crate::Duel {
        interaction: Some(baylee_client_core::interaction::Interaction::new(
            Pending::ChooseCards {
                player: PlayerId::new(0),
                options: vec![obj(3), obj(4)],
                min: 0,
                max: 1,
                prompt,
                total: None,
            },
            PlayerId::new(0),
        )),
        ..Default::default()
    }
}

fn press(duel: crate::Duel, key: KeyCode) -> Vec<PlayerAction> {
    let mut app = App::new();
    app.init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<crate::prefs::Prefs>()
        .init_resource::<crate::table::CameraRig>()
        .init_resource::<crate::settings::ClientSettings>()
        .add_message::<KeyboardInput>()
        .insert_resource(duel)
        .add_systems(Update, keyboard);
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(key);
    app.update();
    app.world().resource::<crate::Duel>().outbox().to_vec()
}

/// A land's price, a discard, a land put down, a permanent left tapped.
const REASONS: [ChoicePrompt; 5] = [
    ChoicePrompt::RevealOrEnterTapped,
    ChoicePrompt::Discard,
    ChoicePrompt::PutOntoBattlefield,
    ChoicePrompt::LeaveTapped,
    ChoicePrompt::Generic,
];

#[test]
fn the_pass_key_does_not_decline_a_choice_of_cards() {
    for reason in REASONS {
        for key in [KeyCode::Space, KeyCode::Enter] {
            assert_eq!(
                press(asked(reason), key),
                Vec::<PlayerAction>::new(),
                "{key:?} must not answer {reason:?} unread"
            );
        }
    }
}

#[test]
fn no_is_the_key_that_takes_none() {
    let nothing = PlayerAction::ChooseObjects { objects: vec![] };
    for reason in REASONS {
        assert_eq!(press(asked(reason), KeyCode::KeyN), vec![nothing.clone()]);
        // A card already picked is let go of: "no" is no.
        let mut duel = asked(reason);
        duel.interaction.as_mut().expect("asked").toggle(obj(4));
        assert_eq!(press(duel, KeyCode::KeyN), vec![nothing.clone()]);
    }
}

/// With nothing to choose there is nothing to miss: the key goes on.
#[test]
fn a_question_that_offers_no_card_is_confirmed_as_before() {
    let mut duel = asked(ChoicePrompt::Generic);
    duel.interaction = Some(baylee_client_core::interaction::Interaction::new(
        Pending::ChooseCards {
            player: PlayerId::new(0),
            options: vec![],
            min: 0,
            max: 1,
            prompt: ChoicePrompt::Generic,
            total: None,
        },
        PlayerId::new(0),
    ));
    assert_eq!(
        press(duel, KeyCode::Space),
        vec![PlayerAction::ChooseObjects { objects: vec![] }]
    );
}

#[test]
fn the_card_picked_is_sent_with_the_confirm_key() {
    let mut duel = asked(ChoicePrompt::RevealOrEnterTapped);
    duel.interaction.as_mut().expect("asked").toggle(obj(4));
    assert_eq!(
        press(duel, KeyCode::Space),
        vec![PlayerAction::ChooseObjects {
            objects: vec![obj(4)]
        }]
    );
}

/// Evidence has to add up, so "no" is no answer to it: it neither sends
/// anything nor lets go of what is picked.
#[test]
fn no_leaves_the_evidence_picked_so_far_alone() {
    let mut duel = asked(ChoicePrompt::Generic);
    let mut evidence = baylee_client_core::interaction::Interaction::new(
        Pending::ChooseCards {
            player: PlayerId::new(0),
            options: vec![obj(3), obj(4)],
            min: 0,
            max: 2,
            prompt: ChoicePrompt::Generic,
            total: Some(baylee_engine::choice::CardTotal {
                of: baylee_engine::choice::Measure::ManaValue,
                weights: vec![2, 4],
                at_least: Some(4),
                at_most: None,
            }),
        },
        PlayerId::new(0),
    );
    evidence.toggle(obj(3));
    duel.interaction = Some(evidence);
    let (mut app, window) = under_the_keyboard(duel);
    a_key(
        &mut app,
        window,
        KeyCode::KeyN,
        Key::Character("n".into()),
        Some("n"),
    );
    let duel = app.world().resource::<crate::Duel>();
    assert!(duel.outbox().is_empty());
    assert!(
        duel.interaction
            .as_ref()
            .expect("asked")
            .is_selected(obj(3))
    );
}

/// While the sheet's filter box holds the caret `N` is a letter of a name.
/// `Enter` leaves the box and `N` then takes none, which is what the button
/// says there (`tray::none_keys`).
#[test]
fn enter_leaves_the_filter_box_and_no_then_takes_none() {
    for typed in [false, true] {
        let mut duel = duel_searching(0);
        duel.browser.start_typing();
        let (mut app, window) = under_the_keyboard(duel);
        let no = |app: &mut App| {
            let letter = Key::Character("n".into());
            a_key(app, window, KeyCode::KeyN, letter, Some("n"));
        };
        if typed {
            no(&mut app);
            let duel = app.world().resource::<crate::Duel>();
            assert_eq!(duel.browser.filter(), "n");
            assert!(duel.outbox().is_empty(), "a letter is no answer");
        }
        a_key(&mut app, window, KeyCode::Enter, Key::Enter, None);
        assert!(!app.world().resource::<crate::Duel>().browser.is_typing());
        no(&mut app);
        let duel = app.world().resource::<crate::Duel>();
        assert!(duel.outbox().is_empty(), "there was a card to take");
        assert!(duel.none_is_asked(), "and nobody asked whether it is meant");
        no(&mut app);
        assert_eq!(
            app.world().resource::<crate::Duel>().outbox(),
            &[PlayerAction::ChooseObjects { objects: vec![] }]
        );
    }
}
