use super::*;
use crate::hud::{DrawerRoot, LogPanel, MenuPanel, StackPanel, TrayPanel};
use crate::table::{
    CameraPose, CameraRig, Lens, ShownRig, TableCamera, apply_camera_rig, frame_table,
};
use baylee_core::ids::PlayerId;

#[test]
fn emperor_keeps_the_crowns_between_the_generals_from_every_chair() {
    use baylee_core::ids::SeatSet;
    for me in 0..6 {
        let mut view = baylee_client_core::test_support::ViewBuilder::new(6).build();
        view.seat = PlayerId::new(me);
        view.table = Some(baylee_view::TableFacts {
            game_type: baylee_core::preset::GameType::Emperor,
            roles: None,
            winners: SeatSet::new(),
            final_traitor: None,
            division: None,
            emperor: Some(baylee_view::EmperorTable {
                limited: false,
                choosing_defender: false,
                reach: [SeatSet::new(); 6],
                adjacent: [SeatSet::new(); 6],
                defender: None,
                drawn: SeatSet::new(),
            }),
            archenemy: None,
        });
        for (width, height) in [(1920., 1080.), (1366., 768.), (844., 390.)] {
            let mut duel = Duel {
                view: Some(view.clone()),
                canvas_frame: Some(TableFrame::of(width, height)),
                canvas_aspect: Some(Canvas::hud(Vec2::new(width, height)).aspect()),
                ..default()
            };
            crate::rebuild_board(&mut duel);
            assert!(!crate::boards::one_at_a_time(&duel));
            let layout = duel.layout.as_ref().unwrap();
            assert_eq!(layout.local().unwrap().player, view.seat);
            for first in [0, 3] {
                let [left, crown, right] = [first, first + 1, first + 2]
                    .map(|i| layout.shown(PlayerId::new(i)).unwrap().center);
                assert!(left.midpoint(right).distance(crown) < 0.001);
                assert!((left.y - right.y).abs() < 0.001);
                assert_eq!(crown.y < 0., first / 3 == me / 3);
                assert_eq!(left.x < right.x, first / 3 == me / 3);
            }
        }
    }
}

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

const WINDOW: Vec2 = Vec2::new(1440., 900.);

fn camera_app(duel: Duel) -> (App, Entity) {
    let mut app = App::new();
    let mut time = Time::<()>::default();
    time.advance_by(std::time::Duration::from_secs_f32(1. / 60.));
    app.insert_resource(time)
        .insert_resource(duel)
        .init_resource::<CameraPose>()
        .init_resource::<CameraRig>()
        .init_resource::<ShownRig>()
        .init_resource::<crate::prefs::Prefs>()
        .add_systems(Update, (frame_table, apply_camera_rig).chain());
    let mut surface = Window::default();
    surface.resolution.set(WINDOW.x, WINDOW.y);
    app.world_mut().spawn(surface);
    let camera = app
        .world_mut()
        .spawn((TableCamera, Transform::default()))
        .id();
    app.update();
    (app, camera)
}

fn stationary_frame(app: &mut App, camera: Entity, before: CameraRig) {
    app.update();
    assert_eq!(*app.world().resource::<CameraRig>(), before);
    assert_eq!(app.world().resource::<ShownRig>().rig(), Some(before));
    assert_eq!(app.world().get::<Transform>(camera), Some(&before.eye()));
}

#[test]
fn opening_folding_and_resolving_the_stack_never_moves_the_table() {
    for n in [2, 4, 7] {
        let seats = (0..n)
            .map(|p| Seat::alone(PlayerId::new(p)))
            .collect::<Vec<_>>();
        for arrangement in Arrangement::ALL {
            if arrangement != Arrangement::Ring
                && arrangement.offered(seats.len(), TableFrame::Wide).is_err()
            {
                continue;
            }
            let canvas = Canvas::for_table(WINDOW, arrangement);
            let (mut app, camera) = camera_app(Duel {
                arrangement,
                layout: Some(TableLayout::arranged(
                    &seats,
                    canvas.aspect(),
                    arrangement,
                    None,
                )),
                ..default()
            });
            let before = *app.world().resource::<CameraRig>();
            let panel = |height| {
                (
                    ComputedNode {
                        size: Vec2::new(352., height),
                        inverse_scale_factor: 1.,
                        ..default()
                    },
                    UiGlobalTransform::from_translation(Vec2::new(WINDOW.x - 176., 268.)),
                    Visibility::Inherited,
                )
            };
            let stack = app.world_mut().spawn((StackPanel, panel(256.))).id();
            for height in [256., 482., 40., 256.] {
                app.world_mut().entity_mut(stack).insert(panel(height));
                // Long enough to cross the old stack debounce in either direction.
                for _ in 0..15 {
                    stationary_frame(&mut app, camera, before);
                }
            }
            app.world_mut().despawn(stack);
            stationary_frame(&mut app, camera, before);
            app.world_mut().spawn((DrawerRoot, panel(112.)));
            app.world_mut().spawn((LogPanel, panel(300.)));
            app.world_mut().spawn((MenuPanel, panel(280.)));
            app.world_mut().spawn((TrayPanel, panel(260.)));
            stationary_frame(&mut app, camera, before);
        }
    }
}

