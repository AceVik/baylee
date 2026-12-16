//! The free table's hands, through the client's own systems: the pointer
//! moves boards only while arranging and plays only while not, a turned
//! and sized board is taken where it is drawn, and what reads a seat's
//! place follows a moved board.

use super::*;
use crate::table::{CameraRig, Canvas};
use baylee_client_core::layout::free::RAISE;
use baylee_client_core::tableview::Arrangement;
use baylee_client_core::test_support::{ViewBuilder, token};
use baylee_core::ids::{Defender, ObjectId};
use baylee_engine::choice::Pending;
use bevy::window::PrimaryWindow;

const WINDOW: Vec2 = Vec2::new(1440.0, 900.0);

fn obj(slot: u32) -> ObjectId {
    ObjectId::new(slot, 0)
}

/// A free table of `seats`, the board at place 1 already placed as given,
/// laid by the client's own `rebuild_board`.
fn free_duel(seats: u8, placed: Option<Placed>) -> Duel {
    let mut duel = Duel::default();
    duel.receive_view(
        ViewBuilder::new(seats)
            .with_battlefield(0, vec![token(10, 0, "Bear", 2, 2)])
            .build(),
    );
    duel.arrangement = Arrangement::Free;
    duel.free.boards[1] = placed;
    crate::rebuild_board(&mut duel);
    duel
}

/// The lens of the home shot the client takes of `duel`'s table.
fn home_lens(duel: &Duel) -> Lens {
    let layout = duel.framed_layout().expect("laid");
    Lens::new(CameraRig::home(layout, Canvas::hud(WINDOW)), WINDOW)
}

/// The first switch changes nothing: the client lays a free table with no
/// placement exactly as it lays the ring, and keeps the ring as its frame.
#[test]
fn a_free_table_with_nothing_placed_is_the_ring() {
    for seats in [2_u8, 4, 5] {
        let free = free_duel(seats, None);
        let mut ring = free_duel(seats, None);
        ring.arrangement = Arrangement::Ring;
        crate::rebuild_board(&mut ring);
        assert_eq!(free.layout, ring.layout, "{seats} seats");
        assert_eq!(free.free.base, ring.layout, "the frame is the ring");
        assert!(ring.free.base.is_none(), "the ring has no free base");
        assert!(free.free.raises.iter().all(|(_, r)| *r == 0.0));
    }
}

/// Picking reads a board as drawn: turned 40° and half as large again, its
/// body is taken wherever it now lies, its knob turns it, a corner sizes it,
/// and where the ring's board stood and the moved one does not, nothing is.
#[test]
fn a_turned_and_sized_board_is_taken_where_it_is_drawn() {
    let placed = Placed::new(Vec2::new(0.06, -0.08), 40_f32.to_radians(), 1.5, 1);
    let duel = free_duel(4, Some(placed));
    let layout = duel.layout.as_ref().expect("laid");
    let lens = home_lens(&duel);
    let frames = frames(layout, &duel.free, &lens);
    let slot = *slot_of(layout, 1).expect("on the felt");
    let base = *slot_of(duel.free.base.as_ref().expect("free"), 1).expect("ring");
    assert!((slot.scale / base.scale - 1.5).abs() < 1e-3);
    let raise = duel.free.raise_of(slot.player);
    let screen = |p: Vec2| {
        lens.project_world(to_world(p, TABLE_Y + raise))
            .expect("in front of the eye")
    };

    for lane in baylee_client_core::layout::LaneKind::ALL {
        let (frame, grip, at) =
            pick(layout, &frames, &lens, screen(slot.lane_center(lane))).expect("on the board");
        assert_eq!((frame.board, grip), (1, Grip::Move), "{lane:?}");
        assert!(
            at.distance(slot.lane_center(lane)) < 0.05,
            "read on its own plane"
        );
    }
    let frame = frames.iter().find(|f| f.board == 1).expect("framed");
    assert_eq!(
        pick(layout, &frames, &lens, frame.knob).map(|(f, g, _)| (f.board, g)),
        Some((1, Grip::Turn))
    );
    for corner in frame.corners {
        assert_eq!(
            pick(layout, &frames, &lens, corner).map(|(f, g, _)| (f.board, g)),
            Some((1, Grip::Scale))
        );
    }
    // A point of the ring's board 1 that the moved board does not cover.
    let side = Vec2::new(base.facing.cos(), -base.facing.sin());
    let gone = (0..40_u8)
        .map(|k| {
            base.footprint_center()
                + side * (base.footprint().x * (f32::from(k) / 40.0 - 0.5) * 1.9)
        })
        .find(|p| !free::holds(&slot, *p) && layout.on_felt().all(|s| !free::holds(s, *p)))
        .expect("the board left some of its old place bare");
    let bare = lens.project(gone).expect("in front of the eye");
    assert_eq!(pick(layout, &frames, &lens, bare), None);
}

