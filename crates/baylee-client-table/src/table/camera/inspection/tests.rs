use super::*;
use crate::table::{CameraPose, frame_table};
use baylee_client_core::layout::TableLayout;
use bevy::input::touch::{TouchInput, TouchPhase, touch_screen_input_system};

const WINDOW: Vec2 = Vec2::new(1560., 880.);

#[test]
fn an_empty_hand_folds_the_hud_without_zooming_on_the_last_cast_or_next_draw() {
    use crate::hud::{
        HAND_ZONE_H, LEDGE_H,
        hand_drawer::{hand_drop, slide_the_hand},
    };
    use baylee_client_core::test_support::ViewBuilder;
    let mut app = App::new();
    app.init_resource::<Duel>()
        .init_resource::<Time>()
        .insert_resource(State::new(crate::DuelPhase::Playing))
        .add_systems(Update, slide_the_hand);
    app.world_mut().spawn(Window::default());
    let mut empty = ViewBuilder::new(4).build();
    empty.seats[0].hand_count = 0;
    let mut drawn = ViewBuilder::new(4)
        .with_hand(vec![("Forest", 0, 1)])
        .build();
    drawn.seats[0].hand_count = 1;
    for (view, bottom) in [
        (None, HAND_ZONE_H),
        (Some(ViewBuilder::new(4).build()), HAND_ZONE_H),
        (Some(empty), LEDGE_H),
        (Some(drawn), HAND_ZONE_H),
    ] {
        app.world_mut().resource_mut::<Duel>().view = view;
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs(1));
        app.update();
        let duel = app.world().resource::<Duel>();
        let canvas = Canvas::hud(WINDOW).with_hand(duel);
        assert_eq!(canvas, Canvas::hud(WINDOW));
        assert!((HAND_ZONE_H - hand_drop(duel, false) - bottom).abs() < 0.01);
    }
}

#[test]
fn a_pan_and_pinch_hold_the_same_card_under_both_fingers_at_every_yaw() {
    let before = Grip {
        centre: Vec2::new(360., 320.),
        span: 120.,
    };
    let after = Grip {
        centre: Vec2::new(480., 280.),
        span: 240.,
    };
    for angle in 0..8u8 {
        let rig = CameraRig {
            distance: 94.,
            target: Vec2::new(3., -4.),
            yaw: f32::from(angle) * std::f32::consts::FRAC_PI_4,
            lean: 0.62,
        };
        let point = Lens::new(rig, WINDOW)
            .on_plane(before.centre, TABLE_Y)
            .unwrap();
        let close = anchored(
            rig,
            WINDOW,
            before,
            after,
            rig.distance,
            Rect::new(-100., -100., 100., 100.),
        )
        .unwrap();
        let screen = Lens::new(close, WINDOW).project_world(point).unwrap();
        assert!(screen.distance(after.centre) < 0.1, "{angle}: {screen:?}");
        assert!((close.distance - 47.).abs() < 0.001);
    }
}

fn app() -> App {
    let mut app = App::new();
    let seats = (0..7).map(PlayerId::new).collect::<Vec<_>>();
    let canvas = Canvas::hud(WINDOW);
    let layout = TableLayout::new(&seats, canvas.aspect(), None);
    let home = CameraRig::home(&layout, canvas);
    app.init_resource::<Touches>()
        .insert_resource(UiScale(0.5))
        .insert_resource(ShownRig::standing(home))
        .insert_resource(home)
        .insert_resource(Duel {
            layout: Some(layout),
            ..default()
        })
        .init_resource::<CameraPose>()
        .add_message::<TouchInput>()
        .add_systems(PreUpdate, touch_screen_input_system)
        .add_systems(Update, (inspect_table, frame_table).chain());
    let mut window = Window::default();
    window.resolution.set(WINDOW.x * 0.5, WINDOW.y * 0.5);
    app.world_mut().spawn(window);
    app.update();
    app
}

fn touch(app: &mut App, id: u64, phase: TouchPhase, x: f32, y: f32) {
    app.world_mut().write_message(TouchInput {
        phase,
        id,
        window: Entity::PLACEHOLDER,
        force: None,
        position: Vec2::new(x, y),
    });
    app.update();
}

#[test]
fn gesture_owns_both_releases_and_a_return_to_the_table_restores_the_fit() {
    let mut app = app();
    let home = *app.world().resource::<CameraRig>();
    touch(&mut app, 8, TouchPhase::Started, 200., 160.);
    touch(&mut app, 7, TouchPhase::Started, 300., 160.);
    touch(&mut app, 7, TouchPhase::Moved, 400., 160.);
    let close = *app.world().resource::<CameraRig>();
    assert!((close.distance * 2. - home.distance).abs() < 0.01);
    assert_ne!(close.target, home.target);
    for (id, phase) in [(7, TouchPhase::Ended), (8, TouchPhase::Canceled)] {
        touch(&mut app, id, phase, 300., 160.);
        let state = app.world().resource::<Duel>().inspection;
        assert!(state.consumed(PointerId::Touch(id)));
        assert!(!state.consumed(PointerId::Mouse));
        assert!(!state.consumed(PointerId::Touch(12)));
    }
    app.update();
    assert!(
        !app.world()
            .resource::<Duel>()
            .inspection
            .consumed(PointerId::Touch(7))
    );
    assert_eq!(*app.world().resource::<CameraRig>(), close);
    crate::input::navigate_home(&mut app.world_mut().resource_mut::<Duel>());
    app.update();
    assert_eq!(*app.world().resource::<CameraRig>(), home);
}

#[test]
fn proportional_resize_clears_the_close_up_but_keeps_the_automatic_overview() {
    let mut app = app();
    let active = PlayerId::new(4);
    app.world_mut().resource_mut::<Duel>().follow_show(active);
    app.update();
    let overview = *app.world().resource::<CameraRig>();
    touch(&mut app, 8, TouchPhase::Started, 200., 160.);
    touch(&mut app, 7, TouchPhase::Started, 300., 160.);
    touch(&mut app, 7, TouchPhase::Moved, 400., 160.);
    assert!(app.world().resource::<Duel>().inspection.adjusted());
    // The logical canvas stays at WINDOW while the backing surface doubles.
    let world = app.world_mut();
    world.resource_mut::<UiScale>().0 = 1.;
    world
        .query::<&mut Window>()
        .single_mut(world)
        .unwrap()
        .resolution
        .set(WINDOW.x, WINDOW.y);
    for _ in 0..2 {
        app.update();
        let duel = app.world().resource::<Duel>();
        assert!(duel.inspection.overview(duel));
        assert!(!duel.inspection.adjusted());
        assert_eq!(*app.world().resource::<CameraRig>(), overview);
    }
}

#[test]
fn a_finger_on_the_hand_or_an_open_menu_never_steers_the_camera() {
    for menu in [false, true] {
        let mut app = app();
        app.world_mut().resource_mut::<Duel>().game_menu = menu;
        touch(
            &mut app,
            9,
            TouchPhase::Started,
            200.,
            if menu { 160. } else { 435. },
        );
        touch(&mut app, 8, TouchPhase::Started, 300., 160.);
        touch(&mut app, 8, TouchPhase::Moved, 500., 160.);
        assert_eq!(
            app.world().resource::<Duel>().inspection,
            Inspection::default()
        );
    }
}
