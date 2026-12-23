//! The chat in the waiting room: the one window in the place the page keeps
//! for it, folded where there is no room, away with the page, and the same
//! conversation once the game begins.

use baylee_client_core::social::{ChatTab, TabFilter};
use bevy::prelude::*;
use bevy::ui::UiGlobalTransform;

use super::older::{FIRST, SECOND, hear, rig, sit, take_a_seat};
use super::pane::Rig;
use crate::lobby::{LobbyState, ShellAsk};
use crate::shellkit::keys::ShellStack;
use crate::social::window::{ChatPress, RoomSlot};
use crate::social::{ChatUi, SocialHost, header_ask};
use crate::ui_button::testing;

/// Where the page keeps the place, in the tests' window.
const PLACE: Rect = Rect {
    min: Vec2::new(360.0, 430.0),
    max: Vec2::new(1250.0, 676.0),
};

/// The room of [`FIRST`] in a window `height` high, its page drawn.
fn in_the_room(height: f32) -> Rig {
    let mut rig = rig();
    rig.app.init_resource::<crate::social::zoom::Shell>();
    let world = rig.app.world_mut();
    let mut window = world.query::<&mut Window>().single_mut(world).unwrap();
    window.resolution.set(1280.0, height);
    // A page is scaled down to fit a small window, as on a phone.
    world.insert_resource(UiScale((height / 720.0).min(1.0)));
    take_a_seat(&mut rig, Some(FIRST), false);
    page(&mut rig);
    rig
}

/// Draws the page's empty place.
fn page(rig: &mut Rig) -> Entity {
    let slot = rig
        .app
        .world_mut()
        .spawn((
            RoomSlot,
            ComputedNode {
                size: PLACE.size(),
                ..default()
            },
            UiGlobalTransform::from_translation(PLACE.center()),
        ))
        .id();
    rig.frames(3);
    slot
}

fn ui(rig: &Rig) -> &ChatUi {
    rig.app.world().resource::<ChatUi>()
}

fn unread(rig: &Rig) -> u32 {
    rig.machine()
        .unread_where(&TabFilter::standard(ChatTab::Table))
        .0
}

fn folded(rig: &Rig) -> Option<bool> {
    let chat = rig.app.world().resource::<LobbyState>().room_chat.as_ref();
    chat.map(|chat| chat.folded)
}

fn controls(rig: &mut Rig, wanted: &ChatPress) -> Vec<Entity> {
    let world = rig.app.world_mut();
    let mut all = world.query::<(Entity, &ChatPress)>();
    all.iter(world)
        .filter_map(|(e, p)| (p == wanted).then_some(e))
        .collect()
}

fn press(rig: &mut Rig, wanted: &ChatPress) {
    let control = controls(rig, wanted)[0];
    testing::click(&mut rig.app, control);
    rig.frames(3);
}

fn ask(rig: &mut Rig) {
    rig.app
        .world_mut()
        .resource_scope(|world, mut host: Mut<SocialHost>| {
            let mut ui = world.resource_mut::<ChatUi>();
            header_ask(&mut host, &mut ui, ShellAsk::Chat);
        });
    rig.frames(2);
}

#[test]
fn it_stands_open_in_its_place_and_what_is_said_is_read() {
    let mut rig = in_the_room(720.0);
    assert_eq!(folded(&rig), Some(false), "the page is asked for the room");
    assert!(ui(&rig).shown() && ui(&rig).tab == ChatTab::Table);
    assert!(!ui(&rig).holds_keyboard(), "nobody asked to write");
    let root = rig.root();
    let node = rig.app.world().get::<Node>(root).unwrap();
    assert_eq!(
        (node.left, node.bottom, node.width, node.height),
        (
            Val::Px(PLACE.min.x),
            Val::Px(720.0 - PLACE.max.y),
            Val::Px(PLACE.width()),
            Val::Px(PLACE.height()),
        )
    );
    // Part of the page: nothing moves it or takes it away.
    assert_eq!(controls(&mut rig, &ChatPress::Close), []);

    hear(&mut rig, FIRST, "hello");
    rig.frames(3);
    assert_eq!(rig.rows().len(), 1);
    assert_eq!(unread(&rig), 0);
    let host = rig.app.world().resource::<SocialHost>();
    assert!(host.toasts.is_empty(), "no second copy over the page");
}