/// Where two boards overlap the one taken last lies a rung higher, and the
/// pointer takes it, not the one under it.
#[test]
fn where_two_boards_overlap_the_pointer_takes_the_upper() {
    let mut duel = free_duel(2, None);
    let base = duel.free.base.clone().expect("free");
    let (lo, hi) = base.extent().expect("seats");
    // The far board pulled down half over mine.
    let mine = base.slots[0].footprint_center();
    let far = base.slots[1].footprint_center();
    let shift = (mine + Vec2::new(0.0, 2.0) - far) / (hi - lo);
    duel.free.boards[1] = Some(Placed::new(shift, 0.0, 1.0, 0));
    free::to_top(&mut duel.free.boards, 1);
    relay(&mut duel);
    let layout = duel.layout.clone().expect("laid");
    assert!(free::overlap(&layout.slots[0], &layout.slots[1]));
    assert_eq!(duel.free.raise_of(layout.slots[1].player), RAISE);
    assert_eq!(duel.free.raise_of(layout.slots[0].player), 0.0);
    let lens = home_lens(&duel);
    let frames = frames(&layout, &duel.free, &lens);
    let both = (0..60_u8)
        .map(|k| mine + Vec2::new((f32::from(k) - 30.0) * 0.3, 1.0))
        .find(|p| free::holds(&layout.slots[0], *p) && free::holds(&layout.slots[1], *p))
        .expect("the two overlap somewhere");
    let at = lens
        .project_world(to_world(both, TABLE_Y + RAISE))
        .expect("in front of the eye");
    assert_eq!(
        pick(&layout, &frames, &lens, at).map(|(f, g, _)| (f.board, g)),
        Some((1, Grip::Move)),
        "the upper board is taken"
    );
    // Mine taken now: mine is on top.
    free::to_top(&mut duel.free.boards, 0);
    relay(&mut duel);
    assert!(
        duel.free.raise_of(layout.slots[0].player) > duel.free.raise_of(layout.slots[1].player)
    );
}

/// An app with the pointer's hands on the boards, a window, a home camera
/// and the mouse.
fn hands(duel: Duel) -> App {
    let lens_rig = CameraRig::home(duel.framed_layout().expect("laid"), Canvas::hud(WINDOW));
    let mut app = App::new();
    app.insert_resource(duel)
        .init_resource::<crate::settings::ClientSettings>()
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<Time<Real>>()
        .insert_resource(ShownRig::standing(lens_rig))
        .add_systems(Update, hold_the_boards);
    let mut window = Window::default();
    window.resolution.set(WINDOW.x, WINDOW.y);
    app.world_mut().spawn((window, PrimaryWindow));
    app
}

fn cursor_to(app: &mut App, at: Vec2) {
    let mut windows = app
        .world_mut()
        .query_filtered::<&mut Window, With<PrimaryWindow>>();
    let mut window = windows.single_mut(app.world_mut()).expect("a window");
    window.set_cursor_position(Some(at));
}

fn press(app: &mut App, at: Vec2) {
    cursor_to(app, at);
    app.world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .press(MouseButton::Left);
    app.update();
    app.world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .clear();
}

fn drag_to(app: &mut App, at: Vec2) {
    cursor_to(app, at);
    app.update();
}

fn release(app: &mut App) {
    app.world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .release(MouseButton::Left);
    app.update();
    app.world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .clear();
}

