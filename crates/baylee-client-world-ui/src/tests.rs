//! Exercise the same native Bevy tree and focus-activation path as the
//! desktop. No gateway, GPU or running shell is required here.
mod dialogue;
pub(crate) mod layout;
mod trade;
use baylee_client_kit::{InputClass, fonts::UiFonts};
use baylee_client_table::{
    settings::ClientSettings,
    shellkit::{
        KitHolds,
        focus::{Activated, Stop},
    },
    ui_button::UiButtonPlugin,
};
use baylee_world_client_core::{Phase, WorldClient};
use baylee_world_protocol::{
    Actor, Appearance, Character, Command as Intent, Event as UpdateEvent, Item, Member, Notice,
    Npc, NpcRole, Offer, People, Point, Position, Quest, Snapshot, Words, Zone,
};
use bevy::{
    camera::{ManualTextureViewHandle, NormalizedRenderTarget},
    input::keyboard::KeyboardInput,
    picking::{
        backend::HitData,
        events::{Pointer, PointerClick, PointerPress},
        pointer::{Location, PointerButton, PointerId},
    },
    prelude::*,
    window::PrimaryWindow,
};
use uuid::Uuid;

use crate::{
    WorldUiPlugin,
    input::{Action, Draft, ORDER, Panel},
    shell::Surface,
};

pub(crate) fn app() -> App {
    let mut app = App::new();
    app.init_resource::<Time>()
        .init_resource::<KitHolds>()
        .init_resource::<UiScale>()
        .init_resource::<InputClass>()
        .init_resource::<UiFonts>()
        .init_resource::<ClientSettings>()
        .init_resource::<WorldClient>()
        .add_message::<Activated>()
        .add_message::<KeyboardInput>()
        .add_plugins((UiButtonPlugin, WorldUiPlugin));
    app.world_mut().spawn((Window::default(), PrimaryWindow));
    app
}

#[test]
fn minimap_report_uses_one_host_request_for_mouse_or_keyboard_without_opening_the_map() {
    use crate::RequestReport;
    use baylee_client_kit::controls::{FocusTooltip, Tooltip};
    let mut game = app();
    show(&mut game, UpdateEvent::View(snapshot()));
    let entity = control(&mut game, "report", 0).unwrap();
    assert!(game.world().get::<AccessibleLabel>(entity).is_some());
    assert!(game.world().get::<Tooltip>(entity).is_some());
    assert!(game.world().get::<FocusTooltip>(entity).is_some());
    let pointer = || {
        Pointer::new(
            PointerId::Mouse,
            Location {
                target: NormalizedRenderTarget::TextureView(ManualTextureViewHandle(1)),
                position: Vec2::new(4., 4.),
            },
        )
    };
    let hit = || HitData::new(Entity::PLACEHOLDER, 0., None, None);
    game.world_mut().trigger(PointerPress {
        entity,
        pointer: pointer(),
        button: PointerButton::Primary,
        hit: hit(),
        count: 1,
    });
    game.world_mut().trigger(PointerClick {
        entity,
        pointer: pointer(),
        button: PointerButton::Primary,
        hit: hit(),
        duration: default(),
        count: 1,
    });
    let check = |game: &mut App| {
        let mut requests = game.world_mut().resource_mut::<Messages<RequestReport>>();
        assert_eq!(requests.drain().count(), 1);
        assert!(client(game).blocked && client(game).keyboard_blocked);
        assert!(client(game).outbox.is_empty());
        assert_eq!(game.world().resource::<Draft>().panel, Panel::None);
    };
    game.update();
    check(&mut game);
    press(&mut game, "report", 0);
    check(&mut game);
    press(&mut game, "map", 0);
    assert_eq!(game.world().resource::<Draft>().panel, Panel::Map);
    assert!(control(&mut game, "report", 0).is_none());
}

pub(crate) fn show(app: &mut App, event: UpdateEvent) {
    app.world_mut().resource_mut::<WorldClient>().apply(event);
    app.update();
}

fn client(app: &App) -> &WorldClient {
    app.world().resource()
}

