//! The chat in the waiting room: the one window in the place the page keeps
//! for it, folded where there is no room, away with the page, and the same
//! conversation once the game begins.

use baylee_client_core::social::{ChatTab, ChatView, TabFilter};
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
            RoomSlot { beside: false },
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
    assert!(ui(&rig).shown() && ui(&rig).tab() == ChatTab::Table);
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
    assert!(ui(&rig).shown() && ui(&rig).tab() == ChatTab::Table);
    assert_eq!(rig.rows(), [], "this room's history only");
}

#[test]
fn a_low_window_starts_with_its_head_alone_however_small_the_page_is_drawn() {
    let mut rig = in_the_room(390.0);
    assert_eq!(folded(&rig), Some(true));
    assert!(!ui(&rig).shown());
    press(&mut rig, &ChatPress::Tab(ChatView::Fixed(ChatTab::Table)));
    assert!(ui(&rig).shown(), "a press on the tab opens it");
    assert_eq!(folded(&rig), Some(false));
}

/// The header's button and `Enter` lead into the field and never take the
/// chat away; a sheet that comes up over the page while one types takes the
/// keys, and hides what is said.
#[test]
fn asking_for_it_gives_the_caret_and_a_sheet_takes_it() {
    let mut rig = in_the_room(720.0);
    crate::lobby::shortcuts::install_stack(&mut rig.app);
    let sheet = |rig: &mut Rig, up: bool| {
        rig.app.world_mut().resource_mut::<LobbyState>().about_open = up;
        rig.frames(3);
    };
    for _ in 0..2 {
        ask(&mut rig);
        assert!(ui(&rig).shown() && ui(&rig).typing);
    }
    let stack = *rig.app.world().resource::<ShellStack>();
    assert!(!stack.live, "the lobby's keys are off while one types");
    sheet(&mut rig, true);
    assert!(!ui(&rig).holds_keyboard(), "Enter is the sheet's");
    hear(&mut rig, FIRST, "are you there?");
    rig.frames(3);
    assert_eq!(unread(&rig), 1, "it was said behind the sheet");
    sheet(&mut rig, false);
    assert_eq!(unread(&rig), 0);
}

