use baylee_world_client_core::WorldClient;
use baylee_world_protocol::{
    Arena, Command as Intent, Event, JOIN_SECONDS, Member, People, ReadyCheck, Snapshot, Zone,
};
use bevy::prelude::*;
use std::time::Duration;
use uuid::Uuid;

use crate::tests::{
    app, control,
    layout::{bounds, layout},
    press, secondary, show, snapshot,
};

#[test]
fn keyboard_action_watches_a_reserved_reinforcement_instead_of_starting_another_duel() {
    let mut game = app();
    let mut view = snapshot();
    let id = view.actors[0].id;
    view.actors[0].busy = true;
    view.npcs[0].role = baylee_world_protocol::NpcRole::Enemy;
    view.npcs[0].offers.clear();
    view.me.at = view.npcs[0].at;
    let mut main = view.npcs[0].clone();
    main.id += 1;
    main.at.z += 9;
    view.arenas.push(Arena {
        players: vec![id],
        enemy: Some(main.id),
        reinforcements: vec![view.npcs[0].id],
    });
    view.npcs.push(main);
    show(&mut game, Event::View(view));
    crate::tests::interact(&mut game);
    assert_eq!(
        game.world().resource::<WorldClient>().outbox,
        [Intent::Watch(id)]
    );
}

fn group() -> Box<Snapshot> {
    let mut view = snapshot();
    view.party = vec![
        Member {
            id: view.actors[0].id,
            name: "Rae".into(),
            people: People::Elf,
            zone: Zone::Forest,
            ready: false,
            battling: false,
        },
        Member {
            id: view.me.id,
            name: "Sky".into(),
            people: People::Human,
            zone: Zone::Town,
            ready: false,
            battling: false,
        },
    ];
    view.actors.clear();
    view
}

fn call(view: &Snapshot) -> ReadyCheck {
    ReadyCheck {
        id: Uuid::now_v7(),
        initiator: view.party[0].id,
        enemy: 18,
        seconds: JOIN_SECONDS,
    }
}

#[test]
fn both_districts_allow_rally_to_idle_members_in_the_new_wilds() {
    for (from, to) in [
        (Zone::Capital, Zone::Meadow),
        (Zone::Harbor, Zone::Fen),
        (Zone::Town, Zone::Ridge),
        (Zone::Town, Zone::Frost),
        (Zone::Harbor, Zone::Gorge),
        (Zone::Town, Zone::Bloom),
        (Zone::Capital, Zone::Summit),
    ] {
        let mut game = app();
        let mut view = group();
        view.me.zone = from;
        view.party[1].zone = from;
        view.party[0].zone = to;
        let id = view.party[0].id;
        show(&mut game, Event::View(view));
        secondary(&mut game, "party-frame");
        press(&mut game, "player-rally", 0);
        assert_eq!(
            game.world().resource::<WorldClient>().outbox,
            [Intent::Rally(id)]
        );
    }
}

#[test]
fn remote_profiles_allow_only_the_action_for_the_confirmed_member_state() {
    let mut game = app();
    let mut view = group();
    let id = view.party[0].id;
    show(&mut game, Event::View(view.clone()));
    assert!(
        control(&mut game, "party-frame", 1).is_none(),
        "already in own HUD"
    );
    secondary(&mut game, "party-frame");
    assert!(control(&mut game, "player-watch", 0).is_none());
    press(&mut game, "player-rally", 0);
    assert_eq!(
        game.world().resource::<WorldClient>().outbox,
        [Intent::Rally(id)]
    );
    view.party[0].zone = Zone::Dungeon;
    show(&mut game, Event::View(view.clone()));
    press(&mut game, "party-frame", 0);
    press(&mut game, "player-rally", 0);
    assert_eq!(game.world().resource::<WorldClient>().outbox.len(), 1);
    view.party[0].battling = true;
    show(&mut game, Event::View(view));
    assert!(control(&mut game, "player-rally", 0).is_none());
    press(&mut game, "player-watch", 0);
    assert_eq!(
        game.world().resource::<WorldClient>().outbox,
        [Intent::Rally(id), Intent::Watch(id)]
    );
}

