use crate::{
    input::{Draft, Panel},
    tests::{
        app, control,
        layout::{bounds, layout},
        press, show, snapshot,
    },
};
use baylee_world_client_core::WorldClient;
use baylee_world_protocol::{Command as Intent, Event as UpdateEvent, decks};
use bevy::{
    input::{
        ButtonState,
        keyboard::{Key, KeyboardInput},
    },
    prelude::*,
};

fn sent(game: &mut App) -> Option<Intent> {
    game.world_mut()
        .resource_mut::<WorldClient>()
        .outbox
        .pop_front()
}

fn key(game: &mut App, code: KeyCode, text: &str) {
    game.world_mut().write_message(KeyboardInput {
        key_code: code,
        logical_key: Key::Character(text.into()),
        state: ButtonState::Pressed,
        text: Some(text.into()),
        repeat: false,
        window: Entity::PLACEHOLDER,
    });
    game.update();
}

#[test]
fn keyboard_and_dock_picks_send_the_same_intent_only_outside_the_editor() {
    let mut game = app();
    show(&mut game, UpdateEvent::View(snapshot()));
    for (slot, (code, letter)) in (0u8..).zip([
        (KeyCode::Digit1, "1"),
        (KeyCode::Digit2, "2"),
        (KeyCode::Digit3, "3"),
    ]) {
        press(&mut game, "deck-pick", slot);
        assert_eq!(sent(&mut game), Some(Intent::UseDeck(slot)));
        key(&mut game, code, letter);
        assert_eq!(sent(&mut game), Some(Intent::UseDeck(slot)));
    }
    key(&mut game, KeyCode::KeyB, "b");
    assert_eq!(game.world().resource::<Draft>().panel, Panel::Decks);
    assert!(control(&mut game, "deck-pick", 0).is_none());
    key(&mut game, KeyCode::Digit2, "2");
    assert_eq!(sent(&mut game), None);
    press(&mut game, "deck-slot", 1);
    press(&mut game, "deck-save", 0);
    assert_eq!(sent(&mut game), Some(Intent::UseDeck(1)));
}

#[test]
fn saves_require_owned_copies_and_acknowledgements_preserve_later_edits() {
    let mut game = app();
    let mut view = snapshot();
    show(&mut game, UpdateEvent::View(view.clone()));
    press(&mut game, "decks", 0);
    press(&mut game, "deck-add", 0);
    assert!(control(&mut game, "deck-revert", 0).is_none());
    press(&mut game, "deck-cut", 0);
    press(&mut game, "deck-save", 0);
    assert_eq!(sent(&mut game), None);
    press(&mut game, "deck-add", 13);
    press(&mut game, "deck-save", 0);
    let mut counts = decks::starter(0, false).unwrap();
    counts[0] -= 1;
    counts[13] += 1;
    assert_eq!(
        sent(&mut game),
        Some(Intent::SaveDeck {
            slot: 0,
            counts: counts.to_vec()
        })
    );
    press(&mut game, "deck-add", 24);
    press(&mut game, "deck-slot", 2);
    assert!(control(&mut game, "deck-revert", 0).is_none());
    view.me.revision += 1;
    view.me.decks[0] = counts.to_vec();
    show(&mut game, UpdateEvent::View(view.clone()));
    press(&mut game, "deck-slot", 0);
    assert_eq!(
        game.world().resource::<Draft>().deck.counts(&view.me)[24],
        1
    );
    press(&mut game, "deck-revert", 0);
    assert_eq!(
        game.world().resource::<Draft>().deck.counts(&view.me),
        counts
    );
    press(&mut game, "deck-reset", 0);
    press(&mut game, "deck-save", 0);
    assert_eq!(
        sent(&mut game),
        Some(Intent::SaveDeck {
            slot: 0,
            counts: vec![]
        })
    );
    view.me.revision += 1;
    view.me.decks[0].clear();
    show(&mut game, UpdateEvent::View(view));
    assert!(control(&mut game, "deck-revert", 0).is_none());
    press(&mut game, "deck-cut", 0);
    show(&mut game, UpdateEvent::View(snapshot()));
    assert!(control(&mut game, "deck-revert", 0).is_none());
}

#[test]
fn restoring_while_save_is_in_flight_keeps_the_restored_starter() {
    let mut game = app();
    let mut view = snapshot();
    show(&mut game, UpdateEvent::View(view.clone()));
    press(&mut game, "decks", 0);
    press(&mut game, "deck-add", 13);
    press(&mut game, "deck-save", 0);
    let Some(Intent::SaveDeck { slot: 0, counts }) = sent(&mut game) else {
        panic!("expected edited deck");
    };
    press(&mut game, "deck-reset", 0);
    view.me.revision += 1;
    view.me.decks[0] = counts;
    show(&mut game, UpdateEvent::View(view));
    press(&mut game, "deck-save", 0);
    assert_eq!(
        sent(&mut game),
        Some(Intent::SaveDeck {
            slot: 0,
            counts: vec![]
        })
    );
}

#[test]
fn german_dock_and_collection_controls_fit_desktop_widths() {
    for size in [UVec2::new(1280, 720), UVec2::new(1920, 1080)] {
        let mut game = layout(size);
        let mut view = snapshot();
        view.me.at = view.npcs[0].at;
        show(&mut game, UpdateEvent::View(view));
        game.update();
        let talk = control(&mut game, "interact", 0).unwrap();
        let prompt = bounds(game.world(), talk);
        let mut edge = size.as_vec2().x * 0.34;
        for (id, index) in [
            ("deck-pick", 0),
            ("deck-pick", 1),
            ("deck-pick", 2),
            ("decks", 0),
        ] {
            let entity = control(&mut game, id, index).unwrap();
            let rect = bounds(game.world(), entity);
            assert!(
                rect.min.x >= edge
                    && rect.max.cmple(size.as_vec2()).all()
                    && rect.min.y > prompt.max.y,
                "{rect:?}"
            );
            edge = rect.max.x;
        }
        let bag = control(&mut game, "inventory", 0).unwrap();
        assert!(edge < bounds(game.world(), bag).min.x);
        press(&mut game, "decks", 0);
        press(&mut game, "deck-add", 13);
        game.update();
        for index in 0..decks::CARDS.len() {
            let entity = control(&mut game, "deck-add", u8::try_from(index).unwrap()).unwrap();
            let rect = bounds(game.world(), entity);
            assert!(
                rect.min.x >= 0. && rect.max.x <= size.as_vec2().x,
                "{index} {rect:?}"
            );
            assert!(
                rect.width() >= 35. && rect.height() >= 35.,
                "{index} {rect:?}"
            );
        }
        for id in ["close", "deck-reset", "deck-revert", "deck-save"] {
            let entity = control(&mut game, id, 0).unwrap();
            let rect = bounds(game.world(), entity);
            assert!(
                rect.min.cmpge(Vec2::ZERO).all() && rect.max.cmple(size.as_vec2()).all(),
                "{id} {rect:?}"
            );
        }
    }
}