/// While the table plays, a press and a drag over a board move nothing;
/// arranging, the same hand moves it, a corner sizes it, the knob turns
/// it, and the release keeps all of it on this device.
#[test]
#[allow(clippy::too_many_lines)] // one hand: playing, a move, a size, a turn, done
fn a_board_moves_only_while_arranging_and_is_kept_when_let_go() {
    let duel = free_duel(4, None);
    let lens = home_lens(&duel);
    let laid = duel.layout.clone().expect("laid");
    let middle = |layout: &TableLayout| slot_of(layout, 1).expect("on the felt").footprint_center();
    let mut app = hands(duel);
    let at = lens.project(middle(&laid)).expect("seen");

    // Playing: nothing moves.
    press(&mut app, at);
    drag_to(&mut app, at + Vec2::new(90.0, 30.0));
    release(&mut app);
    let duel = app.world().resource::<Duel>();
    assert_eq!(
        duel.layout.as_ref(),
        Some(&laid),
        "no board moved while playing"
    );
    assert!(duel.free.hold.is_none() && duel.free.boards.iter().all(Option::is_none));

    // Arranging: the body follows the hand.
    app.world_mut().resource_mut::<Duel>().free.arranging = true;
    press(&mut app, at);
    assert_eq!(
        app.world()
            .resource::<Duel>()
            .free
            .hold
            .map(|h| (h.board, h.grip)),
        Some((1, Grip::Move))
    );
    drag_to(&mut app, at + Vec2::new(90.0, 30.0));
    let moved = middle(
        app.world()
            .resource::<Duel>()
            .layout
            .as_ref()
            .expect("laid"),
    );
    let want = lens
        .on_plane(at + Vec2::new(90.0, 30.0), TABLE_Y)
        .map(|w| Vec2::new(w.x, -w.z))
        .expect("on the table");
    let from = lens
        .on_plane(at, TABLE_Y)
        .map(|w| Vec2::new(w.x, -w.z))
        .expect("on the table");
    assert!(
        moved.distance(middle(&laid) + (want - from)) < 0.05,
        "the board's middle travelled with the pointer: {moved} against {}",
        middle(&laid) + (want - from)
    );
    release(&mut app);
    let (kept, held) = {
        let duel = app.world().resource::<Duel>();
        (duel.free.boards, duel.free.hold)
    };
    assert!(held.is_none());
    assert_eq!(
        app.world()
            .resource::<crate::settings::ClientSettings>()
            .table
            .free
            .at(4),
        kept,
        "let go, it is kept on this device"
    );
    assert!(kept[1].is_some_and(|p| !p.untouched()));

    // A corner, pulled out from the middle: the board grows about it.
    let layout = app.world().resource::<Duel>().layout.clone().expect("laid");
    let frame = frames(&layout, &app.world().resource::<Duel>().free, &lens)
        .into_iter()
        .find(|f| f.board == 1)
        .expect("framed");
    let centre = frame.corners.iter().copied().sum::<Vec2>() / 4.0;
    let scale_before = slot_of(&layout, 1).expect("on").scale;
    press(&mut app, frame.corners[2]);
    drag_to(&mut app, centre + (frame.corners[2] - centre) * 1.3);
    release(&mut app);
    let layout = app.world().resource::<Duel>().layout.clone().expect("laid");
    let scale_after = slot_of(&layout, 1).expect("on").scale;
    assert!(
        scale_after > scale_before * 1.2,
        "{scale_before} → {scale_after}"
    );

    // The knob, carried a quarter round the middle: the board turns.
    let frame = frames(&layout, &app.world().resource::<Duel>().free, &lens)
        .into_iter()
        .find(|f| f.board == 1)
        .expect("framed");
    let before_slot = *slot_of(&layout, 1).expect("on");
    let centre = frame.corners.iter().copied().sum::<Vec2>() / 4.0;
    press(&mut app, frame.knob);
    let arm = frame.knob - centre;
    let target = centre + Vec2::new(-arm.y, arm.x);
    drag_to(&mut app, target);
    release(&mut app);
    let layout = app.world().resource::<Duel>().layout.clone().expect("laid");
    let after_slot = *slot_of(&layout, 1).expect("on");
    // What the hand asked, read on the table: the knob's bearing round the
    // board's middle, from where it was taken to where it was let go.
    let on_table = |p: Vec2| {
        lens.on_plane(p, TABLE_Y + frame.raise)
            .map(|w| Vec2::new(w.x, -w.z))
            .expect("on the table")
    };
    let pivot = before_slot.footprint_center();
    let bearing = |p: Vec2| {
        let d = on_table(p) - pivot;
        d.y.atan2(d.x)
    };
    let asked = bearing(target) - bearing(frame.knob);
    // A counter-clockwise turn takes its angle off the facing.
    let off = (after_slot.facing - before_slot.facing + asked).rem_euclid(core::f32::consts::TAU);
    assert!(
        off < 0.02 || off > core::f32::consts::TAU - 0.02,
        "turned {}° where the hand asked {}°",
        (before_slot.facing - after_slot.facing).to_degrees(),
        asked.to_degrees()
    );
    assert!(asked.abs() > 0.5, "the hand asked for a real turn");
    assert!(
        after_slot.footprint_center().distance(pivot) < 0.02,
        "it turned about its middle"
    );

    // Done: the hands let go of the table again.
    app.world_mut().resource_mut::<Duel>().free.stop();
    let before = app.world().resource::<Duel>().layout.clone();
    press(&mut app, frame.knob);
    drag_to(&mut app, frame.knob + Vec2::new(40.0, 40.0));
    release(&mut app);
    assert_eq!(app.world().resource::<Duel>().layout, before);
}

