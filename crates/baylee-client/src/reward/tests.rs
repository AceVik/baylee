use super::{Reveal, reveal};
use bevy::prelude::*;
use std::time::Duration;

#[test]
fn an_inventory_refresh_does_not_restart_the_opening_motion() {
    let mut app = App::new();
    let mut time = Time::<()>::default();
    time.advance_by(Duration::from_millis(100));
    app.insert_resource(time).add_systems(Update, reveal);
    let mount = |app: &mut App, item| {
        app.world_mut()
            .spawn((Reveal([item; 16]), UiTransform::default()))
            .id()
    };
    let offset = |app: &App, entity| match app
        .world()
        .get::<UiTransform>(entity)
        .unwrap()
        .translation
        .y
    {
        Val::Px(px) => px,
        _ => panic!("missing slide"),
    };
    let first = mount(&mut app, 1);
    app.update();
    let opening = offset(&app, first);
    assert!(opening > 0.);
    app.world_mut().entity_mut(first).despawn();
    let next = mount(&mut app, 1);
    app.update();
    assert!(offset(&app, next) < opening);
    app.update();
    app.update();
    assert!(offset(&app, next).abs() < f32::EPSILON);
    let other = mount(&mut app, 2);
    app.update();
    assert!(offset(&app, other) > 0.);
    assert!(offset(&app, next).abs() < f32::EPSILON);
    let mut prefs = crate::prefs::Prefs::default();
    prefs.edit().reduce_motion = true;
    app.insert_resource(prefs);
    let reduced = mount(&mut app, 3);
    app.update();
    assert!(offset(&app, other).abs() < f32::EPSILON);
    assert!(offset(&app, reduced).abs() < f32::EPSILON);
}
