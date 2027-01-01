use super::*;

/// Both ends of the passage are stills: one gate standing, no haze, and
/// the rim at rest. Anything else would be a scene that is still moving
/// when nothing is.
#[test]
#[allow(clippy::float_cmp)] // the ends are exact: `smoothstep` clamps to 0 and 1
fn a_passage_starts_and_ends_on_a_still() {
    for peak in [HAZE_IN, HAZE_OUT] {
        let before = passage(0.0, peak);
        assert_eq!(before.hour, 0.0);
        assert!(before.haze.abs() < 1e-6, "{before:?}");
        assert_eq!((before.before.alpha, before.before.zoom), (1.0, 1.0));
        assert_eq!(before.after.alpha, 0.0);
        assert!((before.glow - 1.0).abs() < 1e-6);

        let after = passage(1.0, peak);
        assert_eq!(after.hour, 1.0);
        assert!(after.haze.abs() < 1e-6, "{after:?}");
        assert_eq!(after.before.alpha, 0.0);
        assert_eq!(after.after.alpha, 1.0);
        assert!((after.after.opening - INSIDE).abs() < 1e-6);
        assert!((after.glow - 1.0).abs() < 1e-6);
    }
}

/// The hour turns only behind the haze, so the ridge changing its
/// skyline is never seen happening, and the haze never passes its peak,
/// which is the accent and never white.
#[test]
fn the_hour_turns_only_inside_the_haze() {
    for step in 0..=1000 {
        let p = step as f32 / 1000.0;
        let stage = passage(p, HAZE_IN);
        if stage.hour > 0.0 && stage.hour < 1.0 {
            assert!(stage.haze >= 0.15, "at {p}: {stage:?}");
        }
        assert!(stage.haze <= HAZE_IN + 1e-6);
        assert!(passage(p, HAZE_OUT).haze <= HAZE_OUT + 1e-6);
    }
}

/// A wait holds the gate open and turns the hour over the longest wait,
/// and a wait too short to be read shows none of its own light.
#[test]
#[allow(clippy::float_cmp)] // the ends are exact: `smoothstep` clamps to 0 and 1
fn a_wait_is_the_passage_held_open() {
    let fresh = waiting(0.0);
    assert_eq!((fresh.haze, fresh.glow, fresh.hour), (0.0, 1.0, 0.0));
    let held = waiting(10.0);
    assert!(held.before.alpha == 1.0 && held.before.opening > 1.0);
    assert!(held.hour > 0.2 && held.hour < 0.3, "{held:?}");
    assert_eq!(waiting(60.0).hour, 1.0);
}

/// The WGSL is parsed and validated with the same front end wgpu uses,
/// as the ambient field's is.
#[test]
fn the_vista_shader_compiles() {
    let prelude = "\
struct UiVertexOutput {
@location(0) uv: vec2<f32>,
@location(1) border_widths: vec4<f32>,
@location(2) border_radius_x: vec4<f32>,
@location(3) border_radius_y: vec4<f32>,
@location(4) @interpolate(flat) size: vec2<f32>,
@builtin(position) position: vec4<f32>,
};
struct Globals { time: f32 };
";
    let prelude = [
        prelude,
        include_str!("../shaders/noise.wesl"),
        include_str!("../shaders/colour.wesl"),
    ]
    .concat();
    crate::cardmat::tests::check_wgsl(include_str!("../shaders/vista.wesl"), &prelude);
    crate::cardmat::tests::check_wgsl(include_str!("../shaders/memorial.wesl"), &prelude);
    crate::cardmat::tests::check_wgsl(include_str!("../shaders/memorial_paper.wesl"), &prelude);
    crate::cardmat::tests::check_wgsl(include_str!("../shaders/memorial_preview.wesl"), &prelude);
}

