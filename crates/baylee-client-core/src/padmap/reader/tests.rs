use super::*;

const FRAME: f64 = 1.0 / 60.0;

struct Run {
    reader: Reader,
    at: f64,
}

impl Run {
    /// A controller that has been there for a frame, at rest.
    fn new() -> Self {
        let mut run = Self {
            reader: Reader::default(),
            at: 100.0,
        };
        run.frame(Snapshot::default());
        run
    }

    /// One that a button was pressed on before, so that its sticks count.
    fn known() -> Self {
        let mut run = Self::new();
        run.frame(down(&[PadButton::South]));
        run.frame(Snapshot::default());
        run
    }

    fn frame(&mut self, pad: Snapshot) -> Heard {
        self.at += FRAME;
        self.reader.step(pad, self.at)
    }

    fn hold(&mut self, pad: Snapshot, seconds: f64) -> Vec<Heard> {
        let until = self.at + seconds;
        let mut heard = Vec::new();
        while self.at < until {
            heard.push(self.frame(pad));
        }
        heard
    }
}

fn down(buttons: &[PadButton]) -> Snapshot {
    Snapshot {
        held: buttons
            .iter()
            .fold(Buttons::default(), |held, b| held.with(*b)),
        ..Snapshot::default()
    }
}

fn stick(x: f32, y: f32) -> Snapshot {
    Snapshot {
        left: (x, y),
        ..Snapshot::default()
    }
}

/// A button speaks once for each press, however long it is held.
#[test]
fn a_press_is_one_press() {
    let mut run = Run::new();
    let heard = run.hold(down(&[PadButton::South]), 1.0);
    let pressed = heard
        .iter()
        .filter(|h| h.pressed.has(PadButton::South))
        .count();
    assert_eq!(pressed, 1);
    assert!(heard[0].used && !heard[1].used);
    run.frame(Snapshot::default());
    assert!(
        run.frame(down(&[PadButton::South]))
            .pressed
            .has(PadButton::South)
    );
}

/// What is held as the controller appears, or as the window comes back to the
/// front, is no press, and neither is a stick that lies on its side.
#[test]
fn what_was_held_before_is_no_press() {
    let mut run = Run {
        reader: Reader::default(),
        at: 0.0,
    };
    let lying = Snapshot {
        left: (0.0, 0.9),
        ..down(&[PadButton::North, PadButton::TriggerRight])
    };
    for heard in run.hold(lying, 3.0) {
        assert!(heard.pressed.is_empty() && !heard.used);
        assert_eq!((heard.way, heard.skipped), (None, None));
    }
    run.frame(Snapshot::default());
    let heard = run.frame(lying);
    assert!(heard.pressed.has(PadButton::North) && heard.way == Some(Way::Up));
    run.reader.forget();
    assert_eq!(run.frame(lying).way, None);
}

/// A direction steps at once, waits, and then runs.
#[test]
fn a_held_direction_repeats() {
    for pad in [down(&[PadButton::Down]), stick(0.1, -0.8)] {
        let mut run = Run::known();
        assert_eq!(run.frame(pad).way, Some(Way::Down));
        let steps = |heard: Vec<Heard>| heard.iter().filter(|h| h.way.is_some()).count();
        assert_eq!(steps(run.hold(pad, REPEATS_AFTER - 2.0 * FRAME)), 0);
        let running = steps(run.hold(pad, 1.0));
        assert!((8..=10).contains(&running), "{running}");
        assert_eq!(run.frame(Snapshot::default()).way, None);
        assert_eq!(run.frame(pad).way, Some(Way::Down));
    }
}

/// A stick speaks past half way, holds until it is nearly back, and does not
/// turn at the diagonal.
#[test]
fn a_stick_is_steady() {
    assert_eq!(pushed((0.45, 0.0), None), None);
    assert_eq!(pushed((0.55, 0.2), None), Some(Way::Right));
    assert_eq!(pushed((0.40, 0.0), Some(Way::Right)), Some(Way::Right));
    assert_eq!(pushed((0.30, 0.0), Some(Way::Right)), None);
    assert_eq!(pushed((0.60, 0.70), Some(Way::Right)), Some(Way::Right));
    assert_eq!(pushed((0.40, 0.80), Some(Way::Right)), Some(Way::Up));
    assert_eq!(pushed((-0.80, -0.70), Some(Way::Down)), Some(Way::Down));
    assert_eq!(pushed((-0.90, -0.40), Some(Way::Down)), Some(Way::Left));
}

