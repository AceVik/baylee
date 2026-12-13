use super::{Action, Chat, Tab, WorldChatFocus, feed::List};
use crate::{
    input::{Draft, ORDER, Panel},
    tests::{app, show, snapshot},
};
use baylee_client_table::shellkit::focus::{Activated, Stop};
use baylee_world_client_core::{Phase, WorldClient};
use baylee_world_protocol::{
    CHAT_LIMIT, ChatChannel, ChatMessage, Command as Intent, Event as UpdateEvent, Item, Member,
    Zone,
};
use bevy::{
    input::{
        ButtonState,
        keyboard::{Key, KeyboardInput},
    },
    prelude::*,
};

fn control(game: &mut App, id: &str) -> Option<Entity> {
    let world = game.world_mut();
    let mut buttons = world.query_filtered::<(Entity, &Stop), With<Action>>();
    buttons.iter(world).find_map(|(e, stop)| {
        assert!(ORDER.stops.contains(&stop.id));
        (stop.id == id).then_some(e)
    })
}

fn press(game: &mut App, id: &'static str) {
    let entity = control(game, id).unwrap_or_else(|| panic!("missing {id}"));
    game.world_mut().write_message(Activated {
        entity,
        stop: Stop::new(ORDER.name, id),
        by_key: true,
    });
    game.update();
}

fn key(game: &mut App, logical_key: Key) {
    let text = match &logical_key {
        Key::Character(s) => Some(s.clone()),
        _ => None,
    };
    game.world_mut().write_message(KeyboardInput {
        key_code: KeyCode::KeyX,
        logical_key,
        state: ButtonState::Pressed,
        text,
        repeat: false,
        window: Entity::PLACEHOLDER,
    });
    game.update();
}

#[test]
fn the_caret_owns_shortcuts_and_escape_and_sends_only_one_intent() {
    let mut game = app();
    show(&mut game, UpdateEvent::View(snapshot()));
    key(&mut game, Key::Enter);
    for value in ["i", "j", "m", "p", "ä"] {
        key(&mut game, Key::Character(value.into()));
    }
    assert_eq!(game.world().resource::<Draft>().panel, Panel::None);
    key(&mut game, Key::Escape);
    assert!(!game.world().resource::<WorldClient>().exit);
    assert!(game.world().resource::<WorldClient>().blocked);
    game.update();
    assert!(!game.world().resource::<WorldClient>().blocked);
    key(&mut game, Key::Enter);
    key(&mut game, Key::ArrowLeft);
    key(&mut game, Key::Character("x".into()));
    key(&mut game, Key::Enter);
    let client = game.world().resource::<WorldClient>();
    assert_eq!(client.outbox.len(), 1);
    assert_eq!(
        client.outbox[0],
        Intent::Chat {
            channel: ChatChannel::Zone,
            text: "ijmpxä".into()
        }
    );
    assert!(client.chat.is_empty());
    assert!(game.world().resource::<WorldChatFocus>().typing);
    game.update();
    assert!(!game.world().resource::<WorldChatFocus>().typing);
}

#[test]
fn enter_respects_tab_navigation_but_does_not_repeat_a_mouse_activation() {
    use bevy::input_focus::{FocusCause, InputFocus, InputFocusVisible};
    let mut game = app();
    show(&mut game, UpdateEvent::View(snapshot()));
    let entity = control(&mut game, "chat-minimize").unwrap();
    let world = game.world_mut();
    world
        .resource_mut::<InputFocus>()
        .set(entity, FocusCause::Pressed);
    world.write_message(Activated {
        entity,
        stop: Stop::new(ORDER.name, "chat-minimize"),
        by_key: true,
    });
    key(&mut game, Key::Enter);
    assert!(game.world().resource::<Chat>().typing);
    assert!(!game.world().resource::<Chat>().folded);
    key(&mut game, Key::Escape);

    let world = game.world_mut();
    world
        .resource_mut::<InputFocus>()
        .set(entity, FocusCause::Navigated);
    world.resource_mut::<InputFocusVisible>().0 = true;
    world.write_message(Activated {
        entity,
        stop: Stop::new(ORDER.name, "chat-minimize"),
        by_key: true,
    });
    key(&mut game, Key::Enter);
    assert!(!game.world().resource::<Chat>().typing);
    assert!(game.world().resource::<Chat>().folded);
}