/// The lobby's world painted for `frames` frames of 50 ms; returns the last
/// params and each frame's `VistaClock::nanos`.
fn lobby_world(
    reduce_motion: bool,
    frames: usize,
    panel_x: Option<f32>,
) -> (VistaParams, Vec<u64>) {
    use bevy::time::TimeUpdateStrategy;
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_millis(50),
        ))
        .insert_resource(Assets::<VistaMaterial>::default())
        .insert_resource(FrontScene {
            shown: false,
            ..FrontScene::default()
        })
        .init_resource::<VistaClock>()
        .add_systems(Update, paint);
    let mut prefs = crate::prefs::Prefs::default();
    prefs.edit().reduce_motion = reduce_motion;
    app.insert_resource(prefs);
    let handle = app
        .world_mut()
        .resource_mut::<Assets<VistaMaterial>>()
        .add(VistaMaterial::of(Handle::default()));
    app.world_mut().spawn((
        Vista::Interior,
        Settled::default(),
        ComputedNode {
            size: Vec2::new(1708.0, 1032.0),
            ..ComputedNode::default()
        },
        MaterialNode(handle.clone()),
        Visibility::Inherited,
    ));
    if let Some(x) = panel_x {
        app.world_mut().spawn((
            Framed(Vista::Interior),
            ComputedNode {
                size: Vec2::new(300.0, 500.0),
                ..ComputedNode::default()
            },
            UiGlobalTransform::from_translation(Vec2::new(x * 1032.0, 400.0)),
        ));
    }
    let mut clock = Vec::new();
    for _ in 0..frames {
        app.update();
        clock.push(app.world().resource::<VistaClock>().nanos);
    }
    let materials = app.world().resource::<Assets<VistaMaterial>>();
    (materials.get(&handle).expect("painted").params, clock)
}

/// Reduced motion stops ambient motion entirely: `view.w` is zero and
/// `VistaClock` stands still; with motion allowed `VistaClock` advances by
/// exact `Time<Real>` nanoseconds while `portal.z` remains zero so
/// `Assets<VistaMaterial>` is not dirtied every frame.
#[test]
#[allow(clippy::float_cmp)] // zero energy and spare uniform channel are exact
fn reduced_motion_stops_the_lobby_fireflies() {
    let (still, clock) = lobby_world(true, 8, None);
    assert_eq!(still.view.w, 0.0, "{still:?}");
    assert!(clock.iter().all(|t| *t == 0), "{clock:?}");
    let (moving, clock) = lobby_world(false, 8, None);
    assert_eq!(moving.view.w, 1.0, "{moving:?}");
    assert_eq!(
        moving.portal.z, 0.0,
        "clock lives in VistaClock, not uniform"
    );
    assert!(
        clock.windows(2).skip(2).all(|w| w[1] - w[0] == 50_000_000),
        "{clock:?}"
    );
    assert_eq!(moving.gate_b.w, 1.0, "the interior draws Baylee at home");
}

