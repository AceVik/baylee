use super::*;
use crate::hud::growth::Page;
use std::time::Duration;

fn camera() -> CameraState {
    CameraState {
        size: EXTENT,
        ..default()
    }
}

#[test]
fn zoom_preserves_cursor_anchor_and_overview_fits_the_whole_graph() {
    let mut nav = camera();
    let cursor = Vec2::new(180., -80.);
    nav.magnify(2., cursor);
    for _ in 0..5 {
        nav.advance(0.04, false);
        let at = cursor * nav.shown.scale(EXTENT) + nav.shown.offset;
        assert!((at - cursor).length() < 0.0001);
    }
    assert_eq!(nav.shown, nav.target);
    nav.magnify(8., cursor);
    nav.advance(0., true);
    assert_eq!(nav.shown.zoom, 3.5);
    nav.drag(Vec2::ZERO, true);
    nav.drag(Vec2::splat(4000.), false);
    assert_eq!(nav.shown.offset, EXTENT * 1.25);
    nav.magnify(0., cursor);
    nav.advance(0.25, false);
    assert_eq!(nav.shown, View::default());
}

#[test]
fn return_to_selection_finds_every_node_without_losing_a_closer_zoom() {
    for size in [EXTENT, Vec2::new(700., 375.), Vec2::new(440., 640.)] {
        for node in Talent::ALL {
            let mut nav = CameraState { size, ..default() };
            nav.magnify(2.5, Vec2::ZERO);
            nav.advance(0., true);
            nav.drag(Vec2::ZERO, true);
            nav.drag(Vec2::splat(9000.), false);
            nav.focus(node);
            nav.advance(0., true);
            assert!(nav.drag.is_none());
            assert!((2.5..=3.5).contains(&nav.shown.zoom));
            let scale = nav.shown.scale(size);
            let at = point(node) * scale + nav.shown.offset;
            let edge = at.abs() + Vec2::splat(diameter(node) * scale * 0.5);
            assert!(edge.cmple(size * 0.5).all(), "{node:?} {edge} {size}");
        }
    }
}

#[test]
fn zoom_and_reveal_follow_time_and_can_be_grabbed_mid_frame() {
    let mut slow = camera();
    slow.magnify(2., Vec2::ZERO);
    slow.advance(0.08, false);
    let mut fast = camera();
    fast.magnify(2., Vec2::ZERO);
    for _ in 0..8 {
        fast.advance(0.01, false);
    }
    assert!((slow.shown.zoom - fast.shown.zoom).abs() < 0.0001);
    assert!(slow.shown.zoom > 1. && slow.shown.zoom < 2.);
    let cursor = Vec2::new(60., 80.);
    let before = slow.shown;
    slow.drag(cursor, true);
    slow.advance(0.2, false);
    assert_eq!(slow.shown, before);
    slow.drag(cursor + Vec2::splat(20.), false);
    assert_eq!(slow.shown.offset, Vec2::splat(20.));
    slow.select(Talent::Archmage);
    slow.advance(0.08, false);
    assert_ne!(slow.shown, slow.target);
    slow.advance(0., true);
    assert_eq!(slow.shown, slow.target);
    let at = point(Talent::Archmage) * slow.shown.zoom + slow.shown.offset;
    assert!(
        (at.abs() + Vec2::splat(34. * slow.shown.zoom))
            .cmple(EXTENT * 0.5)
            .all()
    );
}

#[test]
fn visible_nodes_never_move_their_hit_boxes_and_idle_frames_write_nothing() {
    let mut app = App::new();
    app.init_resource::<Draft>()
        .init_resource::<Time>()
        .add_systems(Update, navigate);
    app.world_mut().resource_mut::<Draft>().panel = Panel::Growth(Page::default());
    app.world_mut().spawn((
        Viewport,
        ComputedNode {
            size: EXTENT,
            inverse_scale_factor: 1.,
            ..default()
        },
        UiGlobalTransform::default(),
    ));
    let layer = app.world_mut().spawn((Layer, UiTransform::IDENTITY)).id();
    let icon = app
        .world_mut()
        .spawn((SelectedArt, UiTransform::IDENTITY))
        .id();
    let transform = |app: &App, id| *app.world().get::<UiTransform>(id).unwrap();
    let written = |app: &App, id: Entity| {
        app.world()
            .entity(id)
            .get_ref::<UiTransform>()
            .unwrap()
            .last_changed()
    };
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::from_millis(16));
    app.update();
    let start = written(&app, layer);
    for node in [
        Talent::Archmage,
        Talent::Immortal,
        Talent::Sanctuary,
        Talent::SurvivalSocket,
    ] {
        app.world_mut().resource_mut::<Draft>().panel = Panel::Growth(Page::select(node));
        app.update();
        assert_ne!(transform(&app, icon), UiTransform::IDENTITY);
        assert_eq!(written(&app, layer), start);
    }
    app.world_mut().resource_mut::<Draft>().lens = Some(Lens::In);
    app.update();
    assert!(transform(&app, layer).scale.x > 1.);
    assert!(transform(&app, layer).scale.x < 1.35);
    app.insert_resource(ReduceMotion(true));
    app.update();
    assert_eq!(transform(&app, layer).scale, Vec2::splat(1.35));
    assert_eq!(transform(&app, icon), UiTransform::IDENTITY);
    app.world_mut().resource_mut::<Draft>().lens = Some(Lens::Overview);
    app.update();
    let final_frames = [layer, icon].map(|id| written(&app, id));
    app.update();
    assert_eq!([layer, icon].map(|id| written(&app, id)), final_frames);
    assert_eq!(transform(&app, layer).scale, Vec2::ONE);
}