pub(crate) fn control(app: &mut App, id: &'static str, index: u8) -> Option<Entity> {
    let world = app.world_mut();
    let mut controls = world.query_filtered::<(Entity, &Stop), With<Action>>();
    let mut found = None;
    for (entity, stop) in controls.iter(world) {
        assert_eq!(stop.table, ORDER.name);
        assert!(ORDER.stops.contains(&stop.id), "unknown stop {stop:?}");
        if (stop.id, stop.item) == (id, u16::from(index)) {
            assert!(found.replace(entity).is_none(), "repeated stop {stop:?}");
        }
    }
    found
}

pub(crate) fn interact(game: &mut App) {
    game.world_mut().write_message(KeyboardInput {
        key_code: KeyCode::KeyE,
        logical_key: bevy::input::keyboard::Key::Character("e".into()),
        state: bevy::input::ButtonState::Pressed,
        text: None,
        repeat: false,
        window: Entity::PLACEHOLDER,
    });
    game.update();
}

pub(crate) fn press(app: &mut App, id: &'static str, item: u8) {
    let entity = control(app, id, item).unwrap_or_else(|| panic!("missing {id} {item}"));
    app.world_mut().write_message(Activated {
        entity,
        stop: Stop::item(ORDER.name, id, item),
        by_key: true,
    });
    app.update();
}

pub(crate) fn secondary(game: &mut App, stop: &'static str) {
    let entity = control(game, stop, 0).unwrap();
    game.world_mut().trigger(PointerClick {
        entity,
        pointer: Pointer::new(
            PointerId::Mouse,
            Location {
                target: NormalizedRenderTarget::TextureView(ManualTextureViewHandle(1)),
                position: Vec2::new(4., 4.),
            },
        ),
        button: PointerButton::Secondary,
        hit: HitData::new(Entity::PLACEHOLDER, 0., None, None),
        duration: default(),
        count: 1,
    });
    game.update();
}

fn sent(app: &mut App) -> Intent {
    app.world_mut()
        .resource_mut::<WorldClient>()
        .outbox
        .pop_front()
        .expect("sent intent")
}

fn words(name: &str) -> Words {
    Words {
        en: name.to_owned(),
        de: name.to_owned(),
    }
}

pub(crate) fn snapshot() -> Box<Snapshot> {
    Box::new(Snapshot {
        routes: baylee_world_protocol::RegionMap::new([
            (Zone::Town, Zone::Forest),
            (Zone::Forest, Zone::Town),
            (Zone::Forest, Zone::Dungeon),
            (Zone::Dungeon, Zone::Forest),
        ]),
        exits: vec![baylee_world_protocol::Exit {
            at: Point { x: 0, z: -100 },
            to: Zone::Forest,
            edge: Point { x: 0, z: -235 },
        }],
        obstacles: vec![],
        scenery: vec![],
        enemy_setup: vec![],
        enemy_rpg: vec![],
        quest_zone: Some(Zone::Town),
        me: Character {
            name: String::new(),
            rpg: baylee_world_protocol::rpg::Rpg::default(),
            decks: Default::default(),
            archived_decks: Default::default(),
            met: vec![],
            tale: vec![],
            id: Uuid::now_v7(),
            revision: 1,
            appearance: default(),
            starter: 0,
            zone: Zone::Town,
            at: Point { x: 0, z: 100 },
            gold: 8,
            inventory: vec![],
            equipped: vec![],
            completed: vec![],
            active: None,
            won: false,
            earned: false,
            victories: 0,
            cards: vec![],
            bag: vec![],
            drops: vec![],
            portal: None,
        },
        actors: vec![Actor {
            equipped: vec![],
            id: Uuid::now_v7(),
            name: "Rae".into(),
            appearance: default(),
            at: default(),
            busy: false,
        }],
        npcs: vec![Npc {
            id: 18,
            name: words("Nera"),
            role: NpcRole::Merchant,
            disposition: default(),
            appearance: default(),
            costume: default(),
            equipped: vec![],
            at: default(),
            dialogue: words("Welcome"),
            voice: None,
            offers: vec![
                Offer {
                    item: Item::Band,
                    price: 5,
                },
                Offer {
                    item: Item::Boots,
                    price: 16,
                },
            ],
        }],
        exit: Point { x: 0, z: -100 },
        quest: Some(Quest {
            enemy: None,
            id: 21,
            title: words("Lanterns"),
            description: words("Find the light"),
            from: 18,
            to: 18,
            win: true,
            gold: 7,
            card: true,
        }),
        party: vec![],
        arenas: vec![],
        invitation: None,
        proposal: None,
        trade: None,
        battling: false,
        paused: false,
    })
}