#[test]
fn the_viewer_can_watch_only_a_current_local_arena_outside_the_party() {
    let mut game = app();
    let mut view = snapshot();
    let id = view.actors[0].id;
    view.actors[0].busy = true;
    let arena = Arena {
        players: vec![id],
        enemy: None,
        reinforcements: vec![],
    };
    view.arenas.push(arena.clone());
    show(&mut game, Event::View(view.clone()));
    press(&mut game, "party", 0);
    press(&mut game, "nearby-player", 0);
    view.arenas.clear();
    game.world_mut()
        .resource_mut::<WorldClient>()
        .apply(Event::View(view.clone()));
    press(&mut game, "player-watch", 0);
    assert!(game.world().resource::<WorldClient>().outbox.is_empty());
    view.arenas.push(arena);
    show(&mut game, Event::View(view));
    press(&mut game, "player-watch", 0);
    assert_eq!(
        game.world().resource::<WorldClient>().outbox,
        [Intent::Watch(id)]
    );
}

#[test]
fn an_old_click_cannot_join_a_new_fight_with_the_same_enemy() {
    let mut game = app();
    let mut view = group();
    view.party[0].zone = view.me.zone;
    view.proposal = Some(call(&view));
    show(&mut game, Event::View(view.clone()));

    let replacement = call(&view);
    view.proposal = Some(replacement);
    game.world_mut()
        .resource_mut::<WorldClient>()
        .apply(Event::View(view));
    press(&mut game, "party-join", 0);
    assert!(game.world().resource::<WorldClient>().outbox.is_empty());
    press(&mut game, "party-join", 0);
    assert_eq!(
        game.world().resource::<WorldClient>().outbox,
        [Intent::Ready {
            check: replacement.id,
            accept: true,
        }]
    );
}

#[test]
fn the_timer_survives_redraws_and_waiting_members_have_no_cancel_button() {
    let mut game = app();
    let mut view = group();
    view.party[0].zone = view.me.zone;
    let check = call(&view);
    view.proposal = Some(check);
    show(&mut game, Event::View(view.clone()));
    let timer = |game: &mut App, seconds: u8| {
        let world = game.world_mut();
        world
            .query_filtered::<&Text, With<super::join::Countdown>>()
            .iter(world)
            .any(|t| t.0.contains(&seconds.to_string()))
    };
    assert!(timer(&mut game, JOIN_SECONDS));
    game.world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::from_secs(4));
    show(&mut game, Event::View(view.clone()));
    assert!(timer(&mut game, JOIN_SECONDS - 4));
    assert!(!game.world().resource::<WorldClient>().blocked);
    press(&mut game, "party-pass", 0);
    assert_eq!(
        game.world().resource::<WorldClient>().outbox,
        [Intent::Ready {
            check: check.id,
            accept: false
        }]
    );
    view.party[1].ready = true;
    show(&mut game, Event::View(view.clone()));
    assert!(game.world().resource::<WorldClient>().keyboard_blocked);
    assert!(control(&mut game, "party-join", 0).is_none());
    assert!(control(&mut game, "party-pass", 0).is_none());
    view.party[1].ready = false;
    view.proposal = Some(ReadyCheck {
        initiator: view.me.id,
        ..call(&view)
    });
    show(&mut game, Event::View(view));
    assert!(timer(&mut game, JOIN_SECONDS));
    assert!(control(&mut game, "party-pass", 0).is_none());
}

#[test]
fn the_full_group_fits_above_chat_without_covering_the_quest_or_portal() {
    for (width, height) in [(1280, 720), (1920, 1080)] {
        let mut game = layout(UVec2::new(width, height));
        let mut view = group();
        view.me.zone = Zone::Forest;
        view.party[1].zone = Zone::Forest;
        for (name, zone) in [("Neri", Zone::Town), ("Bron", Zone::Dungeon)] {
            view.party.push(Member {
                id: Uuid::now_v7(),
                name: name.into(),
                zone,
                people: People::Dwarf,
                ready: false,
                battling: zone == Zone::Dungeon,
            });
        }
        show(&mut game, Event::View(view));
        game.update();
        let button = |game: &mut App, stop, index| {
            let entity = control(game, stop, index).unwrap();
            bounds(game.world(), entity)
        };
        let last = button(&mut game, "party-frame", 3);
        let quest = button(&mut game, "quest-tracker", 0);
        let world = game.world_mut();
        let chat = world
            .query::<(Entity, &Name)>()
            .iter(world)
            .find(|(_, name)| name.as_str() == "Adventure chat")
            .unwrap()
            .0;
        let chat = bounds(world, chat);
        let portal = button(&mut game, "town-portal", 0);
        assert!(
            last.height() >= 35. && last.max.y <= chat.min.y && last.max.x < quest.min.x,
            "{last:?} {quest:?} {chat:?}"
        );
        assert!(
            portal.min.y > chat.max.y && portal.max.y <= UVec2::new(width, height).as_vec2().y,
            "{portal:?}"
        );
    }
}
