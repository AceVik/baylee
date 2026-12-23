//! The keyboard cursor in the chat: asked for from the composer, it walks
//! the head's buttons and the older tables, presses and deletes them, and
//! gives every key back.

use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;

use super::older::{FIRST, SECOND, THIRD, hear, sit};
use super::pane::Rig;
use super::table_chat::at_a_table;
use crate::outside::{OuterKeys, TellTheTable};
use crate::shellkit::focus::{self, FocusReport, Stop};
use crate::social::window::{Older, stops};
use crate::social::{ChatUi, keys};
use crate::{ChatDoor, Duel};

/// At the third table of the evening, the box with the caret, the shell's
/// walker and the chat's keys as the client runs them.
fn writing() -> Rig {
    let mut rig = at_a_table(1280.0);
    let app = &mut rig.app;
    app.init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<bevy::mesh::skinning::SkinnedMeshInverseBindposes>>()
        .init_resource::<ButtonInput<KeyCode>>()
        .add_plugins(bevy::camera::visibility::VisibilityPlugin);
    crate::outside::install(app);
    focus::install(app);
    keys::install(app);
    app.add_systems(
        Update,
        crate::lobby::outside::tell_the_table.in_set(TellTheTable),
    );
    hear(&mut rig, FIRST, "at the first");
    sit(&mut rig, Some(SECOND));
    hear(&mut rig, SECOND, "at the second");
    sit(&mut rig, Some(THIRD));
    rig.app.world_mut().resource_mut::<Duel>().chat_door = Some(ChatDoor::Chat);
    rig.frames(4);
    rig
}

fn key(rig: &mut Rig, code: KeyCode, logical: &Key, held: Option<KeyCode>) {
    let world = rig.app.world_mut();
    // The key itself comes with its message, as winit's does: pressed here as
    // well it would be no news by the time the systems look.
    let mut codes = world.resource_mut::<ButtonInput<KeyCode>>();
    codes.reset_all();
    if let Some(held) = held {
        codes.press(held);
    }
    world.write_message(KeyboardInput {
        key_code: code,
        logical_key: logical.clone(),
        state: ButtonState::Pressed,
        text: None,
        repeat: false,
        window: Entity::PLACEHOLDER,
    });
    rig.frames(1);
    rig.app
        .world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .reset_all();
    rig.frames(3);
}

fn tab(rig: &mut Rig) {
    key(rig, KeyCode::Tab, &Key::Tab, None);
}

fn enter(rig: &mut Rig) {
    key(rig, KeyCode::Enter, &Key::Enter, None);
}

fn escape(rig: &mut Rig) {
    key(rig, KeyCode::Escape, &Key::Escape, None);
}

fn delete(rig: &mut Rig) {
    key(rig, KeyCode::Delete, &Key::Delete, None);
}

/// `Alt`+`↑`, from the box to the buttons.
fn to_the_buttons(rig: &mut Rig) {
    let alt = Some(KeyCode::AltLeft);
    key(rig, KeyCode::ArrowUp, &Key::ArrowUp, alt);
}

fn at(rig: &Rig) -> Option<(&'static str, u16)> {
    let report = rig.app.world().resource::<FocusReport>();
    report.stop.map(|stop| {
        assert_eq!(stop.table, stops::ORDER.name);
        assert!(report.visible, "the ring shows where it stands");
        (stop.id, stop.item)
    })
}

fn ui(rig: &Rig) -> &ChatUi {
    rig.app.world().resource::<ChatUi>()
}

fn held_from_the_game(rig: &Rig) -> bool {
    rig.app.world().resource::<OuterKeys>().hold_the_table()
}

fn older(rig: &Rig) -> usize {
    rig.machine().older_tables().len()
}