/// A double click on a board's body puts it back where the ring lays it,
/// and the reset is kept.
#[test]
fn a_double_click_puts_a_board_back() {
    let placed = Placed::new(Vec2::new(0.05, 0.0), 0.3, 1.2, 1);
    let mut duel = free_duel(4, Some(placed));
    duel.free.arranging = true;
    let lens = home_lens(&duel);
    let at = lens
        .project(
            slot_of(duel.layout.as_ref().expect("laid"), 1)
                .expect("on")
                .footprint_center(),
        )
        .expect("seen");
    let ring = duel.free.base.clone();
    let mut app = hands(duel);
    press(&mut app, at);
    release(&mut app);
    press(&mut app, at);
    release(&mut app);
    let duel = app.world().resource::<Duel>();
    assert_eq!(duel.free.boards[1], None);
    assert_eq!(
        duel.layout, ring,
        "every board where the ring lays it again"
    );
}

/// The table's own presses answer nothing while the boards are arranged —
/// a creature asked to attack is not declared, a seat's plate not aimed
/// at — and the HUD around the table goes on answering; arranging done,
/// the same creature attacks.
#[test]
fn while_arranging_the_table_s_presses_answer_nothing() {
    use crate::input::tests::click;
    let mut duel = free_duel(2, None);
    duel.receive_choice(Pending::ChooseAttackers {
        alone: Vec::new(),
        minimum_required: None,
        player: baylee_core::ids::PlayerId::new(0),
        attackers: vec![obj(10)],
        defenders: vec![Defender::Player(baylee_core::ids::PlayerId::new(1))],
        required: Vec::new(),
        limits: Vec::new(),
    });
    duel.free.arranging = true;
    let mut app = crate::input::tests::pointer_app(duel);
    let bear = app
        .world_mut()
        .spawn(crate::table::CardVisual {
            object: obj(10),
            count: 1,
        })
        .id();
    let concede = app
        .world_mut()
        .spawn((
            Node::default(),
            crate::hud::MenuButton {
                action: crate::hud::MenuAction::Concede,
            },
        ))
        .id();
    let attacking = |app: &App| {
        app.world()
            .resource::<Duel>()
            .interaction
            .as_ref()
            .and_then(baylee_client_core::Interaction::confirm)
    };
    let nobody = Some(baylee_engine::choice::PlayerAction::DeclareAttackers { attackers: vec![] });

    click(&mut app, bear);
    assert_eq!(
        attacking(&app),
        nobody,
        "a card pressed while arranging is not declared"
    );
    click(&mut app, concede);
    assert!(
        app.world().resource::<Duel>().concede_armed,
        "the HUD answers while the boards are arranged"
    );

    app.world_mut().resource_mut::<Duel>().free.stop();
    click(&mut app, bear);
    assert_eq!(
        attacking(&app),
        Some(baylee_engine::choice::PlayerAction::DeclareAttackers {
            attackers: vec![(
                obj(10),
                Defender::Player(baylee_core::ids::PlayerId::new(1))
            )]
        }),
        "playing again, the same press declares it"
    );
}

