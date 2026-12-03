//! The guard against a chattering mouse (report 01a2389b).

use super::*;
use bevy::camera::{ManualTextureViewHandle, NormalizedRenderTarget};
use bevy::ecs::message::MessageUpdateSystems;
use bevy::time::TimeUpdateStrategy;

fn at(x: f32, y: f32) -> Location {
    Location {
        target: NormalizedRenderTarget::TextureView(ManualTextureViewHandle(1)),
        position: Vec2::new(x, y),
    }
}

fn mouse(action: PointerAction, x: f32) -> PointerInput {
    PointerInput::new(PointerId::Mouse, at(x, 10.0), action)
}

const PRESS: PointerAction = PointerAction::Press(PointerButton::Primary);
const RELEASE: PointerAction = PointerAction::Release(PointerButton::Primary);

const fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

/// A frame at 240 frames a second, short enough to leave the clocks alone.
const FRAME: Duration = Duration::from_millis(4);

fn verdict(admit: Admit) -> &'static str {
    match admit {
        Admit::Keep => "keep",
        Admit::Drop => "drop",
        Admit::PressFirst(_) => "press first",
    }
}

/// The report's click: the switch comes back down 3 ms after it came up, at
/// the same place. That press and its release are one click's echo.
#[test]
fn a_press_right_after_a_release_at_the_same_place_is_swallowed_with_its_release() {
    let mut guard = Debounce::default();
    assert_eq!(
        verdict(guard.admit(&mouse(PRESS, 10.0), ms(1000), FRAME)),
        "keep"
    );
    assert_eq!(
        verdict(guard.admit(&mouse(RELEASE, 10.0), ms(1080), FRAME)),
        "keep"
    );
    assert_eq!(
        verdict(guard.admit(&mouse(PRESS, 10.0), ms(1083), FRAME)),
        "drop"
    );
    assert_eq!(
        verdict(guard.admit(&mouse(RELEASE, 10.0), ms(1085), FRAME)),
        "drop"
    );
    // And a switch that bounces again is measured from the latest release.
    assert_eq!(
        verdict(guard.admit(&mouse(PRESS, 11.0), ms(1090), FRAME)),
        "drop"
    );
    assert_eq!(
        verdict(guard.admit(&mouse(RELEASE, 11.0), ms(1091), FRAME)),
        "drop"
    );
    // The hand's next click is a click.
    assert_eq!(
        verdict(guard.admit(&mouse(PRESS, 11.0), ms(1300), FRAME)),
        "keep"
    );
    assert_eq!(
        verdict(guard.admit(&mouse(RELEASE, 11.0), ms(1380), FRAME)),
        "keep"
    );
}

/// Two clicks a hand makes are two clicks: one later than the switch can
/// bounce, one somewhere else, one with another button, one on a touch
/// screen.
#[test]
fn what_a_hand_does_is_kept() {
    let mut guard = Debounce::default();
    guard.admit(&mouse(PRESS, 10.0), ms(0), FRAME);
    guard.admit(&mouse(RELEASE, 10.0), ms(70), FRAME);
    assert_eq!(
        verdict(guard.admit(
            &mouse(PRESS, 10.0),
            ms(70) + CHATTER.saturating_sub(FRAME),
            FRAME
        )),
        "keep",
        "a second click at the window's edge"
    );
    guard.admit(&mouse(RELEASE, 10.0), ms(200), FRAME);
    assert_eq!(
        verdict(guard.admit(&mouse(PRESS, 10.0 + SAME_PLACE + 1.0), ms(205), FRAME)),
        "keep",
        "a quick click on the next button over"
    );
    guard.admit(&mouse(RELEASE, 15.0), ms(260), FRAME);
    let right = PointerAction::Press(PointerButton::Secondary);
    assert_eq!(
        verdict(guard.admit(&mouse(right, 15.0), ms(262), FRAME)),
        "keep"
    );
    let touch = |action| PointerInput::new(PointerId::Touch(1), at(15.0, 10.0), action);
    assert_eq!(
        verdict(guard.admit(&touch(RELEASE), ms(300), FRAME)),
        "keep"
    );
    assert_eq!(verdict(guard.admit(&touch(PRESS), ms(301), FRAME)), "keep");
}

/// A press the client writes itself (dev-control) was meant, however soon.
#[test]
fn a_trusted_press_is_kept() {
    let mut guard = Debounce::default();
    guard.admit(&mouse(PRESS, 10.0), ms(0), FRAME);
    guard.admit(&mouse(RELEASE, 10.0), ms(8), FRAME);
    guard.trust(PointerButton::Primary);
    assert_eq!(
        verdict(guard.admit(&mouse(PRESS, 10.0), ms(16), FRAME)),
        "keep"
    );
    assert_eq!(
        verdict(guard.admit(&mouse(RELEASE, 10.0), ms(24), FRAME)),
        "keep"
    );
    assert_eq!(
        verdict(guard.admit(&mouse(PRESS, 10.0), ms(32), FRAME)),
        "drop",
        "trust is for one press"
    );
}