#[test]
fn it_goes_with_the_page_and_comes_back_as_it_was_left() {
    let mut rig = in_the_room(720.0);
    press(&mut rig, &ChatPress::Minimise);
    assert_eq!(folded(&rig), Some(true), "the seats get the room");
    hear(&mut rig, FIRST, "hello");
    rig.frames(3);
    assert_eq!(unread(&rig), 1, "counted on its head");

    let slots: Vec<Entity> = {
        let world = rig.app.world_mut();
        let mut all = world.query_filtered::<Entity, With<RoomSlot>>();
        all.iter(world).collect()
    };
    for slot in slots {
        rig.app.world_mut().despawn(slot);
    }
    rig.frames(3);
    assert!(!ui(&rig).open && !ui(&rig).shown(), "no window elsewhere");

    page(&mut rig);
    assert!(ui(&rig).open && !ui(&rig).shown(), "folded, as it was left");
    press(&mut rig, &ChatPress::Minimise);
    assert!(ui(&rig).shown());
    assert_eq!((folded(&rig), unread(&rig)), (Some(false), 0));

    // Another room is another chat, and stands open again.
    press(&mut rig, &ChatPress::Minimise);
    take_a_seat(&mut rig, Some(SECOND), false);
    rig.frames(3);
    assert!(ui(&rig).shown() && ui(&rig).tab == ChatTab::Table);
    assert_eq!(rig.rows(), [], "this room's history only");
}

#[test]
fn a_low_window_starts_with_its_head_alone_however_small_the_page_is_drawn() {
    let mut rig = in_the_room(390.0);
    assert_eq!(folded(&rig), Some(true));
    assert!(!ui(&rig).shown());
    press(&mut rig, &ChatPress::Tab(ChatTab::Table));
    assert!(ui(&rig).shown(), "a press on the tab opens it");
    assert_eq!(folded(&rig), Some(false));
}

/// The header's button and `Enter` lead into the field and never take the
/// chat away; a sheet over the page has the keys and hides what is said.
#[test]
fn asking_for_it_gives_the_caret_and_a_sheet_takes_it() {
    let mut rig = in_the_room(720.0);
    for _ in 0..2 {
        ask(&mut rig);
        assert!(ui(&rig).shown() && ui(&rig).typing);
    }
    let mut stack = ShellStack {
        live: true,
        ..ShellStack::default()
    };
    stack.stack.modal = true;
    rig.app.insert_resource(stack);
    rig.frames(2);
    assert!(!ui(&rig).holds_keyboard(), "Enter is the sheet's");
    hear(&mut rig, FIRST, "are you there?");
    rig.frames(3);
    assert_eq!(unread(&rig), 1, "it was said behind the sheet");
    rig.app.insert_resource(ShellStack::default());
    rig.frames(3);
    assert_eq!(unread(&rig), 0);
}

#[test]
fn it_goes_on_in_the_game_and_a_table_of_this_device_has_none() {
    let mut rig = in_the_room(720.0);
    hear(&mut rig, FIRST, "good luck");
    rig.frames(3);
    sit(&mut rig, Some(FIRST));
    rig.frames(3);
    assert_eq!(folded(&rig), None, "the room is over");
    assert!(ui(&rig).room.is_none() && !ui(&rig).open);
    let table = &rig.machine().conversations();
    let said = table.iter().find(|c| c.id.to_string().contains(FIRST));
    assert_eq!(said.map(|c| c.lines.len()), Some(1), "the same chat");

    let mut rig = in_the_room(720.0);
    let mut lobby = LobbyState::new();
    let _ = lobby.lobby.play_offline();
    rig.app.insert_resource(lobby);
    rig.frames(3);
    assert_eq!(folded(&rig), None);
    assert!(ui(&rig).room.is_none() && !ui(&rig).open);
}
