mod frontier;
mod waypoints;

use baylee_world_client_core::WorldClient;
use baylee_world_protocol::{
    Event, Exit, Footprint, Model, NpcPosition, NpcRole, Point, Position, Prop, Zone,
};
use bevy::prelude::*;

use super::{
    ink,
    track::{Anchor, Subject},
};
use crate::{
    projection::{Goal, Prompt},
    tests::{app, control, press, show, snapshot},
};

fn gate(to: Zone, z: i16) -> Exit {
    Exit {
        at: Point { x: 0, z },
        edge: Point {
            x: 0,
            z: z.signum() * 235,
        },
        to,
    }
}

#[test]
fn a_guide_beside_a_gate_is_still_available() {
    let mut view = snapshot();
    view.me.zone = Zone::Forest;
    view.exits = vec![gate(Zone::Town, 200), gate(Zone::Dungeon, -210)];
    view.npcs[0].at = Point { x: -12, z: -205 };
    view.me.at = view.npcs[0].at;
    assert_eq!(Prompt::nearby(&view), Some(Prompt::Talk(18)));
    view.me.at = view.exits[1].at;
    assert_eq!(Prompt::nearby(&view), Some(Prompt::Travel(Zone::Dungeon)));
    view.me.at = Point { x: 16, z: -210 };
    view.obstacles.push(Footprint::Rect {
        min: Point { x: 6, z: -216 },
        max: Point { x: 10, z: -180 },
    });
    assert_eq!(Prompt::nearby(&view), None, "both are behind a wall");
}

fn targets(game: &mut App) -> Vec<Subject> {
    let world = game.world_mut();
    world
        .query::<&Anchor>()
        .iter(world)
        .filter_map(|anchor| anchor.objective.then_some(anchor.subject))
        .collect()
}

#[test]
fn each_step_marks_only_the_local_target_or_the_way_there() {
    let mut game = app();
    let mut town = snapshot();
    show(&mut game, Event::View(town.clone()));
    assert_eq!(targets(&mut game), [Subject::Inhabitant(0)]);
    town.me.active = Some(21);
    town.quest_zone = Some(Zone::Forest);
    show(&mut game, Event::View(town.clone()));
    assert_eq!(targets(&mut game), [Subject::Exit(0)]);

    let mut forest = town.clone();
    forest.me.zone = Zone::Forest;
    forest.exits = vec![gate(Zone::Town, 200), gate(Zone::Dungeon, -210)];
    forest.npcs[0].id = 32;
    forest.npcs[0].role = NpcRole::Enemy;
    show(&mut game, Event::View(forest.clone()));
    assert_eq!(targets(&mut game), [Subject::Inhabitant(0)]);
    forest.me.won = true;
    forest.quest_zone = Some(Zone::Town);
    show(&mut game, Event::View(forest));
    assert_eq!(targets(&mut game), [Subject::Exit(0)]);

    town.me.won = true;
    town.quest_zone = Some(Zone::Town);
    show(&mut game, Event::View(town.clone()));
    assert_eq!(targets(&mut game), [Subject::Inhabitant(0)]);
    town.quest = None;
    show(&mut game, Event::View(town));
    assert!(targets(&mut game).is_empty());
}

