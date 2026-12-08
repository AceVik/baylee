use super::*;
use crate::table::{CameraRig, Canvas, CardVisual, ShownRig, TableCamera, apply_camera_rig};
use baylee_client_core::layout::{LaneKind, TableLayout};
use baylee_core::ids::{Defender, ObjectId, PlayerId};

fn card(x: f32) -> Rect {
    Rect::new(x, 500.0, x + 100.0, 640.0)
}

/// A sheet 620 wide over the middle of a 1708-wide window, its foot on the
/// shelf and its head at 450.
fn sheet() -> Rect {
    Rect::new(544.0, 450.0, 1164.0, 760.0)
}

const ROOM: (f32, f32) = (12.0, 1696.0);

#[test]
fn a_sheet_over_no_creature_stays_where_it_stands() {
    assert!(slide(sheet(), &[card(100.0), card(1300.0)], ROOM, 0.0).abs() < f32::EPSILON);
    // And one already slid stays slid while it covers nothing.
    assert!((slide(sheet(), &[card(100.0)], ROOM, 300.0) - 300.0).abs() < f32::EPSILON);
}

#[test]
fn a_sheet_over_a_creature_slides_the_shorter_way_beside_it() {
    // A creature just right of the middle: the sheet's right edge goes to
    // its left, which is nearer than its left edge going to its right.
    let dx = slide(sheet(), &[card(900.0)], ROOM, 0.0);
    assert!((dx - (900.0 - AIR - 1164.0)).abs() < 1e-3, "{dx}");
    // Two creatures side by side, both under it: past both.
    let dx = slide(sheet(), &[card(800.0), card(910.0)], ROOM, 0.0);
    let moved = Rect::new(sheet().min.x + dx, 0.0, sheet().max.x + dx, 0.0);
    assert!(moved.max.x <= 800.0 || moved.min.x >= 1010.0, "{moved:?}");
}

#[test]
fn a_creature_below_or_above_the_sheet_does_not_move_it() {
    let above = Rect::new(800.0, 100.0, 900.0, 240.0);
    assert!(slide(sheet(), &[above], ROOM, 0.0).abs() < f32::EPSILON);
}

#[test]
fn the_sheet_stays_inside_its_room_and_covers_the_fewest_when_none_is_clear() {
    // A creature every 150 pixels from one edge to the other: nowhere is
    // clear, so the sheet takes the place covering the fewest, and that
    // place is inside the room (the stack panel's clearance on the right).
    let row: Vec<Rect> = (0..11).map(|n| card(12.0 + 150.0 * n as f32)).collect();
    let room = (12.0, 1708.0 - 376.0);
    let dx = slide(sheet(), &row, room, 0.0);
    let moved = Rect::new(sheet().min.x + dx, 0.0, sheet().max.x + dx, 0.0);
    assert!(
        moved.min.x >= room.0 - 0.5 && moved.max.x <= room.1 + 0.5,
        "{moved:?}"
    );
    let covers = |r: Rect| {
        row.iter()
            .filter(|c| c.min.x < r.max.x && c.max.x > r.min.x)
            .count()
    };
    assert!(covers(moved) <= covers(sheet()), "{moved:?}");
    // A sheet wider than its room is left where the layout put it.
    assert!(slide(sheet(), &row, (600.0, 900.0), 0.0).abs() < f32::EPSILON);
}

