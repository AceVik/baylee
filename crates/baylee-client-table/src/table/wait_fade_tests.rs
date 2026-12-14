//! The mats do not blink while every seat passes (owner, 09.12.2026): the
//! seat the game waits on is settled (`hud::WaitPace`) and the mats' light
//! fades to it ([`MatLight`]), through the real `pace_the_wait` and
//! [`sync_zones`].

use super::*;
use baylee_client_core::test_support::ViewBuilder;
use baylee_engine::choice::Pending;

const FRAME: f32 = 1.0 / 60.0;

/// This client's seat, and the house's.
const ME: u8 = 0;
const HOUSE: u8 = 1;

/// A duel at a table with a mat per seat, waiting on `awaiting`.
fn table(awaiting: u8, reduce_motion: bool) -> App {
    let mut duel = Duel::default();
    duel.receive_view(ViewBuilder::new(2).with_awaiting(Some(awaiting)).build());
    crate::rebuild_board(&mut duel);
    let index = SceneIndex {
        glow_image: Some(Handle::default()),
        quad: Some(Handle::default()),
        ..SceneIndex::default()
    };
    let mut prefs = crate::prefs::Prefs::default();
    prefs.edit().reduce_motion = reduce_motion;
    let mut app = App::new();
    app.init_resource::<Time>()
        .insert_resource(prefs)
        .init_resource::<crate::hud::WaitPace>()
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<crate::matmat::MatMaterial>>()
        .init_resource::<Assets<StandardMaterial>>()
        .insert_resource(index)
        .insert_resource(duel)
        .add_systems(Update, (crate::hud::pace_the_wait, sync_zones).chain());
    app
}

/// The view moved on to wait on `seat`, as the next snapshot.
fn wait_on(duel: &mut Duel, seat: u8) {
    let seq = duel.view.as_ref().map_or(1, |view| view.seq + 1);
    let mut view = ViewBuilder::new(2).with_awaiting(Some(seat)).build();
    view.seq = seq;
    duel.receive_view(view);
    crate::rebuild_board(duel);
}

/// One frame, with the view moved on to wait on `awaiting` first if given.
fn frame(app: &mut App, awaiting: Option<u8>) {
    if let Some(seat) = awaiting {
        wait_on(&mut app.world_mut().resource_mut::<Duel>(), seat);
    }
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(std::time::Duration::from_secs_f32(FRAME));
    app.update();
}

/// What a seat's mat is drawn with now.
fn mat(app: &App, seat: u8) -> crate::matmat::MatParams {
    let handle = app.world().resource::<SceneIndex>().zones[&PlayerId::new(seat)]
        .mat_material
        .clone();
    app.world()
        .resource::<Assets<crate::matmat::MatMaterial>>()
        .get(&handle)
        .expect("the mat's material")
        .params
}

#[test]
fn mat_light_keeps_its_phase_through_tempo_and_accessibility_changes() {
    let mut app = table(ME, false);
    let phase = |app: &App| {
        let params = mat(app, ME);
        app.world().resource::<Time>().elapsed_secs_wrapped() * params.motion + params.phase_offset
    };
    frame(&mut app, None);
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(std::time::Duration::from_secs(1234));
    app.update();
    let before = phase(&app);
    app.world_mut()
        .resource_mut::<crate::prefs::Prefs>()
        .edit()
        .motion_speed = baylee_client_core::prefs::MotionSpeed::Double;
    frame(&mut app, None);
    let faster = phase(&app);
    assert!((faster - before - FRAME * 2.).abs() < 0.001);
    app.world_mut()
        .resource_mut::<crate::prefs::Prefs>()
        .edit()
        .reduce_motion = true;
    for _ in 0..10 {
        frame(&mut app, None);
    }
    assert!((phase(&app) - faster).abs() < 0.001);
    app.world_mut()
        .resource_mut::<crate::prefs::Prefs>()
        .edit()
        .reduce_motion = false;
    frame(&mut app, None);
    assert!((phase(&app) - faster - FRAME * 2.).abs() < 0.001);
}

#[test]
fn ambient_motion_can_change_at_a_settled_table_without_waiting_for_a_turn() {
    let mut app = table(ME, false);
    frame(&mut app, None);
    assert!(mat(&app, ME).motion > 0.);
    let mut q = crate::quality::InUse::default();
    q.0.effects = baylee_client_core::graphics::Effects::Low;
    app.insert_resource(q);
    frame(&mut app, None);
    assert!(mat(&app, ME).motion.abs() < f32::EPSILON);
    q.0.effects = baylee_client_core::graphics::Effects::High;
    app.insert_resource(q);
    frame(&mut app, None);
    assert!(mat(&app, ME).motion > 0.);
    app.world_mut()
        .resource_mut::<crate::prefs::Prefs>()
        .edit()
        .reduce_motion = true;
    frame(&mut app, None);
    assert!(mat(&app, ME).motion.abs() < f32::EPSILON);
}