#[test]
fn admission_errors_redraw_the_reason_and_keep_the_lobby_exit() {
    use baylee_client_core::{Lang, Phrase};
    use baylee_world_client_core::ConnectionFailure;
    let mut game = app();
    game.world_mut().resource_mut::<ClientSettings>().lang = "de".into();
    game.world_mut().resource_mut::<WorldClient>().phase = Phase::Failed;
    for (failure, message) in [
        (
            Some(ConnectionFailure::Unauthorized),
            Phrase::AdventureUnauthorized,
        ),
        (
            Some(ConnectionFailure::Forbidden),
            Phrase::AdventureForbidden,
        ),
        (
            Some(ConnectionFailure::Incompatible),
            Phrase::AdventureIncompatible,
        ),
        (Some(ConnectionFailure::Busy), Phrase::AdventureBusy),
        (
            Some(ConnectionFailure::Unavailable),
            Phrase::AdventureOffline,
        ),
        (None, Phrase::WorldDisconnected),
    ] {
        game.world_mut()
            .resource_mut::<WorldClient>()
            .connection_failure = failure;
        game.update();
        let world = game.world_mut();
        assert!(
            world
                .query::<&Text>()
                .iter(world)
                .any(|label| label.0 == message.text(Lang::De))
        );
        assert!(control(&mut game, "exit", 0).is_some());
        assert!(control(&mut game, "enter", 0).is_none());
    }
    press(&mut game, "exit", 0);
    assert!(client(&game).exit);
}

#[test]
fn editor_projects_the_selected_preview_then_sends_a_single_create() {
    let mut game = app();
    game.world_mut().resource_mut::<ClientSettings>().lang = "de".into();
    show(&mut game, UpdateEvent::Create);
    press(&mut game, "enter", 0);
    assert!(client(&game).outbox.is_empty());
    game.world_mut().resource_mut::<WorldClient>().name = "Lina".into();
    for (index, people) in [
        (0, People::Human),
        (2, People::Elf),
        (3, People::Dwarf),
        (4, People::Foxfolk),
        (5, People::Riverfolk),
        (6, People::Vampire),
        (1, People::Catfolk),
    ] {
        press(&mut game, "people", index);
        assert_eq!(client(&game).appearance.people, people);
    }
    press(&mut game, "cut-before", 0);
    press(&mut game, "skin", 3);
    press(&mut game, "hair", 5);
    press(&mut game, "eyes", 4);
    press(&mut game, "cloak", 2);
    press(&mut game, "deck-before", 0);
    press(&mut game, "zoom", 0);
    press(&mut game, "rotate", 0);
    let preview = Appearance {
        people: People::Catfolk,
        style: Appearance::STYLES - 1,
        skin: 3,
        hair: 5,
        eyes: 4,
        cloak: 2,
        ..Default::default()
    };
    assert_eq!(client(&game).appearance, preview);
    assert!(client(&game).preview_zoom > 1.0 && client(&game).preview_yaw > 0.);
    assert!(client(&game).outbox.is_empty());
    press(&mut game, "enter", 0);
    assert_eq!(
        sent(&mut game),
        Intent::CreateNamed {
            name: "Lina".into(),
            appearance: preview,
            starter: 2
        }
    );
    assert!(client(&game).outbox.is_empty());
}