/// Once presence and panel framing settle, `paint` never mutates
/// `Assets<VistaMaterial>` while `VistaClock` continues advancing, avoiding
/// every-frame 8-texture bind-group rebuilds. And resuming from `Resting(true)`
/// suppresses the sleep duration so the loop never bursts forward.
#[test]
fn settled_vista_leaves_its_material_untouched_and_resumes_without_burst() {
    use bevy::time::TimeUpdateStrategy;
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_millis(100),
        ))
        .insert_resource(Assets::<VistaMaterial>::default())
        .insert_resource(FrontScene {
            shown: false,
            ..FrontScene::default()
        })
        .init_resource::<VistaClock>()
        .insert_resource(crate::quality::Resting(false))
        .add_systems(Update, paint);
    let handle = app
        .world_mut()
        .resource_mut::<Assets<VistaMaterial>>()
        .add(VistaMaterial::of(Handle::default()));
    app.world_mut().spawn((
        Vista::Interior,
        Settled::default(),
        ComputedNode {
            size: Vec2::new(1708.0, 1032.0),
            ..ComputedNode::default()
        },
        MaterialNode(handle),
        Visibility::Inherited,
    ));
    // Let `presence` settle over `PRESENCE_SECONDS` (`0.4s`).
    for _ in 0..8 {
        app.update();
    }
    let settled_tick = app.world().read_change_tick();
    let before_ns = app.world().resource::<VistaClock>().nanos;
    app.update();
    let now_tick = app.world().read_change_tick();
    assert!(
        !app.world()
            .resource_ref::<Assets<VistaMaterial>>()
            .last_changed()
            .is_newer_than(settled_tick, now_tick),
        "settled VistaMaterial must not be marked changed on steady frames"
    );
    assert_eq!(
        app.world().resource::<VistaClock>().nanos - before_ns,
        100_000_000
    );

    // Minimise / occlude (`Resting(true)`) for 10 minutes (`600s`), then wake:
    let paused_at = app.world().resource::<VistaClock>().nanos;
    app.world_mut()
        .insert_resource(crate::quality::Resting(true));
    app.world_mut()
        .insert_resource(TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_secs(600),
        ));
    app.update();
    assert_eq!(app.world().resource::<VistaClock>().nanos, paused_at);
    // Wake frame still carries the last sleep delta on real event loops:
    app.world_mut()
        .insert_resource(crate::quality::Resting(false));
    app.update();
    assert_eq!(
        app.world().resource::<VistaClock>().nanos,
        paused_at,
        "wakeup frame must not inject sleep duration into VistaClock"
    );
    // Subsequent 16 ms frames advance normally at 1.0x tempo:
    app.world_mut()
        .insert_resource(TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_millis(16),
        ));
    app.update();
    assert_eq!(
        app.world().resource::<VistaClock>().nanos,
        paused_at + 16_000_000
    );
}

/// Play's side panel, the unframed Decks screen and a differently placed
/// builder panel may move the dimming mask, but never Baylee's home.
#[test]
#[allow(clippy::float_cmp)] // every anchor and panel centre is exact by construction
fn baylees_home_anchor_is_the_same_across_scenes() {
    let scenes = [Some(0.24), None, Some(0.71)].map(|panel| lobby_world(false, 3, panel).0);
    let home = scenes[0].home;
    assert!(scenes.iter().all(|scene| scene.home == home));
    assert_ne!(scenes[0].panel.x, scenes[1].panel.x);
    assert_ne!(scenes[1].panel.x, scenes[2].panel.x);
}

/// Backdrops never follow the pointer: `paint` writes zero lean (`view.xy`)
/// for the front door, the tavern interior, and the wait veil while keeping
/// ambient energy (`view.w`) active.
#[test]
#[allow(clippy::float_cmp)] // a zeroed lean is exact
fn backdrops_never_lean_with_the_pointer() {
    let lean_written = |kind: Vista| -> Vec2 {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                std::time::Duration::from_millis(100),
            ))
            .insert_resource(Assets::<VistaMaterial>::default())
            .insert_resource(FrontScene {
                // The door is drawn while shown, the tavern while it is not.
                shown: kind != Vista::Interior,
                ..FrontScene::default()
            })
            .init_resource::<VistaClock>()
            .add_systems(Update, paint);
        let handle = app
            .world_mut()
            .resource_mut::<Assets<VistaMaterial>>()
            .add(VistaMaterial::of(Handle::default()));
        app.world_mut().spawn((
            kind,
            Settled::default(),
            ComputedNode {
                size: Vec2::new(1708.0, 1032.0),
                ..ComputedNode::default()
            },
            MaterialNode(handle.clone()),
            Visibility::Inherited,
        ));
        for _ in 0..8 {
            app.update();
        }
        let params = app
            .world()
            .resource::<Assets<VistaMaterial>>()
            .get(&handle)
            .expect("painted")
            .params;
        assert!(params.view.w > 0.0, "the surface is drawn, not skipped");
        params.view.truncate().truncate()
    };
    assert_eq!(lean_written(Vista::Front), Vec2::ZERO);
    assert_eq!(lean_written(Vista::Interior), Vec2::ZERO);
    assert_eq!(lean_written(Vista::Wait), Vec2::ZERO);
}

