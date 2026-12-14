use crate::tests::{
    app, control,
    layout::{bounds, layout},
    press, show, snapshot,
};
use baylee_client_table::shellkit::{KitHolds, focus::Stop};
use baylee_world_client_core::{Phase, WorldClient};
use baylee_world_protocol::{Command as Intent, Event as UpdateEvent};
use bevy::{
    input::{
        ButtonState,
        keyboard::{Key, KeyboardInput},
    },
    prelude::*,
};

fn key(game: &mut App, code: KeyCode, logical_key: Key) {
    game.world_mut().write_message(KeyboardInput {
        key_code: code,
        logical_key,
        state: ButtonState::Pressed,
        text: None,
        repeat: false,
        window: Entity::PLACEHOLDER,
    });
    game.update();
}

fn builder(game: &mut App) {
    key(game, KeyCode::KeyB, Key::Character("b".into()));
}

#[test]
fn keyboard_and_dock_picks_send_the_same_intent() {
    let mut game = app();
    show(&mut game, UpdateEvent::View(snapshot()));
    for (slot, (code, letter)) in (0u8..).zip([
        (KeyCode::Digit1, "1"),
        (KeyCode::Digit2, "2"),
        (KeyCode::Digit3, "3"),
    ]) {
        press(&mut game, "deck-pick", slot);
        key(&mut game, code, Key::Character(letter.into()));
        let mut client = game.world_mut().resource_mut::<WorldClient>();
        assert_eq!(client.outbox.pop_front(), Some(Intent::UseDeck(slot)));
        assert_eq!(client.outbox.pop_front(), Some(Intent::UseDeck(slot)));
        assert!(client.outbox.is_empty() && !client.deck_builder);
    }
}

#[test]
fn shell_builder_takes_exclusive_input_without_changing_the_active_slot_or_phase() {
    let mut game = app();
    let mut view = snapshot();
    view.me.starter = 2;
    show(&mut game, UpdateEvent::View(view));
    for keyboard in [false, true] {
        if keyboard {
            builder(&mut game);
        } else {
            press(&mut game, "decks", 0);
        }
        let world = game.world_mut();
        assert!(
            !world
                .query::<&Stop>()
                .iter(world)
                .any(|s| s.table == "adventure")
        );
        let client = world.resource::<WorldClient>();
        assert!(client.deck_builder && client.blocked && client.keyboard_blocked);
        assert_eq!(client.phase, Phase::Exploring);
        assert_eq!(client.view.as_ref().unwrap().me.starter, 2);
        key(&mut game, KeyCode::Digit2, Key::Character("2".into()));
        key(&mut game, KeyCode::Escape, Key::Escape);
        game.world_mut().resource_mut::<WorldClient>().deck_builder = false;
        game.update();
        let client = game.world().resource::<WorldClient>();
        assert!(client.outbox.is_empty() && !client.exit && !client.keyboard_blocked);
        assert!(control(&mut game, "decks", 0).is_some());
    }
}

#[test]
fn busy_or_modal_world_cannot_open_the_builder() {
    let mut game = app();
    let mut view = snapshot();
    view.paused = true;
    show(&mut game, UpdateEvent::View(view.clone()));
    builder(&mut game);
    assert!(!game.world().resource::<WorldClient>().deck_builder);
    view.paused = false;
    show(&mut game, UpdateEvent::View(view));
    game.world_mut().resource_mut::<KitHolds>().0 = true;
    press(&mut game, "decks", 0);
    assert!(!game.world().resource::<WorldClient>().deck_builder);
    game.world_mut().resource_mut::<KitHolds>().0 = false;
    press(&mut game, "inventory", 0);
    builder(&mut game);
    assert!(!game.world().resource::<WorldClient>().deck_builder);
    press(&mut game, "close", 0);
    show(&mut game, UpdateEvent::Dialogue(18));
    builder(&mut game);
    assert!(!game.world().resource::<WorldClient>().deck_builder);
}

#[test]
fn german_dock_fits_between_chat_and_inventory_below_interaction() {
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
    }
}