/// What reads a seat's place follows its board: an attack on a moved and
/// turned opponent ends on that board's plate where the board now lies,
/// not where the ring laid it.
#[test]
fn an_attack_line_ends_on_the_moved_board() {
    use baylee_view::AttackerView;
    let placed = Placed::new(Vec2::new(0.12, -0.15), 55_f32.to_radians(), 0.8, 1);
    let mut duel = free_duel(2, Some(placed));
    let mut view = duel.view.clone().expect("a view");
    view.combat = ViewBuilder::new(2)
        .with_combat(
            vec![AttackerView {
                creature: obj(10),
                defending: Defender::Player(baylee_core::ids::PlayerId::new(1)),
                blocked: false,
            }],
            vec![],
        )
        .build()
        .combat;
    duel.receive_view(view);
    crate::rebuild_board(&mut duel);
    let laid = *slot_of(duel.layout.as_ref().expect("laid"), 1).expect("on");
    let ring = *slot_of(duel.free.base.as_ref().expect("free"), 1).expect("on");
    let anchor = |slot: &SeatSlot| {
        let [a, b, _, d] = slot.ledge_corners();
        a.midpoint(d).lerp(b, 0.12)
    };

    let mut app = App::new();
    app.insert_resource(duel)
        .init_resource::<crate::combatlines::LineAssets>()
        .init_resource::<crate::combatlines::FocusAssets>()
        .init_resource::<Time>()
        .init_resource::<crate::prefs::Prefs>()
        .insert_resource(Assets::<Mesh>::default())
        .insert_resource(Assets::<StandardMaterial>::default())
        .insert_resource(Assets::<crate::arrowmat::ArrowMaterial>::default())
        .add_systems(Update, crate::combatlines::sync_combat_lines);
    let tail = Vec3::new(0.5, 0.0, 3.0);
    app.world_mut().spawn((
        crate::table::CardVisual {
            object: obj(10),
            count: 1,
        },
        Transform::from_translation(tail),
    ));
    app.update();
    let mut lines = app
        .world_mut()
        .query::<(&crate::combatlines::CombatLine, &Transform)>();
    let (_, at) = lines.single(app.world()).expect("one attack, one arrow");
    // The arrow is laid at its chord's middle: the head is the tail's mirror.
    let head = 2.0 * at.translation - tail;
    let head = Vec2::new(head.x, -head.z);
    assert!(
        head.distance(anchor(&laid)) < 0.05,
        "the arrow ends on the moved board's plate: {head} against {}",
        anchor(&laid)
    );
    assert!(
        head.distance(anchor(&ring)) > 1.0,
        "not where the ring laid it"
    );
}

/// The frames, drawn and placed, write nothing on a second frame of a
/// still table under a still pointer.
#[test]
fn still_frames_are_not_written_again() {
    let mut duel = free_duel(4, None);
    duel.free.arranging = true;
    let rig = CameraRig::home(duel.framed_layout().expect("laid"), Canvas::hud(WINDOW));
    let mut app = App::new();
    app.insert_resource(duel)
        .insert_resource(ShownRig::standing(rig))
        .init_resource::<FramesShown>()
        .add_systems(Update, (sync_the_frames, place_the_frames).chain());
    let mut window = Window::default();
    window.resolution.set(WINDOW.x, WINDOW.y);
    app.world_mut().spawn((window, PrimaryWindow));
    app.update();
    app.update();
    let shown = app.world().resource::<FramesShown>().0.len();
    assert_eq!(shown, 4, "a frame for every board");
    let tick = app.world().read_change_tick();
    app.update();
    let mut parts = app
        .world_mut()
        .query_filtered::<(Ref<UiTransform>, Ref<BackgroundColor>, Ref<Visibility>), With<FramePart>>();
    let now = app.world().read_change_tick();
    let mut count = 0;
    for (transform, ground, seen) in parts.iter(app.world()) {
        count += 1;
        assert!(
            !transform.last_changed().is_newer_than(tick, now),
            "a transform rewritten"
        );
        assert!(
            !ground.last_changed().is_newer_than(tick, now),
            "a colour rewritten"
        );
        assert!(
            !seen.last_changed().is_newer_than(tick, now),
            "a visibility rewritten"
        );
    }
    assert_eq!(count, 4 * 10, "ten parts a board");
    assert!(
        !app.world()
            .resource_ref::<Duel>()
            .last_changed()
            .is_newer_than(tick, now)
    );
}