#[test]
fn the_cursor_comes_when_it_is_asked_for_and_goes_a_step_at_a_time() {
    let mut rig = writing();
    let world = rig.app.world_mut();
    let worn = world.query::<&Stop>().iter(world).count();
    assert_eq!(worn, 0, "an open chat takes no key by itself");

    to_the_buttons(&mut rig);
    assert!(!ui(&rig).typing && held_from_the_game(&rig));
    let mut walked = vec![at(&rig)];
    for _ in 0..2 {
        tab(&mut rig);
        walked.push(at(&rig));
    }
    let head = ["older", "close", "older"].map(|id| Some((id, 0)));
    assert_eq!(walked, head, "the head's buttons, as they are drawn");

    enter(&mut rig);
    assert_eq!(ui(&rig).older, Some(Older::List));
    assert_eq!(at(&rig), Some(("row", 0)), "on the newest table");
    key(&mut rig, KeyCode::ArrowDown, &Key::ArrowDown, None);
    assert_eq!(at(&rig), Some(("row", 1)));
    enter(&mut rig);
    assert_eq!(ui(&rig).older, Some(Older::Table(FIRST.into())));
    assert_eq!(at(&rig), Some(("back", 0)));

    escape(&mut rig);
    assert_eq!(at(&rig), Some(("row", 1)), "the row it was read from");
    escape(&mut rig);
    assert_eq!((&ui(&rig).older, at(&rig)), (&None, Some(("older", 0))));
    escape(&mut rig);
    assert_eq!(at(&rig), None);
    assert!(!held_from_the_game(&rig), "every key is the game's again");
}

#[test]
fn an_older_table_is_deleted_by_the_delete_key_on_its_second_press() {
    let mut rig = writing();
    to_the_buttons(&mut rig);
    enter(&mut rig);
    delete(&mut rig);
    assert_eq!(older(&rig), 2, "asked first");
    assert_eq!(at(&rig), Some(("row", 0)), "and the cursor stays");
    escape(&mut rig);
    assert_eq!(ui(&rig).older_armed, None, "Esc takes the question back");
    assert_eq!(ui(&rig).older, Some(Older::List));

    delete(&mut rig);
    assert_eq!(older(&rig), 2);
    delete(&mut rig);
    assert_eq!(older(&rig), 1);
    assert_eq!(rig.machine().older_tables()[0].game, FIRST);
    assert_eq!(at(&rig), Some(("row", 0)), "on the next one");
}

/// `Esc` in the box, or with the box left, shuts the window over the table;
/// the game hears neither, and has every key afterwards.
#[test]
fn escape_shuts_the_window_over_the_table() {
    let mut rig = writing();
    escape(&mut rig);
    assert!(!ui(&rig).open && !held_from_the_game(&rig));

    rig.app.world_mut().resource_mut::<Duel>().chat_door = Some(ChatDoor::Chat);
    rig.frames(4);
    rig.ui().typing = false;
    rig.frames(2);
    assert!(ui(&rig).open && !held_from_the_game(&rig));
    escape(&mut rig);
    assert!(!ui(&rig).open && !held_from_the_game(&rig));
}

/// A chat that goes from under the cursor takes no key along: shut by its
/// button in the tray, by the game's menu opening, or by a new table.
#[test]
fn a_chat_that_is_gone_gives_the_keys_back() {
    let ways: [fn(&mut Rig); 3] = [
        |rig| rig.app.world_mut().resource_mut::<Duel>().chat_door = Some(ChatDoor::Chat),
        |rig| rig.app.world_mut().resource_mut::<Duel>().game_menu = true,
        |rig| rig.ui().open = false,
    ];
    for (way, goes) in ways.into_iter().enumerate() {
        let mut rig = writing();
        to_the_buttons(&mut rig);
        assert!(ui(&rig).walking && held_from_the_game(&rig));
        goes(&mut rig);
        rig.frames(20);
        assert!(!ui(&rig).open, "{way}");
        assert!(!ui(&rig).walking && !held_from_the_game(&rig), "{way}");
    }
}
