use super::*;
use crate::table::{CameraPose, CameraRig, Lens, frame_table};
use baylee_core::ids::PlayerId;

#[test]
fn brief_stack_entries_and_gaps_leave_the_framing_stationary() {
    let mut panel = StackSpace::default();
    for (width, dt, expected) in [
        (340., 0.1, 0.),
        (0., 0.1, 0.),
        (340., 0.2, 340.),
        (0., 0.1, 340.),
        (340., 0.1, 340.),
        (0., 0.2, 0.),
    ] {
        assert!((panel.update(width, dt) - expected).abs() < 0.01);
    }
}

#[test]
fn following_the_turn_keeps_each_board_clear_of_the_hand_and_stack() {
    for (size, scale) in [
        (Vec2::new(844., 390.), 390. / 720.),
        (Vec2::new(1440., 900.), 1.),
    ] {
        let mut app = App::new();
        let window = size / scale;
        app.insert_resource(UiScale(scale))
            .init_resource::<CameraPose>()
            .init_resource::<CameraRig>()
            .add_systems(Update, frame_table);
        let mut surface = Window::default();
        surface.resolution.set(size.x, size.y);
        app.world_mut().spawn(surface);
        app.world_mut().spawn((
            StackPanel,
            ComputedNode {
                size: Vec2::new(352., 240.) * scale,
                inverse_scale_factor: scale.recip(),
                ..default()
            },
            UiGlobalTransform::default(),
            Visibility::Inherited,
        ));
        let free = Rect::new(0., 0., window.x - 370., window.y - crate::hud::HAND_ZONE_H);
        for n in 3..=8u8 {
            for teams in [0, 2, 3, n] {
                let seats: Vec<_> = (0..n)
                    .map(|i| Seat::on(PlayerId::new(i), i.checked_rem(teams)))
                    .collect();
                let layout = TableLayout::playing_ring(&seats, Canvas::hud(window).aspect(), 7);
                let corners = layout.corners(0.);
                app.insert_resource(Duel {
                    arrangement: Arrangement::Ring,
                    layout: Some(layout),
                    ..default()
                });
                for seat in &seats {
                    app.world_mut()
                        .resource_mut::<Duel>()
                        .follow_show(seat.player);
                    app.update();
                    let duel = app.world().resource::<Duel>();
                    assert_eq!(duel.visiting, Some(seat.player));
                    assert_eq!(duel.camera_visit(), None);
                    let lens = Lens::new(*app.world().resource::<CameraRig>(), window);
                    for &corner in &corners {
                        let at = lens.project(corner).expect("above the felt");
                        assert!(
                            free.contains(at),
                            "{size:?} {seats:?} {seat:?} {at:?} {free:?}"
                        );
                    }
                }
                let last = PlayerId::new(n - 1);
                let mut duel = app.world_mut().resource_mut::<Duel>();
                crate::input::navigate_to_player(&mut duel, last);
                assert_eq!(duel.camera_visit(), Some(last), "explicit visit");
            }
        }
    }
}