/// Leaving the login front door directly for the offline lobby (`shown: false`,
/// `entering: false`) cuts immediately to `Vista::Interior` on frame 1 so the
/// front-door artwork never lingers behind live lobby UI.
#[test]
fn leaving_front_without_portal_cuts_to_interior_on_first_frame() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_millis(16),
        ))
        .insert_resource(Assets::<VistaMaterial>::default())
        .insert_resource(FrontScene {
            shown: true,
            entering: false,
            ..FrontScene::default()
        })
        .init_resource::<VistaClock>()
        .add_systems(Update, paint);

    let front_mat = app
        .world_mut()
        .resource_mut::<Assets<VistaMaterial>>()
        .add(VistaMaterial::of(Handle::default()));
    let interior_mat = app
        .world_mut()
        .resource_mut::<Assets<VistaMaterial>>()
        .add(VistaMaterial::of(Handle::default()));

    let front = app
        .world_mut()
        .spawn((
            Vista::Front,
            Settled {
                presence: 1.0,
                ..Settled::default()
            },
            ComputedNode {
                size: Vec2::new(1280.0, 720.0),
                ..ComputedNode::default()
            },
            MaterialNode(front_mat),
            Visibility::Inherited,
        ))
        .id();
    let interior = app
        .world_mut()
        .spawn((
            Vista::Interior,
            Settled {
                presence: 0.0,
                ..Settled::default()
            },
            ComputedNode {
                size: Vec2::new(1280.0, 720.0),
                ..ComputedNode::default()
            },
            MaterialNode(interior_mat),
            Visibility::Hidden,
        ))
        .id();

    app.update();
    app.world_mut().resource_mut::<FrontScene>().shown = false;
    app.update();

    assert_eq!(
        app.world().entity(front).get::<Settled>().unwrap().presence,
        0.0
    );
    assert_eq!(
        *app.world().entity(front).get::<Visibility>().unwrap(),
        Visibility::Hidden
    );
    assert_eq!(
        app.world()
            .entity(interior)
            .get::<Settled>()
            .unwrap()
            .presence,
        1.0
    );
    assert_eq!(
        *app.world().entity(interior).get::<Visibility>().unwrap(),
        Visibility::Inherited
    );
}

/// What a phone does with the front door's paintings: they leave memory when a
/// game begins, and are asked for again as it ends.
#[test]
fn the_paintings_rest_while_a_game_is_played() {
    use crate::DuelPhase;
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin::default(),
        bevy::state::app::StatesPlugin,
    ))
    .init_asset::<Image>()
    .init_state::<DuelPhase>();
    let art = VistaArt::load(app.world().resource());
    let held = art.0.len();
    let first = art.0[0].id();
    app.insert_resource(art);
    rest_at_a_table(&mut app);
    let go = |app: &mut App, phase| {
        app.world_mut()
            .resource_mut::<NextState<DuelPhase>>()
            .set(phase);
        app.update();
        app.update();
        app.world().resource::<VistaArt>().0.len()
    };
    assert_eq!(
        go(&mut app, DuelPhase::Opening),
        held,
        "the cover shows them"
    );
    assert_eq!(go(&mut app, DuelPhase::Playing), 0);
    // A painting whose file is still being read is held by that read.
    let held_on = |app: &App| {
        let server = app.world().resource::<AssetServer>();
        server.get_path(first).is_some()
    };
    for _ in 0..1_000 {
        if !held_on(&app) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
        app.update();
    }
    assert!(!held_on(&app), "somebody still holds one");
    let server = app.world().resource::<AssetServer>();
    let art = app.world().resource::<VistaArt>();
    assert!(
        matches!(art.ready(server), Ok(false)),
        "the lobby would ask for the next ones"
    );
    assert_eq!(go(&mut app, DuelPhase::Finished), held);
}