/// `Enter` alone asks for the chat. `Ctrl`+`Enter` starts the table: where
/// that is refused the next one must not end in the chat.
#[test]
fn only_enter_alone_leads_into_the_field() {
    use bevy::input::ButtonState;
    use bevy::input::keyboard::{Key, KeyboardInput};
    let mut rig = in_the_room(720.0);
    crate::lobby::shortcuts::install_stack(&mut rig.app);
    rig.app
        .add_message::<crate::shellkit::keys::ShellFired>()
        .add_message::<KeyboardInput>()
        .add_systems(Update, super::super::lobby_side);
    rig.frames(2);
    let key = |rig: &mut Rig, code: KeyCode, logical: Key, state: ButtonState| {
        rig.app.world_mut().write_message(KeyboardInput {
            key_code: code,
            logical_key: logical,
            state,
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
    };
    let enter = |rig: &mut Rig| {
        for state in [ButtonState::Pressed, ButtonState::Released] {
            key(rig, KeyCode::Enter, Key::Enter, state);
            rig.frames(2);
        }
    };
    for (code, logical) in [
        (KeyCode::ControlLeft, Key::Control),
        (KeyCode::SuperRight, Key::Super),
        (KeyCode::AltLeft, Key::Alt),
        (KeyCode::ShiftLeft, Key::Shift),
    ] {
        key(&mut rig, code, logical.clone(), ButtonState::Pressed);
        rig.frames(1);
        enter(&mut rig);
        assert!(!ui(&rig).typing, "{logical:?} and Enter is no question");
        key(&mut rig, code, logical, ButtonState::Released);
        rig.frames(1);
    }
    enter(&mut rig);
    assert!(ui(&rig).typing);
}

/// What was begun at one table is not said at the next: it waits at its own.
#[test]
fn a_draft_stays_with_its_table() {
    for away in [false, true] {
        let mut rig = in_the_room(720.0);
        ask(&mut rig);
        let mut host = rig.app.world_mut().resource_mut::<SocialHost>();
        let composer = host.machine.as_mut().unwrap().composer_mut();
        composer.typed("my hand is weak");
        rig.frames(2);
        if away {
            take_a_seat(&mut rig, None, false);
            rig.frames(3);
        }
        take_a_seat(&mut rig, Some(SECOND), false);
        rig.frames(3);
        assert_eq!(rig.machine().composer().text(), "", "away first: {away}");
        take_a_seat(&mut rig, Some(FIRST), false);
        rig.frames(3);
        assert_eq!(rig.machine().composer().text(), "my hand is weak");
    }
}

/// Without a connection the chat has no window, but the page keeps its
/// halves, and the chat comes back as the player had left it.
#[test]
fn a_lost_connection_changes_neither_the_page_nor_the_fold() {
    for fold in [false, true] {
        let mut rig = in_the_room(720.0);
        let mut lobby = rig.app.world_mut().resource_mut::<LobbyState>();
        crate::lobby::page_testing::host(&mut lobby, FIRST, 2);
        rig.frames(2);
        if fold {
            press(&mut rig, &ChatPress::Minimise);
        }
        assert_eq!(folded(&rig), Some(fold));
        take_a_seat(&mut rig, None, false);
        rig.frames(5);
        assert_eq!(folded(&rig), Some(fold), "the page keeps the place");
        assert!(!ui(&rig).open && ui(&rig).room.is_none());
        take_a_seat(&mut rig, Some(FIRST), false);
        rig.frames(5);
        assert_eq!(folded(&rig), Some(fold));
        assert_eq!(ui(&rig).shown(), !fold);
    }
}

/// The real page and the real window over it, laid out for a window of
/// `size` pixels on a display of this scale: the chat's rectangle and the
/// seats', and whether the chat started folded.
fn whole_page(
    size: UVec2,
    scale: f32,
    step: crate::shellkit::TextSize,
    seats: u32,
) -> (Rect, Vec<Rect>, bool) {
    use crate::shellkit::{ShellMetrics, Viewport};
    use bevy::camera::{ComputedCameraValues, RenderTargetInfo};
    let (app, fonts) = crate::face::testing::layout_app();
    let window = Window {
        focused: true,
        resolution: bevy::window::WindowResolution::new(size.x, size.y)
            .with_scale_factor_override(scale),
        ..default()
    };
    let shown = Vec2::new(window.width(), window.height());
    let mut rig = Rig::over(app, fonts, window, true);
    let world = rig.app.world_mut();
    let window = world
        .query_filtered::<Entity, With<Window>>()
        .single(world)
        .unwrap();
    world.entity_mut(window).insert(bevy::window::PrimaryWindow);
    world.spawn((
        Camera2d,
        bevy::ui::IsDefaultUiCamera,
        Camera {
            computed: ComputedCameraValues {
                target_info: Some(RenderTargetInfo {
                    physical_size: size,
                    scale_factor: scale,
                }),
                ..default()
            },
            ..default()
        },
    ));
    let m = ShellMetrics::of(Viewport::desktop(shown.x, shown.y), step);
    world.insert_resource(crate::social::zoom::Shell(m));
    crate::lobby::page_testing::host(&mut world.resource_mut::<LobbyState>(), FIRST, seats);
    rig.app
        .add_systems(Update, crate::lobby::page_testing::draw_page);
    take_a_seat(&mut rig, Some(FIRST), false);
    rig.frames(12);
    let root = rig.root();
    let folded = folded(&rig).expect("the room has its chat");
    let world = rig.app.world_mut();
    let at = |world: &World, e| crate::shellkit::header::testing::bounds(world, e);
    let chat = at(world, root);
    let mut slots = world.query_filtered::<Entity, With<RoomSlot>>();
    let slot = slots.single(world).unwrap();
    let place = at(world, slot);
    let same = |a: Vec2, b: Vec2| (a - b).abs().max_element() <= 1.5;
    assert!(
        same(chat.min, place.min) && same(chat.max, place.max),
        "{size} at {scale}: the window {chat:?} fills its place {place:?}"
    );
    let mut cards = world.query_filtered::<Entity, With<crate::social::window::RoomSeat>>();
    let cards: Vec<_> = cards.iter(world).map(|e| at(world, e)).collect();
    assert_eq!(cards.len(), seats as usize);
    (chat, cards, folded)
}

/// Eight seats and five lines of chat, whole and above each other: on a 4K
/// display as it is and scaled by 1.75, on full HD and in the least window.
#[test]
fn eight_seats_stand_whole_above_the_open_chat_on_every_display() {
    use crate::shellkit::TextSize;
    for (size, scale) in [
        (UVec2::new(3840, 2160), 1.0),
        (UVec2::new(3840, 2160), 1.75),
        (UVec2::new(1920, 1080), 1.0),
        (UVec2::new(1600, 900), 1.0),
        (UVec2::new(1280, 720), 1.0),
    ] {
        let (chat, seats, folded) = whole_page(size, scale, TextSize::M, 8);
        let at = format!("{size} at {scale}: {chat:?} under {seats:?}");
        assert!(!folded, "{at}");
        assert!(chat.height() >= 224.0 * scale - 1.0, "{at}");
        let window = Rect::from_corners(Vec2::ZERO, size.as_vec2());
        for seat in &seats {
            assert!(seat.max.y <= chat.min.y, "{at}");
            assert!(
                window.contains(seat.min) && window.contains(seat.max),
                "{at}"
            );
        }
        assert!(window.contains(chat.max), "{at}");
    }
}

/// It starts folded where the seats and five lines have no room together,
/// not by the text's size alone.
#[test]
fn it_starts_open_where_the_seats_and_five_lines_fit() {
    use crate::shellkit::TextSize;
    let folded = |size, step, seats| whole_page(size, 1.0, step, seats).2;
    let small = UVec2::new(1280, 720);
    assert!(!folded(small, TextSize::M, 4));
    assert!(!folded(UVec2::new(1920, 1080), TextSize::Xl, 4));
    assert!(folded(small, TextSize::Xl, 8), "the seats would be cut");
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

/// A phone's keyboard and an input method write into the box that says it has
/// the caret (`SoftKeyboard::serve`), with the words it holds.
#[test]
fn the_box_with_the_caret_says_so() {
    use crate::softkeys::{Place, SoftKeyboard};
    let mut rig = in_the_room(720.0);
    rig.app
        .init_resource::<SoftKeyboard>()
        .add_systems(First, |mut keys: ResMut<SoftKeyboard>| {
            *keys = SoftKeyboard::default();
        })
        .add_systems(Update, crate::social::keys::has_the_caret);
    rig.frames(2);
    let served = |rig: &Rig| rig.app.world().resource::<SoftKeyboard>().served().cloned();
    assert_eq!(served(&rig), None);
    ask(&mut rig);
    let mut host = rig.app.world_mut().resource_mut::<SocialHost>();
    host.machine.as_mut().unwrap().composer_mut().typed("hello");
    rig.frames(2);
    let chat = served(&rig).unwrap();
    assert_eq!(
        (chat.place, &*chat.text, chat.cursor),
        (Place::Chat, "hello", 5)
    );

    let mut ui = rig.app.world_mut().resource_mut::<ChatUi>();
    ui.field = crate::social::Field::Find;
    ui.find.set("Ann", 3, None);
    rig.frames(1);
    let find = served(&rig).unwrap();
    assert_eq!((find.place, &*find.text), (Place::ChatFind, "Ann"));
    rig.app.world_mut().resource_mut::<ChatUi>().typing = false;
    rig.frames(1);
    assert_eq!(served(&rig), None);
}

/// While a phone's keyboard writes for the chat its window stands on it and keeps
/// inside the screen, and it comes down again with the keyboard.
#[cfg(feature = "dev-control")]
#[test]
fn the_window_stands_on_the_keyboard() {
    use crate::softkeys::{Place, SoftKeyboard};
    use baylee_client_core::lobby::FieldKind;
    use baylee_client_core::textbuf::TextBuffer;

    let mut rig = rig();
    rig.app.world_mut().resource_mut::<ChatUi>().open = true;
    rig.frames(3);
    let stands = |rig: &mut Rig| {
        let world = rig.app.world_mut();
        let mut windows = world.query_filtered::<&Node, With<crate::social::window::LobbyChat>>();
        let node = windows.single(world).unwrap();
        let (Val::Px(foot), Val::Px(height)) = (node.bottom, node.height) else {
            panic!("{:?}, {:?}", node.bottom, node.height);
        };
        (foot, foot + height)
    };
    let before = stands(&mut rig);
    assert!(before.0 < 300.0);

    let mut soft = SoftKeyboard::default();
    soft.pretend(300);
    rig.app.insert_resource(soft);
    rig.frames(2);
    assert_eq!(stands(&mut rig), before, "it writes for another field");

    let field = &TextBuffer::new("");
    let mut soft = rig.app.world_mut().resource_mut::<SoftKeyboard>();
    soft.serve(Place::Chat, FieldKind::Message, field);
    rig.frames(2);
    let raised = stands(&mut rig);
    assert!((raised.0 - 300.0).abs() < 0.5, "{raised:?}");
    assert!(raised.1 <= 720.0, "{raised:?}");

    rig.app.insert_resource(SoftKeyboard::default());
    rig.frames(2);
    assert_eq!(stands(&mut rig), before);
}

/// Of the little that a phone's keyboard leaves, a search keeps its own row and
/// gives the rest to what it found: the window's head and the box to write in are
/// back with the keyboard gone.
#[cfg(feature = "dev-control")]
#[test]
fn a_search_over_the_keyboard_leaves_the_room_to_what_it_found() {
    use crate::softkeys::{Place, SoftKeyboard};
    use baylee_client_core::lobby::FieldKind;
    use baylee_client_core::textbuf::TextBuffer;

    let mut rig = rig();
    rig.app.world_mut().resource_mut::<ChatUi>().open = true;
    rig.frames(3);
    press(&mut rig, &ChatPress::Search);
    rig.frames(2);
    // What a control stands in, up to the window.
    let seen = |rig: &mut Rig, wanted: &ChatPress| {
        let at = controls(rig, wanted)[0];
        let world = rig.app.world_mut();
        let mut parents = world.query::<&ChildOf>();
        let parents = parents.query(world);
        std::iter::once(at)
            .chain(parents.iter_ancestors(at))
            .all(|it| (world.get::<Node>(it)).is_none_or(|node| node.display != Display::None))
    };
    let all = |rig: &mut Rig| {
        [ChatPress::FocusSearch, ChatPress::Field, ChatPress::Gear].map(|it| seen(rig, &it))
    };
    assert_eq!(all(&mut rig), [true; 3]);

    let mut soft = SoftKeyboard::default();
    soft.pretend(300);
    soft.serve(Place::ChatHistory, FieldKind::Name, &TextBuffer::new(""));
    rig.app.insert_resource(soft);
    rig.frames(2);
    assert_eq!(all(&mut rig), [true, false, false]);

    rig.app.insert_resource(SoftKeyboard::default());
    rig.frames(2);
    assert_eq!(all(&mut rig), [true; 3]);
}