#[test]
fn spotlight_exchanges_seats_beneath_a_stationary_camera() {
    let seats = (0..4)
        .map(|p| Seat::alone(PlayerId::new(p)))
        .collect::<Vec<_>>();
    let arrangement = Arrangement::Spotlight;
    let aspect = Canvas::hud(WINDOW).aspect();
    let from = TableLayout::arranged(&seats, aspect, arrangement, None);
    let visiting = Some(PlayerId::new(1));
    let to = TableLayout::arranged(&seats, aspect, arrangement, visiting);
    let plan = baylee_client_core::layout::transition::Tear::new(from, to.clone());
    let (mut app, camera) = camera_app(Duel {
        arrangement,
        visiting,
        layout: Some(to),
        ..default()
    });
    let before = *app.world().resource::<CameraRig>();
    for tick in 0..=66u8 {
        let t = f32::from(tick) / 60.;
        let mut duel = app.world_mut().resource_mut::<Duel>();
        duel.layout = Some(plan.staged(t));
        duel.tear = Some(crate::Tear {
            plan: plan.clone(),
            t,
            seed: 1.,
        });
        stationary_frame(&mut app, camera, before);
    }
}

#[test]
fn following_the_turn_keeps_the_same_overview_above_the_hand_and_players() {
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
            PlayersStrip,
            ComputedNode {
                size: Vec2::new(900., crate::hud::STRIPS_H) * scale,
                inverse_scale_factor: scale.recip(),
                ..default()
            },
            UiGlobalTransform::from_translation(
                Vec2::new(
                    460.,
                    window.y - crate::hud::HAND_ZONE_H - crate::hud::STRIPS_H / 2.,
                ) * scale,
            ),
            Visibility::Inherited,
        ));
        let free = Rect::new(
            0.,
            0.,
            window.x,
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
                app.update();
                let home = *app.world().resource::<CameraRig>();
                for seat in &seats {
                    app.world_mut()
                        .resource_mut::<Duel>()
                        .follow_show(seat.player);
                    app.update();
                    let duel = app.world().resource::<Duel>();
                    assert_eq!(duel.visiting, Some(seat.player));
                    assert_eq!(duel.camera_visit(), None);
                    assert_eq!(*app.world().resource::<CameraRig>(), home);
                    let lens = Lens::new(home, window);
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

/// Report 01a27b44d4ec: one tapped land of a pair made a ninth group on a
/// board of eight, and every board grew to twelve cells the moment the
/// spell it paid for was cast. A tapped, damaged or summoning-sick card
/// splits its pile on the felt and never the ring.
#[test]
fn a_tapped_damaged_or_new_card_does_not_grow_the_ring() {
    use baylee_client_core::board::Openings;
    use baylee_client_core::test_support::{ViewBuilder, token};
    let seats = (0..5)
        .map(|p| Seat::alone(PlayerId::new(p)))
        .collect::<Vec<_>>();
    let board = |change: &dyn Fn(&mut baylee_view::PublicObject)| {
        // Seven kinds and a pair: eight groups at rest.
        let mut cards: Vec<_> = (0..7)
            .map(|i| token(i, 0, &format!("Token {i}"), 1, 1))
            .collect();
        cards.push(token(7, 0, "Pair", 1, 1));
        let mut twin = token(8, 0, "Pair", 1, 1);
        change(&mut twin);
        cards.push(twin);
        let view = ViewBuilder::new(5).with_battlefield(0, cards).build();
        let duel = Duel {
            view: Some(view.clone()),
            arrangement: Arrangement::Ring,
            ..default()
        };
        let model = BoardModel::from_view(&view, Openings::none(), &[], crate::cardart::registry());
        playing_layout(&duel, &seats, &model)
    };
    let rest = board(&|_| {});
    assert_eq!(rest, TableLayout::playing_ring(&seats, 16. / 9., 8));
    let tapped = board(&|o| o.status = baylee_view::ObjectStatus::TAPPED);
    let damaged = board(&|o| o.damage = 1);
    let new = board(&|o| o.summoning_sick = true);
    for (what, layout) in [("tapped", tapped), ("damaged", damaged), ("new", new)] {
        assert_eq!(layout, rest, "{what}");
    }
}
