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

/// A glyph's presence in a text node says nothing about whether it sits
/// inside the visible part of a transcript. Measure the actual camera space.
fn assert_readable(game: &mut App, label: &str) {
    use crate::tests::layout::bounds;
    use bevy::text::TextLayoutInfo;
    game.update();
    game.update();
    let world = game.world_mut();
    let list = world
        .query_filtered::<Entity, With<List>>()
        .single(world)
        .unwrap();
    let clip = bounds(world, list);
    let (id, _, info) = world
        .query::<(Entity, &Text, &TextLayoutInfo)>()
        .iter(world)
        .find(|(_, text, _)| text.0.starts_with(label))
        .unwrap_or_else(|| panic!("missing visible transcript line {label}"));
    let rect = bounds(world, id);
    let viewport = world.get::<ComputedNode>(list).unwrap();
    assert!(
        !info.glyphs.is_empty()
            && info.size.x > 25.
            && info.size.y > 8.
            && info.size.y < 35.
            && rect.height() < 35.
            && rect.min.cmpge(clip.min).all()
            && rect.max.cmple(clip.max).all(),
        "{label} glyphs {:?}, rect {rect:?}, clip {clip:?}, content {:?}, scroll {:?}",
        info.size,
        viewport.content_size(),
        viewport.scroll_position
    );
}