#[test]
fn a_named_foe_routes_through_the_forest_and_back_without_marking_other_patrols() {
    let mut game = app();
    let mut view = snapshot();
    view.me.active = Some(21);
    view.quest.as_mut().unwrap().enemy = Some(24);
    view.quest_zone = Some(Zone::Dungeon);
    let step = |view: &baylee_world_protocol::Snapshot| {
        Goal::for_quest(view, view.quest.as_ref().unwrap())
    };
    assert_eq!(step(&view), Goal::Travel(Zone::Forest));
    view.me.zone = Zone::Forest;
    view.exits = vec![gate(Zone::Town, 200), gate(Zone::Dungeon, -210)];
    view.npcs[0].role = NpcRole::Enemy;
    assert_eq!(step(&view), Goal::Travel(Zone::Dungeon));
    for exit in &view.exits {
        view.me.at = exit.at;
        assert_eq!(Prompt::nearby(&view), Some(Prompt::Travel(exit.to)));
    }
    show(&mut game, Event::View(view.clone()));
    assert_eq!(targets(&mut game), [Subject::Exit(1)]);
    press(&mut game, "map", 0);
    assert_eq!(targets(&mut game), [Subject::Exit(1); 2]);
    pin(&mut game, Subject::Exit(0));
    press(&mut game, "close", 0);

    view.me.zone = Zone::Dungeon;
    view.exits = vec![gate(Zone::Forest, 200)];
    view.me.at = view.exits[0].at;
    assert_eq!(step(&view), Goal::Win(Some(24)));
    show(&mut game, Event::View(view.clone()));
    assert!(targets(&mut game).is_empty(), "foe is respawning");
    let mut keeper = view.npcs[0].clone();
    keeper.id = 24;
    keeper.at = Point { x: 0, z: -175 };
    view.npcs.push(keeper);
    show(&mut game, Event::View(view.clone()));
    assert_eq!(targets(&mut game), [Subject::Inhabitant(1)]);
    let keeper = pin(&mut game, Subject::Inhabitant(1)).0;
    assert_eq!(
        game.world().entity(keeper).get::<Visibility>(),
        Some(&Visibility::Inherited)
    );

    view.me.won = true;
    view.quest_zone = Some(Zone::Town);
    assert_eq!(step(&view), Goal::Travel(Zone::Forest));
    view.me.zone = Zone::Forest;
    view.exits = vec![gate(Zone::Dungeon, -210), gate(Zone::Town, 200)];
    show(&mut game, Event::View(view));
    assert_eq!(targets(&mut game), [Subject::Exit(1)]);
}

fn pin(game: &mut App, subject: Subject) -> (Entity, UiTransform) {
    let world = game.world_mut();
    let mini = world.resource::<crate::input::Draft>().panel != crate::input::Panel::Map;
    world
        .query::<(Entity, &Anchor, &UiTransform)>()
        .iter(world)
        .find_map(|(id, anchor, pose)| {
            (anchor.chart.mini == mini && anchor.subject == subject).then_some((id, *pose))
        })
        .expect("visible on the map")
}

#[test]
fn hunt_pointer_stays_on_one_patrol_until_another_is_clearly_closer() {
    let mut game = app();
    let mut view = snapshot();
    view.me.at = Point::default();
    view.me.active = Some(21);
    view.npcs[0].role = NpcRole::Enemy;
    view.npcs[0].at.x = -220;
    let mut east = view.npcs[0].clone();
    east.id = 19;
    east.at.x = 221;
    view.npcs.push(east);
    show(&mut game, Event::View(view.clone()));
    let [west, east] = [0, 1].map(|i| pin(&mut game, Subject::Inhabitant(i)).0);
    let visible =
        |game: &App, id| game.world().get::<Visibility>(id) == Some(&Visibility::Inherited);
    assert!(visible(&game, west) && !visible(&game, east));
    for (x, prefer_west) in [(219, true), (211, false), (221, false)] {
        show(
            &mut game,
            Event::Motion {
                zone: Zone::Town,
                actors: vec![],
                npcs: vec![NpcPosition {
                    id: 19,
                    at: Point { x, z: 0 },
                }],
            },
        );
        assert_eq!(visible(&game, west), prefer_west);
        assert_eq!(visible(&game, east), !prefer_west);
    }
    view.npcs.pop();
    show(&mut game, Event::View(view));
    let west = pin(&mut game, Subject::Inhabitant(0)).0;
    assert!(visible(&game, west));
}

#[test]
fn illustrated_destination_rows_follow_geography_but_keep_their_server_index() {
    use crate::tests::layout::{bounds, layout};
    for size in [UVec2::new(1280, 720), UVec2::new(1920, 1080)] {
        let mut game = layout(size);
        let mut view = snapshot();
        view.me.zone = Zone::Forest;
        view.exits = vec![gate(Zone::Town, 200), gate(Zone::Dungeon, -210)];
        view.exit = view.exits[0].at;
        show(&mut game, Event::View(view));
        press(&mut game, "map", 0);
        game.update();
        let [south, north] = [0, 1].map(|i| {
            let id = control(&mut game, "atlas-trip", i).unwrap();
            bounds(game.world(), id)
        });
        assert!(north.max.y < south.min.y);
        for rect in [north, south] {
            assert!(rect.width() > 200. && rect.height() >= 44., "{rect:?}");
            assert!(rect.min.cmpge(Vec2::ZERO).all() && rect.max.cmple(size.as_vec2()).all());
        }
    }
}

