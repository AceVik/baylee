//! The call as a whole: what its keys ask, when its end goes, and what the
//! buttons that begin one say.
use super::*;
use state::Side;

pub(super) fn call(stage: Stage) -> Call {
    Call {
        tag: "1000".into(),
        handle: "Mira#1000".into(),
        stage,
        film: false,
        since: None,
        quality: state::Quality::default(),
        theirs: Side::default(),
        own: Side::default(),
        deaf: false,
        blind: false,
    }
}

#[test]
fn the_clock_reads_as_a_person_says_it() {
    let at = |secs| clock(Duration::from_secs(secs));
    assert_eq!(at(0), "0:00");
    assert_eq!(at(247), "4:07");
    assert_eq!(at(3_729), "1:02:09");
}

#[test]
fn only_a_call_that_still_goes_on_keeps_another_from_beginning() {
    let mut calls = Calls::default();
    assert!(!calls.busy());
    for (stage, busy) in [
        (Stage::Incoming, true),
        (Stage::Outgoing { rings: false }, true),
        (Stage::Talking, true),
        (Stage::Mending, true),
        (Stage::Over(End::HungUp), false),
    ] {
        calls.call = Some(call(stage));
        assert_eq!(calls.busy(), busy, "{stage:?}");
    }
}

#[test]
fn every_state_of_a_call_says_something_and_talking_shows_its_clock() {
    for stage in [
        Stage::Incoming,
        Stage::Outgoing { rings: false },
        Stage::Outgoing { rings: true },
        Stage::Mending,
        Stage::Over(End::HungUp),
        Stage::Over(End::Declined),
        Stage::Over(End::Busy),
        Stage::Over(End::Nobody),
        Stage::Over(End::Missed),
        Stage::Over(End::Elsewhere),
        Stage::Over(End::Lost),
    ] {
        assert!(status(&call(stage), Lang::De).is_some(), "{stage:?}");
    }
    let mut call = call(Stage::Talking);
    assert_eq!(status(&call, Lang::De), Some(P::CallJoining.text(Lang::De)));
    assert_eq!(line(&call), None, "no line to judge yet");
    call.since = Some(web_time::Instant::now());
    assert_eq!(status(&call, Lang::De), None);
    assert_eq!(line(&call), Some(Line::Good));
}

#[test]
fn a_call_that_never_connected_ends_where_it_stood() {
    use draw::{Face, face_of};
    let over = call(Stage::Over(End::Lost));
    let face = |was| face_of(&over, Size::Window, was);
    assert_eq!(face(Some(Face::Card)), Face::Card, "it only rang");
    assert_eq!(face(Some(Face::Bar)), Face::Bar);
    assert_eq!(face(Some(Face::Window)), Face::Bar);
}

/// A world with the parts that take a call's end away.
fn ending(end: End) -> App {
    let mut app = App::new();
    app.insert_resource(Time::<Real>::default())
        .insert_resource(Calls {
            call: Some(call(Stage::Over(end))),
            ..default()
        })
        .init_resource::<Placed>()
        .add_systems(Update, forget);
    app
}

fn pass(app: &mut App, secs: f32) -> bool {
    app.world_mut()
        .resource_mut::<Time<Real>>()
        .advance_by(Duration::from_secs_f32(secs));
    app.update();
    app.world().resource::<Calls>().call.is_some()
}

#[test]
fn a_goodbye_goes_soon_and_a_refusal_stays_to_be_read() {
    let mut app = ending(End::HungUp);
    assert!(pass(&mut app, 2.9));
    assert!(!pass(&mut app, 0.2));
    let mut app = ending(End::Busy);
    assert!(pass(&mut app, 8.9));
    assert!(!pass(&mut app, 0.2));
}

#[test]
fn an_end_waits_while_somebody_is_on_it() {
    let mut app = ending(End::Busy);
    app.world_mut().resource_mut::<Placed>().walking = true;
    assert!(pass(&mut app, 1.));
    for _ in 0..30 {
        assert!(pass(&mut app, 1.));
    }
    app.world_mut().resource_mut::<Placed>().walking = false;
    assert!(!pass(&mut app, 1.6));
}
