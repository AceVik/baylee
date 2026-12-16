use super::*;
use bevy::input_focus::{FocusCause, InputFocus, InputFocusVisible};
use std::time::Duration;

fn advance(app: &mut App, frames: usize) {
    for _ in 0..frames {
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(16));
        app.update();
    }
}

#[test]
fn keyboard_highlight_yields_to_press_and_only_visible_focus_remains_lit() {
    let mut app = App::new();
    app.init_resource::<Time>()
        .init_resource::<Held>()
        .init_resource::<InputFocus>()
        .insert_resource(InputFocusVisible(true))
        .add_systems(Update, feel);
    let owner = app
        .world_mut()
        .spawn((
            Node::default(),
            Stop::new("test", "confirm"),
            PickingInteraction::None,
        ))
        .id();
    let face = app
        .world_mut()
        .spawn((
            Node::default(),
            ChildOf(owner),
            Pickable::IGNORE,
            BackgroundColor(Color::NONE),
            Feel::tinting_to(Color::NONE, Color::WHITE),
        ))
        .id();
    let warmth = |app: &App| app.world().get::<Feel>(face).unwrap().warmth;
    app.world_mut()
        .resource_mut::<InputFocus>()
        .set(owner, FocusCause::Navigated);
    advance(&mut app, 40);
    assert!((0.5..0.8).contains(&warmth(&app)));
    let tick = app.world().read_change_tick();
    advance(&mut app, 2);
    let now = app.world().read_change_tick();
    assert!(
        !app.world()
            .get_resource_ref::<Held>()
            .unwrap()
            .last_changed()
            .is_newer_than(tick, now)
    );
    app.world_mut()
        .entity_mut(owner)
        .insert(PickingInteraction::Hovered);
    advance(&mut app, 40);
    assert!((warmth(&app) - 1.).abs() < f32::EPSILON);
    app.world_mut()
        .entity_mut(owner)
        .insert(PickingInteraction::Pressed);
    advance(&mut app, 1);
    assert!(warmth(&app) < 0.);
    assert!(app.world().get::<BackgroundColor>(face).unwrap().0.alpha() > 0.);
    app.world_mut()
        .entity_mut(owner)
        .insert(bevy::ui::InteractionDisabled);
    advance(&mut app, 1);
    assert!(warmth(&app).abs() < f32::EPSILON);
    app.world_mut().resource_mut::<InputFocusVisible>().0 = false;
    app.world_mut()
        .entity_mut(owner)
        .remove::<bevy::ui::InteractionDisabled>()
        .insert(PickingInteraction::None);
    advance(&mut app, 1);
    assert!(warmth(&app).abs() < f32::EPSILON);
}

#[test]
fn a_direct_hit_target_never_overwrites_a_window_transform() {
    let mut app = App::new();
    app.init_resource::<Time>().add_systems(Update, feel);
    let transform = UiTransform {
        scale: Vec2::splat(0.9),
        ..default()
    };
    let direct = app
        .world_mut()
        .spawn((
            Node::default(),
            transform,
            BackgroundColor(Color::BLACK),
            Feel::new(Color::BLACK),
            PickingInteraction::Pressed,
        ))
        .id();
    advance(&mut app, 4);
    assert_eq!(
        app.world().get::<UiTransform>(direct).unwrap().scale,
        transform.scale
    );
}

#[test]
fn rapid_reversals_stay_bounded_and_reduced_motion_settles_at_once() {
    let mut amount = 0.;
    for dt in [0., f32::NAN, 1. / 144., 1. / 60., 1. / 30., 5.] {
        let response = Response::new(dt, false);
        for to in [1., -1., 0., -1., 1., 0.] {
            let previous = amount;
            amount = response.approach(previous, to);
            assert!((previous.min(to)..=previous.max(to)).contains(&amount));
            assert!((Response::new(dt, true).approach(previous, to) - to).abs() < f32::EPSILON);
        }
    }
}