#[test]
fn portal_click_opens_the_atlas_and_only_a_selection_requests_a_route() {
    use baylee_world_client_core::AtlasTrip;
    let mut game = app();
    let mut view = snapshot();
    view.me.zone = Zone::Forest;
    view.exits = vec![gate(Zone::Town, 180), gate(Zone::Dungeon, -180)];
    view.exit = view.exits[0].at;
    show(&mut game, Event::View(view));
    game.world_mut().resource_mut::<WorldClient>().open_atlas = true;
    game.update();
    assert!(control(&mut game, "atlas-trip", 0).is_some());
    assert!(game.world().resource::<WorldClient>().atlas_trip.is_none());
    press(&mut game, "atlas-trip", 1);
    let client = game.world().resource::<WorldClient>();
    assert_eq!(
        client.atlas_trip,
        Some(AtlasTrip::Exit(Zone::Forest, Zone::Dungeon))
    );
    assert!(client.outbox.is_empty() && !client.open_atlas);
    assert!(control(&mut game, "atlas-trip", 0).is_none());
}

#[test]
fn private_portal_shortcut_respects_reach_and_modal_panels() {
    use baylee_world_protocol::{Command as Intent, ReturnPortal};
    use bevy::input::{
        ButtonState,
        keyboard::{Key, KeyboardInput},
    };

    let mut game = app();
    let mut view = snapshot();
    let shortcut = |game: &mut App| {
        game.world_mut().write_message(KeyboardInput {
            key_code: KeyCode::KeyT,
            logical_key: Key::Character("t".into()),
            state: ButtonState::Pressed,
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
        game.update();
    };
    let intent = |game: &mut App| {
        game.world_mut()
            .resource_mut::<WorldClient>()
            .outbox
            .pop_front()
    };
    show(&mut game, Event::View(view.clone()));
    assert!(control(&mut game, "town-portal", 0).is_none());
    shortcut(&mut game);
    assert!(intent(&mut game).is_none());
    view.me.zone = Zone::Forest;
    show(&mut game, Event::View(view.clone()));
    shortcut(&mut game);
    assert_eq!(intent(&mut game), Some(Intent::TownPortal));
    press(&mut game, "town-portal", 0);
    assert_eq!(intent(&mut game), Some(Intent::TownPortal));
    view.me.zone = Zone::Town;
    let town = Point { x: 180, z: 95 };
    view.me.portal = Some(ReturnPortal {
        origin: Zone::Forest,
        at: Point::default(),
        town,
    });
    show(&mut game, Event::View(view.clone()));
    let distant = pin(&mut game, Subject::Portal).0;
    assert_eq!(
        game.world().entity(distant).get::<Visibility>(),
        Some(&Visibility::Inherited)
    );
    shortcut(&mut game);
    assert_eq!(intent(&mut game), Some(Intent::Move(town)));
    press(&mut game, "map", 0);
    pin(&mut game, Subject::Portal);
    shortcut(&mut game);
    assert!(intent(&mut game).is_none());
    press(&mut game, "close", 0);
    view.me.at = town;
    assert_eq!(Prompt::nearby(&view), Some(Prompt::Portal(Zone::Forest)));
    show(&mut game, Event::View(view));
    crate::tests::interact(&mut game);
    assert_eq!(intent(&mut game), Some(Intent::TownPortal));
    shortcut(&mut game);
    assert_eq!(intent(&mut game), Some(Intent::TownPortal));
}

#[test]
fn opening_and_closing_consume_input_and_motion_moves_the_same_pins() {
    let mut game = app();
    let view = snapshot();
    let traveller = view.actors[0].id;
    show(&mut game, Event::View(view));
    press(&mut game, "map", 0);
    assert!(game.world().resource::<WorldClient>().blocked);
    assert!(control(&mut game, "inventory", 0).is_none());
    assert!(control(&mut game, "map", 0).is_none());
    assert_eq!(targets(&mut game), [Subject::Inhabitant(0); 2]);
    let close = control(&mut game, "close", 0).expect("a way out");
    let actor = pin(&mut game, Subject::Player(0));
    let quest = pin(&mut game, Subject::Inhabitant(0));
    show(
        &mut game,
        Event::Motion {
            zone: Zone::Town,
            actors: vec![Position {
                id: traveller,
                at: Point { x: 23, z: 0 },
            }],
            npcs: vec![NpcPosition {
                id: 18,
                at: Point { x: -40, z: -55 },
            }],
        },
    );
    for (before, subject) in [(actor, Subject::Player(0)), (quest, Subject::Inhabitant(0))] {
        let after = pin(&mut game, subject);
        assert_eq!(before.0, after.0);
        assert_ne!(before.1, after.1);
    }
    assert_eq!(control(&mut game, "close", 0), Some(close));
    let updated = |game: &App| {
        game.world()
            .entity(actor.0)
            .get_ref::<UiTransform>()
            .unwrap()
            .last_changed()
    };
    let tick = updated(&game);
    game.update();
    assert_eq!(updated(&game), tick);
    press(&mut game, "close", 0);
    assert!(game.world().resource::<WorldClient>().blocked);
    assert!(game.world().resource::<WorldClient>().outbox.is_empty());
    assert!(control(&mut game, "map", 0).is_some());
}

#[test]
fn crossing_the_canal_on_the_chart_matches_the_only_bridge() {
    let art = ink::landscape(Zone::Town, 240, &[], &[], &[]);
    assert_eq!(art.len(), ink::SIZE * ink::SIZE * 4);
    let mini = ink::miniature(&art);
    assert_eq!(mini.len(), art.len() / 4);
    assert_eq!(mini[3], 0);
    assert_eq!(mini[mini.len() / 2 + ink::SIZE + 3], 255);
    let stride = ink::SIZE / ink::span(240) as usize;
    let bank = ink::SIZE / 2 - 11 * stride;
    let sample = |x| {
        let pixel = 4 * (bank * ink::SIZE + x);
        &art[pixel..pixel + 4]
    };
    for metres in [1, 2, 4, 8, 15, 21] {
        for x in [
            ink::SIZE / 2 - metres * stride,
            ink::SIZE / 2 + metres * stride,
        ] {
            let color = sample(x);
            assert_eq!(color[0] > color[2], metres < 3, "gold bridge, blue water");
        }
    }
}

#[test]
fn dungeon_walls_stop_at_the_passage_and_modular_torches_keep_their_position() {
    let wall = |left, right| Footprint::Rect {
        min: Point { x: left, z: 94 },
        max: Point { x: right, z: 106 },
    };
    let torch = Prop {
        at: Point { x: -183, z: -22 },
        model: Model::Brazier,
        yaw: 0,
        scale: 100,
    };
    let art = ink::landscape(
        Zone::Dungeon,
        240,
        &[wall(-220, -148), wall(-92, 220)],
        &[torch],
        &[gate(Zone::Forest, 200)],
    );
    let sample = |x: i32, z: i32| {
        let edge = ink::SIZE as i32;
        let pixel = |v| (v + 280) * edge / 560;
        let start = (4 * (pixel(z) * edge + pixel(x))) as usize;
        &art[start..start + 3]
    };
    assert!(sample(-120, 100)[2] > sample(-62, 100)[2]);
    assert!(sample(-183, -22)[0] > 220);
    assert!(sample(-183, -59)[0] < 180);
    assert!(sample(0, 235)[0] > 175, "gilt trail in the shaded margin");
}

#[test]
fn folding_the_tracker_keeps_the_map_and_survives_view_updates() {
    let mut game = app();
    let view = snapshot();
    let visible = |game: &mut App| {
        let world = game.world_mut();
        world.query::<&super::Tracker>().iter(world).count()
    };
    show(&mut game, Event::View(view.clone()));
    assert_eq!(visible(&mut game), 1);
    press(&mut game, "quest-tracker", 0);
    assert_eq!(visible(&mut game), 0);
    show(&mut game, Event::View(view));
    assert_eq!(visible(&mut game), 0);
    assert!(control(&mut game, "map", 0).is_some());
    press(&mut game, "quest-tracker", 0);
    assert_eq!(visible(&mut game), 1);
}