/// Every seat passes, a frame or two apart, for two seconds: the far mat
/// never lights for the house and this seat's never dims; then the house
/// really is asked, and its mat fades up a little each frame instead of
/// cutting, and a settled table writes neither material.
#[test]
fn a_pass_round_the_table_does_not_blink_the_mats() {
    let mut app = table(ME, false);
    for _ in 0..60 {
        frame(&mut app, None);
    }
    let (mine, theirs) = (mat(&app, ME), mat(&app, HOUSE));
    assert!(
        mine.awaited > 0.99 && theirs.awaited < 0.01,
        "settled on me"
    );

    for i in 0..120 {
        // Two frames on the house, one on this seat's standing orders.
        frame(&mut app, Some(if i % 3 == 2 { ME } else { HOUSE }));
        assert_eq!(
            mat(&app, HOUSE),
            theirs,
            "the house's mat blinked at frame {i}"
        );
        assert_eq!(mat(&app, ME), mine, "this seat's mat blinked at frame {i}");
    }

    // The house holds on to it.
    let mut last = mat(&app, HOUSE);
    let mut rose = false;
    for i in 0..120 {
        frame(&mut app, Some(HOUSE));
        let now = mat(&app, HOUSE);
        assert!(
            (now.accent.w - last.accent.w).abs() < 0.05 && (now.awaited - last.awaited).abs() < 0.1,
            "the house's mat jumped {last:?} → {now:?} at frame {i}"
        );
        rose |= now.accent.w > last.accent.w;
        last = now;
    }
    assert!(rose, "the house's mat never lit");
    assert!(
        (last.accent.w - 1.0).abs() < 1e-6 && (last.awaited - 1.0).abs() < 1e-6,
        "the house is shown as asked: {last:?}"
    );
    assert!(mat(&app, ME).awaited < 1e-6, "and this seat is not");

    let written = |app: &App| {
        (
            app.world()
                .resource_ref::<Assets<crate::matmat::MatMaterial>>()
                .last_changed(),
            app.world()
                .resource_ref::<Assets<StandardMaterial>>()
                .last_changed(),
        )
    };
    let before = written(&app);
    for _ in 0..10 {
        frame(&mut app, None);
    }
    assert_eq!(written(&app), before, "a settled table writes a material");
}

/// This seat's own question, still unanswered, starts its mat lighting on
/// the frame it is asked: the settle never stands between a player and
/// their turn to act.
#[test]
fn this_seats_own_question_lights_its_mat_at_once() {
    let mut app = table(HOUSE, false);
    for _ in 0..60 {
        frame(&mut app, None);
    }
    {
        let mut duel = app.world_mut().resource_mut::<Duel>();
        wait_on(&mut duel, ME);
        duel.receive_choice(Pending::Priority {
            player: PlayerId::new(ME),
            legal: Box::default(),
        });
    }
    frame(&mut app, None);
    let (mine, theirs) = (mat(&app, ME), mat(&app, HOUSE));
    assert!(
        mine.awaited > 0.0 && theirs.awaited < 1.0,
        "asked, and the wait has not started to move: {mine:?} {theirs:?}"
    );
}

/// Reduced motion draws each settled mood as it is reached: no fade, and
/// still no blink.
#[test]
fn reduced_motion_cuts_to_a_settled_wait_and_still_does_not_blink() {
    let mut app = table(ME, true);
    frame(&mut app, None);
    let theirs = mat(&app, HOUSE);
    for i in 0..12 {
        frame(&mut app, Some(if i % 2 == 0 { HOUSE } else { ME }));
        assert_eq!(
            mat(&app, HOUSE),
            theirs,
            "the house's mat blinked at frame {i}"
        );
    }
    // Past the settle: a third of a second on the house.
    for _ in 0..20 {
        frame(&mut app, Some(HOUSE));
    }
    let lit = mat(&app, HOUSE);
    assert!(
        (lit.accent.w - 1.0).abs() < 1e-6 && (lit.awaited - 1.0).abs() < 1e-6,
        "settled and cut to: {lit:?}"
    );
}
