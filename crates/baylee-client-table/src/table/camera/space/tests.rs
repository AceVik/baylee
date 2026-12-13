use super::*;
use crate::table::{CameraPose, CameraRig, Lens, frame_table};
use baylee_core::ids::PlayerId;

#[test]
fn neither_selecting_a_whole_pile_nor_splitting_one_moves_any_seat() {
    use baylee_client_core::board::{Openings, Proposal};
    use baylee_client_core::test_support::{ViewBuilder, token};
    let seats = (0..5)
        .map(|p| Seat::alone(PlayerId::new(p)))
        .collect::<Vec<_>>();
    // Both sides of the first width threshold. Each distinct creature
    // has two copies, to exercise both partial and complete selections.
    for n in [8, 9] {
        let view = ViewBuilder::new(5)
            .with_battlefield(
                0,
                (0..2 * n).map(|i| token(i, 0, &format!("Token {}", i / 2), 1, 1)),
            )
            .build();
        let duel = Duel {
            view: Some(view.clone()),
            arrangement: Arrangement::Ring,
            ..default()
        };
        let layout = |stride| {
            let proposed = view
                .battlefield
                .iter()
                .step_by(stride)
                .map(|o| (o.id, Proposal::Spent))
                .collect();
            let board = BoardModel::from_view(
                &view,
                Openings {
                    proposed: &proposed,
                    ..Openings::none()
                },
                &[],
                crate::cardart::registry(),
            );
            playing_layout(&duel, &seats, &board)
        };
        let base = TableLayout::playing_ring(&seats, 16. / 9., usize::try_from(n).unwrap());
        assert_eq!(layout(1), base);
        assert_eq!(layout(2), base);
    }
}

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
        app.world_mut().spawn((
            PlayersStrip,
            ComputedNode {
                size: Vec2::new(900., crate::hud::STRIPS_H) * scale,
                inverse_scale_factor: scale.recip(),
                ..default()
            },
            UiGlobalTransform::default(),
            Visibility::Inherited,
        ));
        let free = Rect::new(
            0.,
            0.,
            window.x - 370.,
            window.y - crate::hud::HAND_ZONE_H - crate::hud::STRIPS_H,
        );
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
