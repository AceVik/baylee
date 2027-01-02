//! The keyboard cursor in the chat: asked for from the composer, it walks
//! the head's buttons and the older tables, presses and deletes them, and
//! gives every key back.

use baylee_client_core::social::{ChatTab, ChatView, Intent};
use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;

use super::older::{FIRST, SECOND, THIRD, hear, sit};
use super::pane::Rig;
use super::table_chat::at_a_table;
use crate::outside::{OuterKeys, TellTheTable};
use crate::shellkit::focus::{self, FocusReport, Stop};
use crate::social::window::{ChatPress, Older, OlderPress, stops};
use crate::social::{ChatUi, SocialHost, keys};
use crate::{ChatDoor, Duel};

/// At the third table of the evening, the box with the caret, the shell's
/// walker and the chat's keys as the client runs them.
fn writing() -> Rig {
    writing_at(1280.0)
}

/// The same in a window `width` wide.
fn writing_at(width: f32) -> Rig {
    let mut rig = at_a_table(width);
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

/// Android tells of a real keyboard's Enter by the line break it makes. It sends
/// as everywhere, and with Shift it breaks the line.
#[test]
fn enter_on_a_keyboard_attached_to_a_phone_sends() {
    let mut rig = writing();
    rig.composer_says("first");
    rig.frames(2);
    let mut enter = |held| {
        let sign = Key::Character("\n".into());
        key(&mut rig, KeyCode::Enter, &sign, held);
        rig.machine().composer().text().to_owned()
    };
    assert_eq!(enter(Some(KeyCode::ShiftLeft)), "first\n");
    assert_eq!(enter(None), "", "it was sent");
}

/// The small window about what a tab shows goes before anything else does.
#[test]
fn escape_shuts_what_a_tab_shows_and_leaves_the_chat_open() {
    let mut rig = writing();
    let tab = rig.ui().tab();
    rig.app.world_mut().resource_mut::<ChatUi>().filters = Some(tab);
    rig.frames(2);
    escape(&mut rig);
    assert!(rig.ui().filters.is_none() && rig.ui().open);
}

/// `Alt`+`↑`, from the box to the buttons.
fn to_the_buttons(rig: &mut Rig) {
    let alt = Some(KeyCode::AltLeft);
    key(rig, KeyCode::ArrowUp, &Key::ArrowUp, alt);
}

/// On from wherever the cursor is, to the button `id`.
fn go_to(rig: &mut Rig, id: &str) {
    for _ in 0..12 {
        if at(rig).is_some_and(|(at, _)| at == id) {
            return;
        }
        tab(rig);
    }
    panic!("the walk never came to {id}");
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
fn command_tab_visits_the_unread_person_and_keeps_the_table_draft() {
    for modifier in [KeyCode::ControlLeft, KeyCode::SuperLeft] {
        let mut rig = writing();
        rig.composer_says("table draft");
        rig.bob_says("whisper");
        rig.frames(4);
        key(&mut rig, KeyCode::Tab, &Key::Tab, Some(modifier));
        assert_eq!(ui(&rig).view, super::pane::view(ChatTab::Private));
        assert!(rig.machine().composer().text().is_empty());
        super::table_chat::press(&mut rig, &ChatPress::Tab(ChatView::Fixed(ChatTab::Table)));
        assert_eq!(rig.machine().composer().text(), "table draft");
    }
}

#[test]
fn up_recalls_a_refusal_only_in_its_own_empty_box() {
    use baylee_client_core::social::Effect;
    use baylee_protocol::social::{Down, Up, Why};
    let mut rig = writing();
    super::table_chat::press(&mut rig, &ChatPress::Tab(ChatView::Fixed(ChatTab::Global)));
    rig.composer_says("let me try again");
    {
        let mut host = rig.app.world_mut().resource_mut::<SocialHost>();
        let m = host.machine.as_mut().unwrap();
        let now = crate::social::now_ms();
        let mut rng = super::OsEntropy;
        let req = m
            .act(Intent::Submit, now, &mut rng)
            .iter()
            .find_map(|e| match e {
                Effect::Up(Up::Global { req, .. }) => Some(*req),
                _ => None,
            })
            .expect("sent a lobby line");
        let _ = m.on_frame(
            Down::Refused {
                req: Some(req),
                why: Why::NotMember,
                missing: Vec::new(),
                extra: Vec::new(),
                message: None,
            },
            now,
            &mut rng,
        );
        // A later line in ordinary history must not win over the refusal.
        m.composer_mut().typed("later");
        m.composer_mut().sent();
    }
    assert!(rig.machine().composer().text().is_empty());
    key(&mut rig, KeyCode::ArrowUp, &Key::ArrowUp, None);
    assert_eq!(rig.machine().composer().text(), "let me try again");
    super::table_chat::press(&mut rig, &ChatPress::Tab(ChatView::Fixed(ChatTab::Table)));
    rig.composer_says("");
    key(&mut rig, KeyCode::ArrowUp, &Key::ArrowUp, None);
    assert_ne!(rig.machine().composer().text(), "let me try again");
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
    while walked.last() != Some(&Some(("close", 0))) && walked.len() < 12 {
        tab(&mut rig);
        walked.push(at(&rig));
    }
    let shown = rig.ui().view.clone();
    let place = crate::social::window::rail_order(rig.machine(), &shown, true)
        .iter()
        .position(|view| *view == shown)
        .and_then(|at| u16::try_from(at).ok())
        .expect("the tab shown stands");
    let head = [("tab", place), ("older", 0), ("close", 0)].map(Some);
    assert_eq!(walked[0], head[0], "on the tab shown");
    assert_eq!(walked[walked.len() - 2..], head[1..], "then the buttons");
    go_to(&mut rig, "older");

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
    go_to(&mut rig, "older");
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

/// A person's tab is picked with the arrows, closed, and brought back by the
/// next message, by the keyboard alone.
#[test]
fn a_persons_tab_is_picked_and_closed_by_the_keyboard() {
    let mut rig = writing();
    rig.bob_says("hello");
    rig.frames(4);
    let bob = super::pane::view(ChatTab::Private);
    let views = |rig: &Rig| rig.machine().views(&ui(rig).view, true);
    let place = views(&rig).iter().position(|view| *view == bob);
    let place = u16::try_from(place.expect("Bob has a tab")).expect("few tabs");

    to_the_buttons(&mut rig);
    for _ in 0..place {
        if at(&rig) == Some(("tab", place)) {
            break;
        }
        key(&mut rig, KeyCode::ArrowRight, &Key::ArrowRight, None);
    }
    assert_eq!(at(&rig), Some(("tab", place)));
    enter(&mut rig);
    assert_eq!(ui(&rig).view, bob, "picked");
    assert!(ui(&rig).typing, "and the box writes to it");

    to_the_buttons(&mut rig);
    assert_eq!(at(&rig), Some(("tab", place)), "on the tab shown");
    delete(&mut rig);
    assert_ne!(ui(&rig).view, bob, "closed");
    assert!(!views(&rig).contains(&bob));
    rig.bob_says("still there?");
    rig.frames(4);
    assert!(
        views(&rig).contains(&bob),
        "the next message brings it back"
    );
}

/// The rail scrolls, and the menu at its foot still lists every conversation
/// for the keyboard and pointer, on a phone held sideways as on a desk.
#[test]
fn many_people_are_picked_from_the_list_of_all_conversations() {
    for width in [844.0, 1280.0] {
        let mut rig = writing_at(width);
        let mut host = rig.app.world_mut().resource_mut::<SocialHost>();
        for nth in 1..=30 {
            host.act(Intent::Whisper {
                tag: format!("{nth:04x}"),
            });
            // A tab without a line stands while something begun waits in it.
            let machine = host.machine.as_mut().expect("Alice's machine");
            machine.composer_mut().typed("hello");
        }
        rig.frames(4);
        let more = ChatPress::Older(OlderPress::Talks);
        let views = rig.machine().views(&ui(&rig).view, true);
        // The last one's words are still in the box and not put by.
        assert_eq!(views.iter().filter(|view| view.is_person()).count(), 29);
        let row = |nth: usize| ChatPress::Tab(views[nth].clone());

        to_the_buttons(&mut rig);
        go_to(&mut rig, "more");
        enter(&mut rig);
        assert_eq!(ui(&rig).older, Some(Older::Talks), "at {width}");
        assert_eq!(at(&rig), Some(("row", 0)));
        for view in &views {
            let wanted = ChatPress::Tab(view.clone());
            assert!(controls(&mut rig, &wanted) > 0, "{view:?} is listed");
        }
        escape(&mut rig);
        assert_eq!(ui(&rig).older, None);
        assert_eq!(at(&rig), Some(("more", 0)), "back on its button");

        enter(&mut rig);
        let last = views.len() - 1;
        for _ in 0..last {
            key(&mut rig, KeyCode::ArrowDown, &Key::ArrowDown, None);
        }
        assert_eq!(at(&rig).map(|(id, _)| id), Some("row"));
        enter(&mut rig);
        assert_eq!(ui(&rig).older, None, "a pick shuts the list");
        assert_eq!(ui(&rig).view, views[last], "at {width}");
        assert!(matches!(ui(&rig).view, ChatView::With(_)));
        assert!(controls(&mut rig, &row(last)) > 0, "it stands in the row");

        super::table_chat::press(&mut rig, &more);
        super::table_chat::press(&mut rig, &row(last - 3));
        assert_eq!(ui(&rig).view, views[last - 3], "by the pointer");
        assert_eq!(ui(&rig).older, None);
    }
}

/// How many controls do `wanted`.
fn controls(rig: &mut Rig, wanted: &ChatPress) -> usize {
    let world = rig.app.world_mut();
    let mut drawn = world.query::<&ChatPress>();
    drawn.iter(world).filter(|press| *press == wanted).count()
}