#[test]
fn log_zone_and_party_text_fit_the_scroll_view_in_camera_space() {
    for size in [UVec2::new(1280, 720), UVec2::new(1920, 1080)] {
        let mut game = crate::tests::layout::layout(size);
        let mut view = snapshot();
        let author = view.actors[0].id;
        view.party = vec![
            Member {
                id: author,
                name: "Rae".into(),
                zone: Zone::Town,
                ready: true,
                people: baylee_world_protocol::People::default(),
                battling: false,
            },
            Member {
                id: view.me.id,
                name: "Mika".into(),
                zone: Zone::Town,
                ready: true,
                people: baylee_world_protocol::People::default(),
                battling: false,
            },
        ];
        show(&mut game, UpdateEvent::View(view.clone()));
        assert_readable(&mut game, "Sonnenhain betreten");
        assert_readable(&mut game, "Noch keine Nachrichten");
        let message = |channel| {
            UpdateEvent::Chat(ChatMessage {
                channel,
                author,
                name: "Rae".into(),
                tag: "00a1".into(),
                text: "Hallo Welt".into(),
            })
        };
        show(&mut game, message(ChatChannel::Zone));
        assert_readable(&mut game, "Rae#00a1");
        press(&mut game, "chat-party");
        show(&mut game, message(ChatChannel::Party));
        assert_readable(&mut game, "Rae#00a1");
        view.me.equipped.push(Item::Band);
        show(&mut game, UpdateEvent::View(view));
        press(&mut game, "chat-log");
        assert_readable(&mut game, "Tauring angelegt");
    }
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
fn private_replies_stay_in_the_whisper_channel_and_names_open_profiles() {
    use super::feed::Author;
    use bevy::{
        camera::{ManualTextureViewHandle, NormalizedRenderTarget},
        picking::{
            backend::HitData,
            events::{Pointer, PointerClick},
            pointer::{Location, PointerButton, PointerId},
        },
    };

    let mut game = app();
    let view = snapshot();
    let owner = view.me.id;
    let sender = uuid::Uuid::now_v7();
    show(&mut game, UpdateEvent::View(view));
    show(
        &mut game,
        UpdateEvent::Chat(ChatMessage {
            channel: ChatChannel::Whisper(owner),
            author: sender,
            name: "Rae".into(),
            tag: "00a1".into(),
            text: "Meet me at the gate?".into(),
        }),
    );
    assert!(matches!(game.world().resource::<Chat>().tab, Tab::Zone));
    press(&mut game, "chat-whisper");
    let world = game.world_mut();
    let name = world
        .query_filtered::<Entity, With<Author>>()
        .single(world)
        .unwrap();
    let click = |button| PointerClick {
        entity: name,
        pointer: Pointer::new(
            PointerId::Mouse,
            Location {
                target: NormalizedRenderTarget::TextureView(ManualTextureViewHandle(1)),
                position: Vec2::ZERO,
            },
        ),
        button,
        hit: HitData::new(Entity::PLACEHOLDER, 0., None, None),
        duration: default(),
        count: 1,
    };
    world.trigger(click(PointerButton::Primary));
    game.update();
    key(&mut game, Key::Character("Yes.".into()));
    key(&mut game, Key::Enter);
    assert_eq!(
        game.world().resource::<WorldClient>().outbox,
        [Intent::Chat {
            channel: ChatChannel::Whisper(sender),
            text: "Yes.".into(),
        }]
    );
    game.world_mut().trigger(click(PointerButton::Secondary));
    assert_eq!(game.world().resource::<WorldClient>().social, Some(sender));
}

#[test]
fn guild_sheet_submits_a_name_and_requires_a_second_press_to_leave() {
    use crate::tests::press as choose;
    use baylee_world_protocol::{Guild, GuildCommand, GuildMember, GuildView};
    let mut game = app();
    let view = snapshot();
    let me = view.me.id;
    let other = view.actors[0].id;
    let id = uuid::Uuid::now_v7();
    show(&mut game, UpdateEvent::View(view));
    key(&mut game, Key::Character("g".into()));
    assert_eq!(game.world().resource::<Draft>().panel, Panel::Guild);
    choose(&mut game, "guild-name", 0);
    for letter in ["G", "i", "l", "d", "e"] {
        key(&mut game, Key::Character(letter.into()));
    }
    key(&mut game, Key::Enter);
    choose(&mut game, "guild-found", 0);
    assert_eq!(
        game.world_mut()
            .resource_mut::<WorldClient>()
            .outbox
            .pop_front(),
        Some(Intent::Guild(GuildCommand::Found("Gilde".into())))
    );
    show(
        &mut game,
        UpdateEvent::Guild(GuildView {
            me,
            guild: Some(Guild {
                id,
                name: "Gilde".into(),
                members: vec![GuildMember {
                    id: me,
                    name: "Sol".into(),
                    online: true,
                }],
            }),
            ..default()
        }),
    );
    choose(&mut game, "guild-invite", 0);
    assert_eq!(
        game.world_mut()
            .resource_mut::<WorldClient>()
            .outbox
            .pop_front(),
        Some(Intent::Guild(GuildCommand::Invite(other)))
    );
    choose(&mut game, "guild-leave", 0);
    assert!(game.world().resource::<WorldClient>().outbox.is_empty());
    choose(&mut game, "guild-leave", 0);
    assert_eq!(
        game.world_mut()
            .resource_mut::<WorldClient>()
            .outbox
            .pop_front(),
        Some(Intent::Guild(GuildCommand::Leave(id)))
    );
}

#[test]
fn guild_chat_keeps_the_audience_private_across_regions_and_leaving() {
    use baylee_world_protocol::{Guild, GuildCommand, GuildInvitation, GuildMember, GuildView};
    let mut game = app();
    let mut view = snapshot();
    let me = view.me.id;
    let author = view.actors[0].id;
    show(&mut game, UpdateEvent::View(view.clone()));
    let id = uuid::Uuid::now_v7();
    show(
        &mut game,
        UpdateEvent::Guild(GuildView {
            me,
            invitation: Some(GuildInvitation {
                id,
                keeper: "Rae".into(),
                name: "Rosen".into(),
            }),
            ..default()
        }),
    );
    crate::tests::press(&mut game, "guild-answer", 0);
    assert_eq!(
        game.world_mut()
            .resource_mut::<WorldClient>()
            .outbox
            .pop_front(),
        Some(Intent::Guild(GuildCommand::Answer {
            invitation: id,
            accept: true
        }))
    );
    press(&mut game, "chat-guild");
    assert!(control(&mut game, "chat-write").is_none());
    let message = || {
        UpdateEvent::Chat(ChatMessage {
            channel: ChatChannel::Guild,
            author,
            name: "Rae".into(),
            tag: "00a1".into(),
            text: "Hello".into(),
        })
    };
    show(&mut game, message());
    assert!(game.world().resource::<WorldClient>().chat.is_empty());
    show(
        &mut game,
        UpdateEvent::Guild(GuildView {
            me,
            guild: Some(Guild {
                id: uuid::Uuid::now_v7(),
                name: "Rosen".into(),
                members: vec![
                    GuildMember {
                        id: author,
                        name: "Rae".into(),
                        online: true,
                    },
                    GuildMember {
                        id: me,
                        name: "Sol".into(),
                        online: true,
                    },
                ],
            }),
            ..default()
        }),
    );
    assert!(control(&mut game, "chat-write").is_some());
    view.me.zone = Zone::Forest;
    view.actors.clear();
    show(&mut game, UpdateEvent::View(view));
    show(&mut game, message());
    assert_eq!(game.world().resource::<WorldClient>().chat.len(), 1);
    key(&mut game, Key::Enter);
    key(&mut game, Key::Character("private".into()));
    press(&mut game, "chat-send");
    assert_eq!(
        game.world_mut()
            .resource_mut::<WorldClient>()
            .outbox
            .pop_front(),
        Some(Intent::Chat {
            channel: ChatChannel::Guild,
            text: "private".into()
        })
    );
    show(&mut game, UpdateEvent::Guild(GuildView { me, ..default() }));
    assert!(control(&mut game, "chat-write").is_none());
    assert!(game.world().resource::<WorldClient>().chat.is_empty());
}

#[test]
fn the_report_owns_text_and_escape_without_sending_or_replaying_a_chat_draft() {
    use baylee_client_table::outside::OuterKeys;
    let mut game = app();
    show(&mut game, UpdateEvent::View(snapshot()));
    key(&mut game, Key::Enter);
    key(&mut game, Key::Character("Hallo".into()));
    assert!(game.world().resource::<Chat>().typing);
    crate::tests::press(&mut game, "report", 0);
    assert_eq!(
        game.world()
            .resource::<Messages<crate::RequestReport>>()
            .len(),
        1
    );
    game.world_mut().resource_mut::<OuterKeys>().report = true;
    for event in [
        Key::Character("m".into()),
        Key::Character("e".into()),
        Key::Enter,
        Key::Escape,
    ] {
        key(&mut game, event);
        let client = game.world().resource::<WorldClient>();
        assert!(client.blocked && client.keyboard_blocked);
        assert!(client.outbox.is_empty());
        assert!(!game.world().resource::<Chat>().typing);
    }
    crate::tests::press(&mut game, "map", 0);
    game.world_mut().resource_mut::<OuterKeys>().report = false;
    game.update();
    let draft = game.world().resource::<Draft>();
    assert!(draft.menu.is_none());
    assert_eq!(draft.panel, Panel::None);
    let client = game.world().resource::<WorldClient>();
    assert!(!client.blocked && !client.keyboard_blocked && !client.exit);
    assert!(client.outbox.is_empty());
    assert_eq!(game.world().resource::<Chat>().draft().text(), "Hallo");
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
fn widening_the_header_keeps_the_caret_and_idle_outline() {
    let mut game = app();
    show(&mut game, UpdateEvent::View(snapshot()));
    game.world_mut().resource_mut::<WorldClient>().reduce_motion = true;
    key(&mut game, Key::Enter);
    let editor = control(&mut game, "chat-write").unwrap();
    let outline = game.world().get::<ChildOf>(editor).unwrap().parent();
    let painted = |game: &App| {
        game.world()
            .entity(outline)
            .get_ref::<BorderColor>()
            .unwrap()
            .last_changed()
    };
    let tick = painted(&game);
    {
        let mut chat = game.world_mut().resource_mut::<Chat>();
        chat.placement
            .begin(super::placement::Grip::Resize, Vec2::ZERO);
        chat.placement.update(Vec2::new(280., 0.));
        chat.placement.drag = None;
    }
    key(&mut game, Key::Character("x".into()));
    game.update();
    assert_eq!(control(&mut game, "chat-write"), Some(editor));
    assert_eq!(game.world().resource::<Chat>().draft().text(), "x");
    assert_eq!(painted(&game), tick);
}

#[test]
fn channel_and_fold_keep_targets_and_snap_the_tint_under_reduced_motion() {
    let mut game = app();
    show(&mut game, UpdateEvent::View(snapshot()));
    let zone = control(&mut game, "chat-zone").unwrap();
    let fold = control(&mut game, "chat-minimize").unwrap();
    let log = control(&mut game, "chat-log").unwrap();
    let face = game.world().get::<Children>(log).unwrap()[0];
    game.world_mut()
        .resource_mut::<Time>()
        .advance_by(std::time::Duration::from_millis(28));
    press(&mut game, "chat-log");
    let alpha = game.world().get::<BackgroundColor>(face).unwrap().0.alpha();
    assert!(alpha > 0. && alpha < 0.14);
    game.world_mut().resource_mut::<WorldClient>().reduce_motion = true;
    game.update();
    assert!(
        (game.world().get::<BackgroundColor>(face).unwrap().0.alpha() - 0.14).abs() < f32::EPSILON
    );
    press(&mut game, "chat-minimize");
    assert_eq!(control(&mut game, "chat-minimize"), Some(fold));
    press(&mut game, "chat-zone");
    assert_eq!(control(&mut game, "chat-zone"), Some(zone));
    assert!(game.world().get::<BackgroundColor>(face).unwrap().0.alpha() < f32::EPSILON);
    assert!(control(&mut game, "chat-write").is_some());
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
        people: baylee_world_protocol::People::default(),
        battling: false,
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
    let messages = |game: &mut App| {
        let world = game.world_mut();
        world
            .query::<&Text>()
            .iter(world)
            .filter(|s| s.0 == "hello" || s.0 == "again")
            .count()
    };
    assert_eq!(messages(&mut game), 2);
    game.world_mut()
        .resource_mut::<WorldClient>()
        .retain_chat(|_| false);
    game.update();
    assert_eq!(messages(&mut game), 0);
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
fn enter_over_inventory_links_instead_of_equipping_and_restores_the_sheet() {
    use crate::hud::inventory::Preview;
    use baylee_client_core::Lang;
    use baylee_client_table::settings::ClientSettings;
    use bevy::{
        camera::{ManualTextureViewHandle, NormalizedRenderTarget},
        picking::{
            backend::HitData,
            events::{Pointer, PointerClick},
            pointer::{Location, PointerButton, PointerId},
        },
    };
    let mut game = app();
    let mut view = snapshot();
    assert!(view.me.grant(Item::Boots));
    show(&mut game, UpdateEvent::View(view));
    crate::tests::press(&mut game, "inventory", 0);
    assert!(control(&mut game, "chat-write").is_none());
    key(&mut game, Key::Enter);
    assert!(control(&mut game, "chat-send").is_some());
    key(&mut game, Key::Character("Trade ".into()));
    let world = game.world_mut();
    let boots = world
        .query::<(Entity, &Preview)>()
        .iter(world)
        .find(|(_, p)| matches!(p, Preview::Bag { .. }))
        .unwrap()
        .0;
    world
        .resource_mut::<bevy::input_focus::InputFocus>()
        .clear();
    game.update();
    let world = game.world_mut();
    assert!(world.resource::<Chat>().typing);
    let card = world.spawn(Preview::Card(0)).id();
    let secondary = |entity| PointerClick {
        entity,
        pointer: Pointer::new(
            PointerId::Mouse,
            Location {
                target: NormalizedRenderTarget::TextureView(ManualTextureViewHandle(1)),
                position: Vec2::ZERO,
            },
        ),
        button: PointerButton::Secondary,
        hit: HitData::new(Entity::PLACEHOLDER, 0., None, None),
        duration: default(),
        count: 1,
    };
    world.trigger(secondary(boots));
    world.trigger(secondary(card));
    game.update();
    let world = game.world();
    let lang = Lang::of(&world.resource::<ClientSettings>().lang);
    let text = format!(
        "Trade {} {}",
        super::links::item(Item::Boots, lang),
        super::links::card(baylee_world_protocol::decks::CARDS[0])
    );
    assert!(world.resource::<WorldClient>().outbox.is_empty());
    assert_eq!(world.resource::<Chat>().draft().text(), text);
    key(&mut game, Key::Enter);
    assert_eq!(
        game.world().resource::<WorldClient>().outbox,
        [Intent::Chat {
            channel: ChatChannel::Zone,
            text
        }]
    );
    assert_eq!(game.world().resource::<Draft>().panel, Panel::Inventory);
    assert!(control(&mut game, "chat-write").is_none());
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