#[test]
fn panel_shortcuts_toggle_without_sending_or_interrupting_a_conversation() {
    use bevy::input::{ButtonState, keyboard::Key};
    let mut game = app();
    show(&mut game, UpdateEvent::View(snapshot()));
    let key = |game: &mut App, code, letter: &str| {
        game.world_mut().write_message(KeyboardInput {
            key_code: code,
            logical_key: Key::Character(letter.into()),
            state: ButtonState::Pressed,
            text: Some(letter.into()),
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
        game.update();
        game.world().resource::<Draft>().panel
    };
    for (code, letter, panel) in [
        (KeyCode::KeyI, "i", Panel::Inventory),
        (KeyCode::KeyJ, "j", Panel::Journal),
        (KeyCode::KeyM, "m", Panel::Map),
        (KeyCode::KeyP, "p", Panel::Party),
    ] {
        assert_eq!(key(&mut game, code, letter), panel);
        assert!(client(&game).blocked);
        assert_eq!(key(&mut game, code, letter), Panel::None);
        assert!(client(&game).blocked);
    }
    show(&mut game, UpdateEvent::Dialogue(18));
    assert_eq!(key(&mut game, KeyCode::KeyI, "i"), Panel::None);
    assert_eq!(client(&game).dialogue, Some(18));
    assert!(client(&game).outbox.is_empty());
}

#[test]
fn missing_gear_points_to_the_best_offer_in_the_current_zone() {
    let mut view = snapshot();
    let mut vendor = view.npcs[0].clone();
    vendor.id = 19;
    vendor.offers = vec![Offer {
        item: Item::Boots,
        price: 8,
    }];
    view.npcs.push(vendor);
    let quote = |item| {
        crate::projection::local_offer(&view, item).map(|(vendor, price)| (vendor.id, price))
    };
    assert_eq!(quote(Item::Band), Some((18, 5)));
    assert_eq!(quote(Item::Boots), Some((19, 8)));
    assert_eq!(quote(Item::Charm), None);
    let mut game = app();
    show(&mut game, UpdateEvent::View(view));
    press(&mut game, "character", 0);
    assert_eq!(game.world().resource::<Draft>().panel, Panel::Inventory);
    assert!(control(&mut game, "equipment", 2).is_none());
    assert!(client(&game).outbox.is_empty());
}

#[test]
fn movement_uses_live_reach_without_replacing_unaffected_controls() {
    let mut game = app();
    let view = snapshot();
    let id = view.me.id;
    show(&mut game, UpdateEvent::View(view));
    assert!(control(&mut game, "interact", 0).is_none());
    let motion = |z| UpdateEvent::Motion {
        zone: Zone::Town,
        actors: vec![Position {
            id,
            at: Point { x: 0, z },
        }],
        npcs: vec![],
    };
    show(&mut game, motion(30));
    assert!(control(&mut game, "interact", 0).is_none());
    let button = control(&mut game, "journal", 0).unwrap();
    show(&mut game, motion(29));
    assert_eq!(control(&mut game, "journal", 0), Some(button));
    interact(&mut game);
    assert_eq!(sent(&mut game), Intent::Talk(18));
    assert!(client(&game).dialogue.is_none());
    show(&mut game, motion(-100));
    interact(&mut game);
    assert_eq!(sent(&mut game), Intent::Travel);
}

#[test]
fn shop_and_quest_respect_authority_even_after_keyboard_activation() {
    let mut game = app();
    let mut view = snapshot();
    view.me.at = view.npcs[0].at;
    show(&mut game, UpdateEvent::View(view.clone()));
    show(&mut game, UpdateEvent::Dialogue(18));
    assert!(client(&game).blocked);
    press(&mut game, "offers", 1);
    assert!(client(&game).outbox.is_empty(), "insufficient gold");
    press(&mut game, "offers", 0);
    assert_eq!(
        sent(&mut game),
        Intent::Buy {
            npc: 18,
            item: Item::Band
        }
    );
    assert_eq!(client(&game).view.as_ref().unwrap().me, view.me);
    press(&mut game, "quest-detail", 0);
    press(&mut game, "quests", 0);
    assert_eq!(sent(&mut game), Intent::Accept(21));
    assert_eq!(sent(&mut game), Intent::EndDialogue(18));
    assert!(client(&game).dialogue.is_none());
    view.me.active = Some(21);
    view.me.inventory.push(Item::Band);
    show(&mut game, UpdateEvent::View(view.clone()));
    press(&mut game, "inventory", 0);
    press(&mut game, "equipment", 0);
    assert_eq!(
        sent(&mut game),
        Intent::Equip {
            item: Item::Band,
            equipped: true
        }
    );
    assert!(client(&game).view.as_ref().unwrap().me.equipped.is_empty());
    press(&mut game, "close", 0);
    assert!(
        client(&game).blocked,
        "modal close consumes its input frame"
    );
    game.update();
    assert!(!client(&game).blocked);
    show(&mut game, UpdateEvent::Dialogue(18));
    assert!(control(&mut game, "offers", 0).is_none(), "already owned");
    press(&mut game, "quest-detail", 0);
    assert!(control(&mut game, "quests", 0).is_none(), "not yet won");
    view.me.won = true;
    show(&mut game, UpdateEvent::View(view));
    press(&mut game, "quests", 0);
    assert_eq!(sent(&mut game), Intent::Complete(21));
}

#[test]
#[allow(clippy::too_many_lines, reason = "one scenario, read top to bottom")]
fn group_invite_and_ready_are_explicit_and_table_handoff_removes_every_stop() {
    let nearby_heading = |game: &mut App| {
        let world = game.world_mut();
        world
            .query::<&Text>()
            .iter(world)
            .any(|t| t.0 == "In der Nähe")
    };
    let mut game = app();
    game.world_mut().resource_mut::<ClientSettings>().lang = "de".into();
    let mut view = snapshot();
    let leader = Member {
        id: view.actors[0].id,
        name: "Rae".into(),
        zone: Zone::Town,
        ready: true,
        people: People::default(),
        battling: false,
    };
    show(&mut game, UpdateEvent::View(view.clone()));
    press(&mut game, "party", 0);
    assert!(nearby_heading(&mut game));
    press(&mut game, "invite", 0);
    assert_eq!(sent(&mut game), Intent::Invite(leader.id));
    show(&mut game, UpdateEvent::Notice(Notice::Invited));
    assert_eq!(
        game.world().resource::<Draft>().message,
        Some(Notice::Invited)
    );
    let invitation = Uuid::now_v7();
    view.invitation = Some(baylee_world_protocol::PartyInvitation {
        id: invitation,
        leader: leader.clone(),
        size: 1,
    });
    show(&mut game, UpdateEvent::View(view.clone()));
    press(&mut game, "answer", 0);
    assert_eq!(
        sent(&mut game),
        Intent::Answer {
            leader: leader.id,
            invitation,
            accept: true
        }
    );
    view.invitation = None;
    view.party = vec![
        leader,
        Member {
            id: view.me.id,
            name: "Sky".into(),
            zone: Zone::Town,
            ready: false,
            people: People::default(),
            battling: false,
        },
    ];
    view.npcs[0].role = NpcRole::Enemy;
    view.npcs[0].offers.clear();
    show(&mut game, UpdateEvent::View(view.clone()));
    assert!(control(&mut game, "answer", 0).is_none());
    assert!(control(&mut game, "invite", 0).is_none());
    assert!(control(&mut game, "leave", 0).is_some());
    assert!(!nearby_heading(&mut game));
    assert!(game.world().resource::<Draft>().message.is_none());
    press(&mut game, "close", 0);
    show(&mut game, UpdateEvent::Dialogue(18));
    assert!(
        control(&mut game, "interact", 0).is_some(),
        "all members can initiate"
    );
    press(&mut game, "interact", 0);
    assert_eq!(sent(&mut game), Intent::Challenge(18));
    assert_eq!(sent(&mut game), Intent::EndDialogue(18));
    let check = Uuid::now_v7();
    view.proposal = Some(baylee_world_protocol::ReadyCheck {
        initiator: view.party[0].id,
        seconds: baylee_world_protocol::JOIN_SECONDS,
        id: check,
        enemy: 18,
    });
    view.enemy_rpg.push((18, 5, 80, 2));
    show(&mut game, UpdateEvent::View(view));
    let world = game.world_mut();
    for label in ["Stufe 5", "+80 EP", "20 % deiner EP"] {
        assert!(
            world
                .query::<&Text>()
                .iter(world)
                .any(|t| t.0.contains(label)),
            "{label}"
        );
    }
    assert_eq!(client(&game).dialogue, None);
    assert!(!client(&game).keyboard_blocked);
    assert!(client(&game).outbox.is_empty());
    press(&mut game, "party-join", 0);
    assert_eq!(
        sent(&mut game),
        Intent::Ready {
            check,
            accept: true
        }
    );
    game.world_mut().resource_mut::<WorldClient>().phase = Phase::Duel;
    game.update();
    let world = game.world_mut();
    assert_eq!(world.query::<&Stop>().iter(world).count(), 0);
    assert_eq!(world.query::<&Surface>().iter(world).count(), 0);
}

#[test]
fn hover_over_a_hud_control_blocks_world_picking_until_the_pointer_leaves() {
    use bevy::picking::{backend::HitData, hover::HoverMap, pointer::PointerId};
    let mut game = app();
    show(&mut game, UpdateEvent::View(snapshot()));
    assert!(!client(&game).blocked);
    let target = control(&mut game, "inventory", 0).unwrap();
    let mut hover = HoverMap::default();
    hover.insert(
        PointerId::Mouse,
        [(target, HitData::new(Entity::PLACEHOLDER, 0., None, None))]
            .into_iter()
            .collect(),
    );
    game.insert_resource(hover);
    game.update();
    assert!(client(&game).blocked);
    game.world_mut().resource_mut::<HoverMap>().clear();
    game.update();
    assert!(!client(&game).blocked);
}

#[test]
fn sheets_retain_the_hud_but_never_register_background_shortcuts() {
    let mut game = app();
    show(&mut game, UpdateEvent::View(snapshot()));
    let check = |game: &mut App| {
        let world = game.world_mut();
        let mut names = world.query::<&Name>();
        for expected in [
            "Adventure · action bar",
            "Adventure · minimap",
            "Adventure chat",
        ] {
            assert_eq!(
                names.iter(world).filter(|n| n.as_str() == expected).count(),
                1,
                "{expected}"
            );
        }
        let mut stops = world.query::<&Stop>();
        assert!(!stops.iter(world).any(|s| matches!(
            s.id,
            "deck-pick" | "quest-tracker" | "chat-write" | "map" | "report"
        )));
        assert!(control(game, "close", 0).is_some());
    };
    for id in ["inventory", "journal", "party", "map", "menu"] {
        press(&mut game, id, 0);
        check(&mut game);
        press(&mut game, "close", 0);
        assert!(control(&mut game, "deck-pick", 0).is_some());
    }
    show(&mut game, UpdateEvent::Dialogue(18));
    check(&mut game);
    press(&mut game, "quest-detail", 0);
    check(&mut game);
    assert!(client(&game).outbox.is_empty());
}

#[test]
fn escape_belongs_to_the_frontmost_surface() {
    use bevy::input::{ButtonState, keyboard::Key};
    let mut game = app();
    show(&mut game, UpdateEvent::View(snapshot()));
    show(&mut game, UpdateEvent::Dialogue(18));
    let escape = KeyboardInput {
        key_code: KeyCode::Escape,
        logical_key: Key::Escape,
        state: ButtonState::Pressed,
        text: None,
        repeat: false,
        window: Entity::PLACEHOLDER,
    };
    game.world_mut().resource_mut::<KitHolds>().0 = true;
    game.world_mut().write_message(escape.clone());
    game.update();
    assert_eq!(client(&game).dialogue, Some(18));
    game.world_mut().resource_mut::<KitHolds>().0 = false;
    game.world_mut().write_message(escape.clone());
    game.update();
    assert_eq!(client(&game).dialogue, None);
    assert!(!client(&game).exit);
    game.world_mut().write_message(escape.clone());
    game.update();
    assert!(!client(&game).exit);
    assert!(client(&game).keyboard_blocked);
    press(&mut game, "settings", 0);
    let world = game.world_mut();
    assert!(
        world
            .query_filtered::<&Stop, With<crate::menu::Level>>()
            .iter(world)
            .any(|s| s.id == "dialogue")
    );
    game.world_mut().write_message(escape.clone());
    game.update();
    assert!(control(&mut game, "resume", 0).is_some());
    game.world_mut().write_message(escape);
    game.update();
    assert!(control(&mut game, "resume", 0).is_none());
    assert!(!client(&game).exit);
}