#[test]
fn another_audience_never_inherits_a_draft() {
    let mut game = app();
    let mut view = snapshot();
    let member = Member {
        name: "Rae".into(),
        id: view.actors[0].id,
        zone: Zone::Forest,
        ready: true,
    };
    view.party = vec![member];
    show(&mut game, UpdateEvent::View(view.clone()));
    press(&mut game, "chat-party");
    key(&mut game, Key::Enter);
    key(&mut game, Key::Character("private".into()));
    press(&mut game, "chat-zone");
    assert!(game.world().resource::<Chat>().draft().is_empty());
    press(&mut game, "chat-party");
    assert_eq!(game.world().resource::<Chat>().draft().text(), "private");
    press(&mut game, "chat-send");
    assert_eq!(
        game.world_mut()
            .resource_mut::<WorldClient>()
            .outbox
            .pop_front(),
        Some(Intent::Chat {
            channel: ChatChannel::Party,
            text: "private".into()
        })
    );
    key(&mut game, Key::Enter);
    key(&mut game, Key::Character("secret".into()));
    view.party.clear();
    show(&mut game, UpdateEvent::View(view));
    assert!(control(&mut game, "chat-write").is_none());
    key(&mut game, Key::Enter);
    assert!(game.world().resource::<WorldClient>().outbox.is_empty());
    assert!(game.world().resource::<Chat>().draft().is_empty());
}

#[test]
fn reviewing_keeps_the_scroll_and_editor_and_blocking_removes_the_line() {
    use bevy::picking::{backend::HitData, hover::HoverMap, pointer::PointerId};
    let mut game = app();
    let view = snapshot();
    let message = |text: &str| {
        UpdateEvent::Chat(ChatMessage {
            channel: ChatChannel::Zone,
            name: "Rae".into(),
            tag: "00a1".into(),
            author: view.actors[0].id,
            text: text.into(),
        })
    };
    show(&mut game, UpdateEvent::View(view.clone()));
    let editor = control(&mut game, "chat-write");
    show(&mut game, message("hello"));
    let world = game.world_mut();
    let list = world
        .query_filtered::<Entity, With<List>>()
        .single(world)
        .unwrap();
    world.entity_mut(list).insert((
        ComputedNode {
            size: Vec2::new(360., 100.),
            content_size: Vec2::new(360., 500.),
            inverse_scale_factor: 1.,
            ..default()
        },
        ScrollPosition(Vec2::new(0., 75.)),
    ));
    let mut hover = HoverMap::default();
    hover.insert(
        PointerId::Mouse,
        [(list, HitData::new(Entity::PLACEHOLDER, 0., None, None))]
            .into_iter()
            .collect(),
    );
    game.insert_resource(hover);
    show(&mut game, message("again"));
    assert_eq!(control(&mut game, "chat-write"), editor);
    assert!(game.world().resource::<WorldClient>().blocked);
    assert!((game.world().get::<ScrollPosition>(list).unwrap().y - 75.).abs() < 0.1);
    press(&mut game, "chat-latest");
    assert!((game.world().get::<ScrollPosition>(list).unwrap().y - 400.).abs() < 0.1);
    let spans = |game: &mut App| {
        let world = game.world_mut();
        world
            .query::<&TextSpan>()
            .iter(world)
            .filter(|s| s.0 == "hello" || s.0 == "again")
            .count()
    };
    assert_eq!(spans(&mut game), 2);
    game.world_mut()
        .resource_mut::<WorldClient>()
        .retain_chat(|_| false);
    game.update();
    assert_eq!(spans(&mut game), 0);
}

#[test]
fn fold_shows_unread_and_the_log_uses_confirmed_events() {
    let mut game = app();
    let mut view = snapshot();
    show(&mut game, UpdateEvent::View(view.clone()));
    press(&mut game, "chat-minimize");
    assert!(control(&mut game, "chat-write").is_none());
    view.me.equipped.push(Item::Band);
    show(&mut game, UpdateEvent::View(view));
    assert!(game.world().resource::<Chat>().unread[Tab::Log as usize]);
    press(&mut game, "chat-log");
    assert!(!game.world().resource::<Chat>().unread[Tab::Log as usize]);
    assert!(control(&mut game, "chat-write").is_none());
    let world = game.world_mut();
    assert!(
        world
            .query::<&Text>()
            .iter(world)
            .any(|s| s.0.contains("Ring of Dew") || s.0.contains("Tauring"))
    );
    world.resource_mut::<WorldClient>().phase = Phase::Duel;
    game.update();
    assert!(control(&mut game, "chat-zone").is_none());
    game.world_mut().resource_mut::<WorldClient>().phase = Phase::Off;
    game.update();
    assert!(game.world().resource::<Chat>().owner.is_none());
}

#[test]
fn unicode_limit_preserves_the_tail_and_replacing_a_selection_frees_capacity() {
    let mut game = app();
    show(&mut game, UpdateEvent::View(snapshot()));
    press(&mut game, "chat-write");
    key(
        &mut game,
        Key::Character("ä".repeat(CHAT_LIMIT + 10).into()),
    );
    key(&mut game, Key::Home);
    key(&mut game, Key::Character("x".into()));
    assert_eq!(
        game.world().resource::<Chat>().draft().text(),
        "ä".repeat(CHAT_LIMIT)
    );
    game.world_mut().resource_mut::<Chat>().drafts[0].select_all();
    key(&mut game, Key::Character("ß".into()));
    assert_eq!(game.world().resource::<Chat>().draft().text(), "ß");
}
