use super::*;
use std::time::Duration;

#[test]
fn the_relief_accepts_bevys_ui_vertex_input() {
    let vertex = "struct UiVertexOutput {
        @location(0) uv: vec2<f32>,
        @location(1) border_widths: vec4<f32>,
        @location(2) border_radius_x: vec4<f32>,
        @location(3) border_radius_y: vec4<f32>,
        @location(4) @interpolate(flat) size: vec2<f32>,
        @builtin(position) position: vec4<f32>
    }";
    crate::cardmat::testing::check_wesl(
        &[("bevy_ui_render/ui_vertex_output.wesl", vertex)],
        "baylee_client/reward/insignia.wesl",
        include_str!("../insignia.wesl"),
    );
}

fn setup(still: bool) -> App {
    let mut time = Time::<()>::default();
    time.advance_by(Duration::from_millis(100));
    let mut prefs = crate::prefs::Prefs::default();
    prefs.edit().reduce_motion = still;
    let mut app = App::new();
    app.init_resource::<Assets<Relief>>()
        .insert_resource(time)
        .insert_resource(prefs)
        .add_systems(Update, present);
    app
}

fn stamp(app: &App, entity: Entity) -> Vec4 {
    let handle = &app.world().get::<MaterialNode<Relief>>(entity).unwrap().0;
    app.world()
        .resource::<Assets<Relief>>()
        .get(handle)
        .unwrap()
        .stamp
}

#[test]
fn copies_and_rebuilds_share_one_glint_then_stop_uploading() {
    let mut app = setup(false);
    let crest = Crest {
        id: [7; 16],
        tier: Finish::Finale,
    };
    let a = app.world_mut().spawn(crest).id();
    let b = app.world_mut().spawn(crest).id();
    app.update();
    let start = stamp(&app, a).x;
    assert!((start - 0.1 / INTRO).abs() < 0.001);
    assert_eq!(stamp(&app, a), stamp(&app, b));
    assert_eq!(app.world().resource::<Assets<Relief>>().len(), 1);
    app.world_mut().despawn(a);
    app.world_mut().despawn(b);
    let replacement = app.world_mut().spawn(crest).id();
    app.world_mut()
        .resource_mut::<crate::prefs::Prefs>()
        .edit()
        .motion_speed = baylee_client_core::prefs::MotionSpeed::Double;
    app.update();
    assert!((stamp(&app, replacement).x - start * 3.).abs() < 0.001);
    for _ in 0..8 {
        app.update();
    }
    let settled = app.world().resource_ref::<Assets<Relief>>().last_changed();
    app.update();
    assert_eq!(stamp(&app, replacement), Vec4::new(1., 0., 1., 0.));
    assert_eq!(
        settled,
        app.world().resource_ref::<Assets<Relief>>().last_changed()
    );
}

#[test]
fn still_reliefs_use_the_real_finish_on_the_first_frame() {
    let mut app = setup(true);
    let ids = [Finish::Standard, Finish::Special, Finish::Finale]
        .map(|tier| app.world_mut().spawn(Crest { id: [9; 16], tier }).id());
    app.update();
    assert_eq!(stamp(&app, ids[0]), Vec4::X);
    assert_eq!(stamp(&app, ids[1]), Vec4::new(1., 1., 0., 0.));
    assert_eq!(stamp(&app, ids[2]), Vec4::new(1., 0., 1., 0.));
}