/// The owner's QA of 06.12.2026, #13, on the table's own geometry: two
/// attackers standing in this seat's creature lane under the real home
/// camera, the open attack sheet tall enough to reach over them, and one of
/// them picked. After the slide, the sheet covers neither, so a click on
/// either reaches the card.
#[test]
#[allow(clippy::too_many_lines)] // one table, built, measured and slid, in two windows
fn the_open_attack_sheet_leaves_both_attackers_uncovered() {
    for (width, height) in [(1708, 1032), (2560, 1440)] {
        let mut app = App::new();
        app.world_mut().spawn(Window {
            resolution: bevy::window::WindowResolution::new(width, height),
            ..default()
        });
        #[allow(clippy::cast_precision_loss)]
        let size = Vec2::new(width as f32, height as f32);
        let canvas = Canvas::hud(size);
        let seats: Vec<_> = (0..2).map(PlayerId::new).collect();
        let table = TableLayout::new(&seats, canvas.aspect(), None);
        let slot = *table.local().expect("a local seat");
        let mid = slot.lane_center(LaneKind::Creatures);
        let along = Vec2::new(slot.facing.cos(), -slot.facing.sin())
            * baylee_client_core::layout::CARD_WIDTH
            * 0.65;
        let avacyn = ObjectId::new(3, 0);
        let beast = ObjectId::new(4, 0);
        let view = baylee_client_core::test_support::ViewBuilder::new(2)
            .with_battlefield(
                0,
                [
                    baylee_client_core::test_support::token(3, 0, "Archangel Avacyn", 4, 4),
                    baylee_client_core::test_support::token(4, 0, "Questing Beast", 4, 4),
                ],
            )
            .build();
        let mut question = baylee_client_core::Interaction::new(
            baylee_engine::choice::Pending::ChooseAttackers {
                alone: Vec::new(),
                minimum_required: None,
                player: PlayerId::new(0),
                attackers: vec![avacyn, beast],
                defenders: vec![Defender::Player(PlayerId::new(1))],
                required: Vec::new(),
                limits: Vec::new(),
            },
            PlayerId::new(0),
        );
        let _ = question.toggle(avacyn);
        assert!(question.assignment(avacyn).is_some(), "Avacyn is picked");
        assert!(question.is_selectable(avacyn) && question.is_selectable(beast));
        app.insert_resource(Duel {
            interaction: Some(question),
            view: Some(view),
            ..Duel::default()
        })
        .insert_resource(CameraRig::home(&table, canvas))
        .init_resource::<ShownRig>()
        .init_resource::<Time>()
        .init_resource::<crate::prefs::Prefs>()
        .add_systems(Update, (apply_camera_rig, keep_the_asked_clear).chain());
        app.world_mut().spawn((TableCamera, Transform::default()));
        for (object, at) in [(avacyn, mid - along), (beast, mid + along)] {
            let stands =
                Transform::from_translation(crate::table::to_world(at, crate::table::CARD_LIFT))
                    .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2));
            app.world_mut().spawn((
                CardVisual { object, count: 1 },
                stands,
                crate::table::CardRest(stands),
            ));
        }
        let root = app
            .world_mut()
            .spawn((DrawerRoot, super::super::root_node()))
            .id();
        // The cards where the camera draws them, to stand the sheet over.
        app.update();
        let rig = app.world().resource::<ShownRig>().rig().expect("a rig");
        let lens = crate::table::Lens::new(rig, size);
        let boxes: Vec<Rect> = [mid - along, mid + along]
            .into_iter()
            .map(|at| {
                let stands = Transform::from_translation(crate::table::to_world(
                    at,
                    crate::table::CARD_LIFT,
                ))
                .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2));
                let (centre, size) = crate::table::card_box(&lens, &stands).expect("in front");
                Rect::from_center_size(centre, size)
            })
            .collect();
        let bottom = size.y - (crate::hud::HAND_ZONE_H - 1.0);
        let top = boxes.iter().map(|b| b.min.y).fold(f32::INFINITY, f32::min) - 20.0;
        let panel = Vec2::new(620.0, bottom - top);
        let centre = Vec2::new(size.x / 2.0, bottom - panel.y / 2.0);
        let drawn = |dx: f32| Rect::from_center_size(centre + Vec2::new(dx, 0.0), panel);
        let covered = |sheet: Rect| {
            boxes
                .iter()
                .filter(|b| !b.intersect(sheet).is_empty())
                .count()
        };
        assert!(
            covered(drawn(0.0)) > 0,
            "{size}: the sheet in the middle covers an attacker, as reported: {boxes:?}"
        );
        app.world_mut().spawn((
            DrawerZoom::default(),
            Node::default(),
            ComputedNode {
                size: panel,
                ..default()
            },
            UiGlobalTransform::from_translation(centre),
        ));
        app.update();
        let Val::Px(dx) = app.world().get::<Node>(root).expect("the root").left else {
            panic!("{size}: the root was not slid");
        };
        assert_eq!(
            covered(drawn(dx)),
            0,
            "{size}: slid by {dx}, the sheet still covers an attacker: {boxes:?}"
        );
        assert!(
            drawn(dx).min.x >= EDGE - 0.5 && drawn(dx).max.x <= size.x - EDGE + 0.5,
            "{size}: slid off the window"
        );
    }
}

/// Once no combat question stands, the sheet goes back over the middle.
#[test]
fn without_a_combat_question_the_drawer_stands_in_the_middle() {
    let mut app = App::new();
    app.world_mut().spawn(Window::default());
    app.init_resource::<Duel>()
        .init_resource::<ShownRig>()
        .add_systems(Update, keep_the_asked_clear);
    let mut node = super::super::root_node();
    node.left = Val::Px(240.0);
    node.right = Val::Px(-240.0);
    let root = app.world_mut().spawn((DrawerRoot, node)).id();
    app.update();
    let node = app.world().get::<Node>(root).expect("the root");
    assert_eq!((node.left, node.right), (Val::Px(0.0), Val::Px(0.0)));
}

/// The combat sheet on its way out after the declaration was sent: it
/// shrinks where it stood, and the drawer goes back to the middle once it
/// has gone.
#[test]
fn a_sheet_on_its_way_out_leaves_from_where_it_stood() {
    let mut app = App::new();
    app.world_mut().spawn(Window::default());
    app.init_resource::<Duel>()
        .init_resource::<ShownRig>()
        .add_systems(Update, keep_the_asked_clear);
    let mut node = super::super::root_node();
    node.left = Val::Px(240.0);
    node.right = Val::Px(-240.0);
    let root = app.world_mut().spawn((DrawerRoot, node)).id();
    let leaving = app
        .world_mut()
        .spawn((
            DrawerZoom {
                t: 0.5,
                closing: true,
            },
            Node::default(),
            ComputedNode {
                size: Vec2::new(620.0, 200.0),
                ..default()
            },
            UiGlobalTransform::from_translation(Vec2::new(880.0, 500.0)),
        ))
        .id();
    app.update();
    let left = |app: &App| app.world().get::<Node>(root).expect("the root").left;
    assert_eq!(left(&app), Val::Px(240.0), "slid while it leaves");
    app.world_mut().despawn(leaving);
    app.update();
    assert_eq!(left(&app), Val::Px(0.0), "and back once it has gone");
}