/// The clock is the frame's, not the input's: a release read in a frame
/// may have come anywhere in it. A press is swallowed only when it was close
/// behind its release however early the release came, so a long frame keeps
/// what it cannot tell apart, and only a bounce is ever lost.
#[test]
fn a_frame_too_long_to_tell_keeps_the_press() {
    let at_60 = Duration::from_micros(16_667);
    let mut guard = Debounce::default();
    // At 60 frames a second a bounce read in the release's own frame or in
    // the next one is caught: at most 16.7 and 33.3 ms apart.
    guard.admit(&mouse(PRESS, 10.0), ms(0), at_60);
    guard.admit(&mouse(RELEASE, 10.0), ms(100), at_60);
    assert_eq!(
        verdict(guard.admit(&mouse(PRESS, 10.0), ms(100), at_60)),
        "drop"
    );
    guard.admit(&mouse(RELEASE, 10.0), ms(100), at_60);
    let next = ms(100) + at_60;
    assert_eq!(
        verdict(guard.admit(&mouse(PRESS, 10.0), next, at_60)),
        "drop"
    );
    guard.admit(&mouse(RELEASE, 10.0), next, at_60);
    // Two frames on, the gap may be 50 ms: a hand's, kept.
    let later = next + at_60 + at_60;
    assert_eq!(
        verdict(guard.admit(&mouse(PRESS, 10.0), later, at_60)),
        "keep"
    );
    guard.admit(&mouse(RELEASE, 10.0), later + ms(80), at_60);
    // A hitch: the release and the next press arrive in one frame of 120 ms,
    // which may hold two clicks 100 ms apart. Kept.
    let hitch = ms(120);
    let slow = later + ms(400);
    guard.admit(&mouse(PRESS, 10.0), slow, at_60);
    guard.admit(&mouse(RELEASE, 10.0), slow + hitch, hitch);
    assert_eq!(
        verdict(guard.admit(&mouse(PRESS, 10.0), slow + hitch, hitch)),
        "keep"
    );
}

/// A bounce at the start of a drag: the first click stands, the held press
/// is swallowed, and moving away with the button down gives it back where it
/// went down, so the drag still begins.
#[test]
fn a_swallowed_press_that_drags_is_given_back() {
    let mut guard = Debounce::default();
    guard.admit(&mouse(PRESS, 10.0), ms(0), FRAME);
    guard.admit(&mouse(RELEASE, 10.0), ms(3), FRAME);
    assert_eq!(
        verdict(guard.admit(&mouse(PRESS, 10.0), ms(5), FRAME)),
        "drop"
    );
    let small = mouse(PointerAction::Move { delta: Vec2::X }, 10.0 + DRAG);
    assert_eq!(
        verdict(guard.admit(&small, ms(20), FRAME)),
        "keep",
        "a tremble"
    );
    let far = mouse(PointerAction::Move { delta: Vec2::X }, 11.0 + DRAG);
    let Admit::PressFirst(press) = guard.admit(&far, ms(40), FRAME) else {
        panic!("the drag lost its press");
    };
    assert!(matches!(
        press.action,
        PointerAction::Press(PointerButton::Primary)
    ));
    assert_eq!(press.location, at(10.0, 10.0), "where the button went down");
    assert_eq!(
        verdict(guard.admit(&mouse(RELEASE, 60.0), ms(600), FRAME)),
        "keep",
        "and the drop is the drag's"
    );
}

/// The inputs the reader saw, in order.
#[derive(Resource, Default)]
struct Seen(Vec<(PointerAction, f32)>);

/// What the backend writes on the coming frame.
#[derive(Resource, Default)]
struct Script(Vec<PointerInput>);

fn backend(mut script: ResMut<Script>, mut out: MessageWriter<PointerInput>) {
    for input in script.0.drain(..) {
        out.write(input);
    }
}

fn reader(mut inputs: MessageReader<PointerInput>, mut seen: ResMut<Seen>) {
    for input in inputs.read() {
        seen.0.push((input.action, input.location.position.x));
    }
}

/// The schedule as it runs: the backend writes in `PickingSystems::Input`,
/// the guard filters in `PostInput`, and a reader in `PreUpdate` sees each
/// surviving input once — the frame the guard rewrites its buffers in
/// included, which is the frame that would otherwise hand the reader last
/// frame's click a second time.
#[test]
fn the_reader_sees_one_click_and_nothing_twice() {
    let mut app = App::new();
    app.add_plugins(bevy::time::TimePlugin)
        .add_message::<PointerInput>()
        .init_resource::<Seen>()
        .init_resource::<Script>()
        .configure_sets(
            First,
            (PickingSystems::Input, PickingSystems::PostInput)
                .chain()
                .after(MessageUpdateSystems),
        )
        .add_systems(First, backend.in_set(PickingSystems::Input))
        .add_systems(PreUpdate, reader);
    install(&mut app);
    install(&mut app);
    app.insert_resource(TimeUpdateStrategy::ManualDuration(ms(4)));
    let frame = |app: &mut App, inputs: Vec<PointerInput>| {
        app.world_mut().resource_mut::<Script>().0 = inputs;
        app.update();
    };
    let step = |delta: f32| PointerAction::Move {
        delta: Vec2::new(delta, 0.0),
    };
    frame(&mut app, vec![mouse(step(1.0), 10.0), mouse(PRESS, 10.0)]);
    frame(&mut app, vec![mouse(RELEASE, 10.0)]);
    // The bounce lands in one frame with a move on either side of it.
    frame(
        &mut app,
        vec![
            mouse(step(0.5), 10.5),
            mouse(PRESS, 10.5),
            mouse(RELEASE, 10.5),
            mouse(step(0.5), 11.0),
        ],
    );
    frame(&mut app, vec![]);
    let seen: Vec<_> = app.world().resource::<Seen>().0.clone();
    let names: Vec<_> = seen
        .iter()
        .map(|(action, x)| match action {
            PointerAction::Press(_) => format!("press {x}"),
            PointerAction::Release(_) => format!("release {x}"),
            PointerAction::Move { .. } => format!("move {x}"),
            _ => "other".into(),
        })
        .collect();
    assert_eq!(
        names,
        ["move 10", "press 10", "release 10", "move 10.5", "move 11"]
    );
}
