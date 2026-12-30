//! The measured controls and the lifted picture in a headless lobby.
use super::{DeckTab, Hand, Target};
use crate::lobby::tests::carrying::{down, editor, middle, step};
use bevy::{picking::pointer::PointerId, prelude::*, ui::UiGlobalTransform};

fn tab(app: &mut App, at: Vec2) -> Entity {
    let parent = app
        .world_mut()
        .spawn((
            Target::Tab(DeckTab::Main),
            ComputedNode {
                size: Vec2::new(120., 40.),
                inverse_scale_factor: 1.,
                ..default()
            },
            UiGlobalTransform::from_translation(at),
        ))
        .id();
    app.world_mut()
        .spawn((
            ChildOf(parent),
            crate::shellkit::Role::Count,
            UiTransform::IDENTITY,
        ))
        .id()
}

#[test]
fn the_strip_holds_only_the_missing_places() {
    let mut app = editor();
    let centre = middle(&mut app);
    let at = centre + Vec2::Y * 200.;
    tab(&mut app, at);
    down(&mut app, PointerId::Mouse);
    // Two missing places: the left half is now Sideboard.
    let to = centre - Vec2::X * 94.;
    step(&mut app, PointerId::Mouse, to, false);
    step(&mut app, PointerId::Mouse, to, true);
    assert_eq!(
        app.world().resource::<Hand>().dropped,
        Some(Target::Tab(DeckTab::Side))
    );
}

#[test]
fn a_drop_uses_the_mounted_tab_and_beats_its_count_once() {
    let mut app = editor();
    let at = Vec2::new(900., 270.);
    let count = tab(&mut app, at);
    let source = down(&mut app, PointerId::Mouse);
    step(&mut app, PointerId::Mouse, at, false);
    step(&mut app, PointerId::Mouse, at + Vec2::X * 12., false);
    assert!(app.world().get_entity(source).is_ok());
    step(&mut app, PointerId::Mouse, at, true);
    let flight = app.world().resource::<Hand>().flight.as_ref().unwrap();
    assert!(flight.accepted);
    let face = flight.face.entity;
    let mut beats = 0;
    let mut raised = false;
    for _ in 0..24 {
        app.update();
        let scale = app.world().get::<UiTransform>(count).unwrap().scale.x;
        if !raised && scale > 1. {
            beats += 1;
        }
        raised = scale > 1.;
    }
    assert_eq!(beats, 1);
    assert!(!raised);
    assert!(app.world().get_entity(face).is_err());
    assert!(app.world().resource::<Hand>().flight.is_none());
}

#[test]
fn the_drawn_face_keeps_its_size_and_entity_across_destinations() {
    let mut app = editor();
    let at = middle(&mut app);
    down(&mut app, PointerId::Mouse);
    step(&mut app, PointerId::Mouse, at, false);
    let world = app.world_mut();
    let (id, _, node) = world
        .query::<(Entity, &GlobalZIndex, &Node)>()
        .iter(world)
        .find(|(_, layer, _)| layer.0 == crate::shellkit::tokens::z::TOOLTIP + 3)
        .expect("lifted card");
    let size = (node.width, node.height);
    let children = world.get::<Children>(id).unwrap().to_vec();
    let front = children[0];
    assert!(world.get::<Children>(front).unwrap().iter().any(|e| {
        world
            .get::<Text>(e)
            .is_some_and(|s| s.0 == "Llanowar Elves")
    }));
    step(&mut app, PointerId::Mouse, at - Vec2::X * 198., false);
    let node = app.world().get::<Node>(id).unwrap();
    assert_eq!((node.width, node.height), size);
    assert_eq!(app.world().get::<Children>(id).unwrap().to_vec(), children);
    step(&mut app, PointerId::Mouse, at, true);
    assert_eq!(
        app.world()
            .resource::<Hand>()
            .flight
            .as_ref()
            .unwrap()
            .face
            .entity,
        id
    );
}

#[test]
fn a_refusal_returns_the_same_face_and_reduced_motion_finishes_it() {
    let mut app = editor();
    let at = middle(&mut app) + Vec2::X * 198.;
    down(&mut app, PointerId::Mouse);
    step(&mut app, PointerId::Mouse, at, false);
    step(&mut app, PointerId::Mouse, at, true);
    let flight = app.world().resource::<Hand>().flight.as_ref().unwrap();
    assert!(!flight.accepted);
    let face = flight.face.entity;
    let home = flight.home - flight.face.size * 0.5;
    let distance = |app: &App| {
        let v = app.world().get::<UiTransform>(face).unwrap().translation;
        let (Val::Px(x), Val::Px(y)) = (v.x, v.y) else {
            panic!("translation in pixels");
        };
        Vec2::new(x, y).distance(home)
    };
    let before = distance(&app);
    app.update();
    assert!(distance(&app) < before);
    app.world_mut()
        .resource_mut::<crate::prefs::Prefs>()
        .edit()
        .reduce_motion = true;
    app.update();
    assert!(app.world().get_entity(face).is_err());
    assert!(app.world().resource::<Hand>().flight.is_none());
}
