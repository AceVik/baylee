use baylee_world_client_core::WorldClient;
use baylee_world_protocol::{Event, NpcPosition, NpcRole, Point, Position, Zone};
use bevy::prelude::*;

use super::{
    ink,
    track::{Anchor, Subject},
};
use crate::tests::{app, control, press, show, snapshot};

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
    show(&mut game, Event::View(town.clone()));
    assert_eq!(targets(&mut game), [Subject::Exit]);

    let mut forest = town.clone();
    forest.me.zone = Zone::Forest;
    forest.npcs[0].id = 32;
    forest.npcs[0].role = NpcRole::Enemy;
    show(&mut game, Event::View(forest.clone()));
    assert_eq!(targets(&mut game), [Subject::Inhabitant(0)]);
    forest.me.won = true;
    show(&mut game, Event::View(forest));
    assert_eq!(targets(&mut game), [Subject::Exit]);

    town.me.won = true;
    show(&mut game, Event::View(town.clone()));
    assert_eq!(targets(&mut game), [Subject::Inhabitant(0)]);
    town.quest = None;
    show(&mut game, Event::View(town));
    assert!(targets(&mut game).is_empty());
}

fn pin(game: &mut App, subject: Subject) -> (Entity, UiTransform) {
    let world = game.world_mut();
    world
        .query::<(Entity, &Anchor, &UiTransform)>()
        .iter(world)
        .find_map(|(id, anchor, pose)| (anchor.subject == subject).then_some((id, *pose)))
        .expect("visible on the map")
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
    assert_eq!(targets(&mut game), [Subject::Inhabitant(0)]);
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
    let art = ink::landscape(false);
    assert_eq!(art.len(), ink::SIZE * ink::SIZE * 4);
    let mini = ink::miniature(&art);
    assert_eq!(mini.len(), art.len() / 4);
    assert_eq!(mini[3], 0);
    assert_eq!(mini[mini.len() / 2 + ink::SIZE + 3], 255);
    let stride = ink::SIZE / ink::METRES as usize;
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