/// A board laid over another keeps its plate: where the boards meet, the
/// plate that found no room off the other's felt stands over it rather
/// than hiding, at a table whose boards apart keep their plates off each
/// other as the ring's do.
#[test]
fn a_plate_stays_where_the_player_laid_one_board_over_another() {
    use crate::hud::seatbar::attached::plate_on;
    let mut duel = free_duel(2, None);
    let base = duel.free.base.clone().expect("free");
    let (lo, hi) = base.extent().expect("seats");
    let mine = base.slots[0].footprint_center();
    let far = base.slots[1].footprint_center();
    // The far board laid half over mine, turned a little.
    let shift = (mine + Vec2::new(1.5, 2.5) - far) / (hi - lo);
    duel.free.boards[1] = Some(Placed::new(shift, 0.3, 1.0, 1));
    relay(&mut duel);
    let layout = duel.layout.clone().expect("laid");
    assert!(free::overlap(&layout.slots[0], &layout.slots[1]));
    let lens = home_lens(&duel);
    let hand_top = WINDOW.y - crate::hud::HAND_ZONE_H;
    for slot in &layout.slots {
        assert!(
            plate_on(&layout, &lens, slot.player, (1.0, hand_top)).is_some(),
            "{:?} lost its plate",
            slot.player
        );
    }
}

/// The first switch moves nothing on the screen either: the camera's home
/// for a free table with nothing placed is the ring's. Except where the
/// arranging button beside the pill would lie on a seat's place, which no
/// HUD corner may (DESIGN-v8 §2.2): there the free table's home keeps below
/// the pill and its button, about 60 px lower: eight seats from 1280 to
/// 1708 wide (not at 1920), and a duel at 1024 × 640. Measured 16.12.2026; a
/// table that starts or stops differing fails here.
#[test]
fn the_free_table_s_home_is_the_ring_s() {
    use crate::table::Shot;
    let mut moved = Vec::new();
    for window in [
        Vec2::new(1440.0, 900.0),
        Vec2::new(1280.0, 800.0),
        Vec2::new(1708.0, 1028.0),
        Vec2::new(1920.0, 1080.0),
        Vec2::new(1024.0, 640.0),
    ] {
        let canvas = Canvas::hud(window);
        for seats in 2..=8_u8 {
            // Laid for this window, as the client lays it.
            let mut duel = free_duel(seats, None);
            duel.canvas_aspect = Some(canvas.aspect());
            duel.canvas_frame = Some(baylee_client_core::tableview::TableFrame::of(
                window.x, window.y,
            ));
            crate::rebuild_board(&mut duel);
            let layout = duel.framed_layout().expect("laid");
            let shot = |arrangement| Shot {
                arrangement,
                ..Shot::default()
            };
            let ring = CameraRig::home_shot(layout, canvas, shot(Arrangement::Ring)).0;
            let free = CameraRig::home_shot(layout, canvas, shot(Arrangement::Free)).0;
            if ring == free {
                continue;
            }
            let (ring, free) = (Lens::new(ring, window), Lens::new(free, window));
            let most = layout
                .corners(0.0)
                .into_iter()
                .filter_map(|p| Some(ring.project(p)?.distance(free.project(p)?)))
                .fold(0.0_f32, f32::max);
            assert!(most < 70.0, "{window}, {seats} seats: {most:.1} px");
            moved.push((window.x as u32, seats));
        }
    }
    assert_eq!(
        moved,
        [(1440, 8), (1280, 8), (1708, 8), (1024, 2)],
        "where the free table's home is not the ring's"
    );
}

/// While the boards are arranged the camera stays home: a seat chosen then
/// is not visited, and is visited again once arranging is done.
#[test]
fn the_camera_stays_home_while_the_boards_are_arranged() {
    let mut duel = free_duel(4, None);
    let seat = duel.layout.as_ref().expect("laid").slots[2].player;
    duel.visiting = Some(seat);
    assert_eq!(duel.camera_visit(), Some(seat), "a free table visits");
    duel.free.arranging = true;
    assert_eq!(duel.camera_visit(), None, "not while arranging");
    duel.free.arranging = false;
    assert_eq!(duel.camera_visit(), Some(seat));
}