/// A resting finger on the trigger skips nothing. Let go of after a while it
/// takes the phase, and held on the turn, while the ring fills all the way.
#[test]
fn the_skip_is_a_hold() {
    let pad = down(&[PadButton::TriggerRight]);
    let mut run = Run::new();
    let short = run.hold(pad, SKIPS_PHASE - 0.05);
    assert!(short.iter().all(|h| h.skipped.is_none()));
    assert!(short.iter().all(|h| h.filling.is_some_and(|f| f < 1.0)));
    assert_eq!(run.frame(Snapshot::default()).filling, None);
    let phase = run.hold(pad, SKIPS_PHASE + 0.1);
    assert!(
        phase.iter().all(|h| h.skipped.is_none()),
        "it is still held"
    );
    let let_go = run.frame(Snapshot::default());
    assert_eq!(
        (let_go.skipped, let_go.filling),
        (Some(Skipped::Phase), None)
    );
    let long = run.hold(pad, SKIPS_TURN + 0.5);
    let stages: Vec<Skipped> = long.iter().filter_map(|h| h.skipped).collect();
    assert_eq!(stages, [Skipped::Turn], "a turn is no phase before it");
    assert_eq!(run.frame(Snapshot::default()).skipped, None);
    let mut last = 0.0;
    for filled in long.iter().filter_map(|h| h.filling) {
        assert!(filled >= last);
        last = filled;
    }
}

/// What the skip was held for is over: it says nothing more until it was let go
/// of and pressed anew.
#[test]
fn a_dropped_skip_starts_afresh() {
    let pad = down(&[PadButton::TriggerRight]);
    let mut run = Run::new();
    run.hold(pad, SKIPS_PHASE + 0.1);
    run.reader.drop_the_skip();
    let after = run.hold(pad, SKIPS_TURN + 0.1);
    assert!(
        after
            .iter()
            .all(|h| h.skipped.is_none() && h.filling.is_none())
    );
    assert_eq!(run.frame(Snapshot::default()).skipped, None);
    run.hold(pad, SKIPS_PHASE + 0.1);
    assert_eq!(run.frame(Snapshot::default()).skipped, Some(Skipped::Phase));
}

/// A stick that moves is no hand: until a button was pressed it says nothing at
/// all, and it never is a sign that the controller was used.
#[test]
fn a_stick_alone_is_no_sign_of_use() {
    let mut run = Run::new();
    let noise = run.hold(stick(1.0, 0.0), 1.0);
    assert!(noise.iter().all(|h| h.way.is_none() && !h.used));
    assert!(!run.reader.in_hand());
    run.frame(Snapshot::default());
    assert!(run.frame(down(&[PadButton::South])).used);
    run.frame(Snapshot::default());
    let heard = run.frame(stick(1.0, 0.0));
    assert_eq!((heard.way, heard.used), (Some(Way::Right), false));
    assert!(run.reader.in_hand(), "held over");
    run.frame(stick(0.1, 0.0));
    assert!(!run.reader.in_hand(), "a worn one at rest");
}

/// A stick that is held takes the controller up, which is said once; a twitch
/// does not, nor a stick that was out from the start.
#[test]
fn a_stick_that_is_held_takes_the_controller_up() {
    let times = |heard: &[Heard]| heard.iter().filter(|h| h.taken_up).count();
    let mut run = Run::new();
    assert_eq!(times(&run.hold(stick(0.0, 1.0), 2.0)), 0, "worn");
    run.frame(Snapshot::default());
    for _ in 0..20 {
        assert_eq!(times(&run.hold(stick(0.0, 1.0), 0.15)), 0);
        run.frame(Snapshot::default());
    }
    let held = run.hold(stick(0.0, 1.0), 2.0);
    assert_eq!(times(&held), 1);
    assert!(held.iter().all(|h| !h.used));
    assert!(held.iter().any(|h| h.way == Some(Way::Up)), "it steers now");
    assert!(run.frame(down(&[PadButton::South])).taken_up);
}

/// The right stick reads and never walks.
#[test]
fn the_right_stick_reads() {
    let mut run = Run::known();
    let heard = run.frame(Snapshot {
        right: (0.0, -1.0),
        ..Snapshot::default()
    });
    assert_eq!((heard.way, heard.read), (None, Some(Way::Down)));
}
