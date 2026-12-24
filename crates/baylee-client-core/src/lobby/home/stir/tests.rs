use super::*;

/// The most frames a second a screen of ours has.
const FRAME: f32 = 1.0 / 240.0;

fn on(x: f32) -> Touch {
    Touch {
        pointed: Some((x, 0.0)),
        ..Touch::NONE
    }
}

fn run(stir: &mut Stir, touch: &Touch, seconds: f32) {
    let mut left = seconds;
    while left > 1e-6 {
        stir.pass(touch, false, FRAME.min(left));
        left -= FRAME;
    }
}

/// The furthest any corner of any layer lies from its place, in the master's
/// pixels.
fn away(stir: &Stir) -> f32 {
    corners(stir)
        .into_iter()
        .map(|(rest, now)| (rest.0 - now.0).hypot(rest.1 - now.1))
        .fold(0.0, f32::max)
}

/// Every layer's corners, at rest and where they are.
fn corners(stir: &Stir) -> Vec<((f32, f32), (f32, f32))> {
    Layer::ALL
        .into_iter()
        .flat_map(|layer| {
            let (x, y, w, h) = layer.area();
            let pose = stir.look(layer).pose;
            [(x, y), (x + w, y), (x, y + h), (x + w, y + h)]
                .map(|corner| (corner, pose.point(corner)))
        })
        .collect()
}

/// The layers are the ones the shapes were made from.
#[test]
fn the_layers_are_the_ones_in_the_atlas() {
    let plan: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../../../art/baylee/lobby/table/layers.json"
    ))
    .unwrap();
    let numbers = |v: &serde_json::Value| -> Vec<f64> {
        v.as_array()
            .unwrap()
            .iter()
            .map(|n| n.as_f64().unwrap())
            .collect()
    };
    let same = |a: Vec<f64>, b: &[f32], what: &str| {
        let b: Vec<f64> = b.iter().copied().map(f64::from).collect();
        assert_eq!(a, b, "{what}");
    };
    same(numbers(&plan["atlas"]), &[ATLAS.0, ATLAS.1], "the atlas");
    same(vec![plan["room"].as_f64().unwrap()], &[ROOM], "the room");
    let strip = numbers(&plan["strip"]);
    let ours = super::super::STRIP;
    same(strip, &[0.0, ours.0, MASTER.0, ours.1], "the strip");
    for layer in Layer::ALL {
        let theirs = plan["layers"]
            .as_array()
            .unwrap()
            .iter()
            .find(|l| l["name"] == layer.name())
            .unwrap_or_else(|| panic!("{}", layer.name()));
        let area = layer.area();
        let ours = [area.0, area.1, area.2, area.3];
        same(numbers(&theirs["px"]), &ours, layer.name());
        let (across, down) = layer.in_the_atlas();
        same(numbers(&theirs["atlas"]), &[across, down], layer.name());
    }
}

/// Attention comes in a tenth of a second with a trace of overshoot, goes
/// without one, and a release rebounds once.
#[test]
fn the_springs_feel_as_they_were_drawn() {
    let mut stir = Stir::default();
    run(&mut stir, &on(0.0), 0.11);
    assert!(stir.attention() > 0.85, "{}", stir.attention());
    let mut most: f32 = 0.0;
    for _ in 0..240 {
        stir.pass(&on(0.0), false, FRAME);
        most = most.max(stir.attention());
    }
    assert!((1.0..1.03).contains(&most), "overshoot {most}");

    let mut held = on(0.0);
    held.down = true;
    run(&mut stir, &held, 0.1);
    assert!(stir.press.now() > 0.95);
    let mut least: f32 = 1.0;
    for _ in 0..72 {
        stir.pass(&on(0.0), false, FRAME);
        least = least.min(stir.press.now());
    }
    assert!((-0.3..-0.1).contains(&least), "the rebound {least}");
    assert!(stir.press.now().abs() < 0.08, "calm after 0.3 s");

    run(&mut stir, &Touch::NONE, 0.35);
    assert!(stir.attention() < 0.02);
    run(&mut stir, &Touch::NONE, 3.0);
    assert!(stir.at_rest());
    assert!(away(&stir) < 1e-3);
    for layer in Layer::ALL {
        assert!(stir.look(layer).over.abs() < f32::EPSILON, "{layer:?}");
    }
}

/// A slow machine sees the same movement as a fast one.
#[test]
fn a_long_frame_ends_where_two_short_ones_do() {
    let mut touch = on(0.6);
    for held in [false, true] {
        touch.down = held;
        let (mut slow, mut fast) = (Stir::default(), Stir::default());
        for _ in 0..12 {
            slow.pass(&touch, false, 1.0 / 30.0);
            fast.pass(&touch, false, 1.0 / 60.0);
            fast.pass(&touch, false, 1.0 / 60.0);
            assert!((slow.attention() - fast.attention()).abs() < 1e-3);
            assert!((slow.press.now() - fast.press.now()).abs() < 1e-3);
        }
    }
}

/// The pointer hurries on and off, presses, drags away and comes back: no
/// layer goes further in one frame than a hand could follow, and what a
/// frame changes never leaps from what the last one changed.
#[test]
fn nothing_jumps_whatever_the_pointer_does() {
    let mut stir = Stir::default();
    let mut down = on(-0.8);
    down.down = true;
    let off = Touch::NONE;
    let steps = [
        (on(-1.0), 0.06),
        (off, 0.03),
        (on(1.0), 0.02),
        (off, 0.09),
        (on(0.3), 0.2),
        (down, 0.02),
        (on(-0.8), 0.05),
        (down, 0.2),
        (off, 0.01),
        (down, 0.04),
        (off, 0.3),
        (on(0.9), 0.4),
        (off, 0.8),
    ];
    let mut was = corners(&stir);
    let mut moved = vec![(0.0_f32, 0.0_f32); was.len()];
    for (touch, seconds) in steps {
        let mut left: f32 = seconds;
        while left > 1e-6 {
            stir.pass(&touch, false, FRAME);
            left -= FRAME;
            let now = corners(&stir);
            for ((a, b), moved) in was.iter().zip(&now).zip(&mut moved) {
                let step = (b.1.0 - a.1.0, b.1.1 - a.1.1);
                let far = step.0.hypot(step.1);
                assert!(far < 3.0, "a corner went {far} in one frame");
                let leap = (step.0 - moved.0).hypot(step.1 - moved.1);
                assert!(leap < 1.6, "a corner's speed leapt by {leap}");
                *moved = step;
            }
            was = now;
        }
    }
    // Every layer that has moved at all has taken the painting's place.
    run(&mut stir, &off, 0.1);
    for layer in Layer::ALL {
        let look = stir.look(layer);
        let (x, y, ..) = layer.area();
        let (nx, ny) = look.pose.point((x, y));
        assert!((nx - x).hypot(ny - y) < 0.7 || look.over > 0.5, "{layer:?}");
    }
}

/// A tap that is over within a frame is seen all the same.
#[test]
fn a_quick_tap_goes_down() {
    let mut stir = Stir::default();
    run(&mut stir, &on(0.0), 0.3);
    let mut held = on(0.0);
    held.down = true;
    stir.pass(&held, false, 1.0 / 60.0);
    let mut most: f32 = 0.0;
    for _ in 0..12 {
        stir.pass(&on(0.0), false, 1.0 / 60.0);
        most = most.max(stir.press.now());
    }
    assert!(most > 0.9, "it went down by {most}");
}

/// The keys lift a thing less and draw a line round it; with the pointer on
/// another one the line is all that is left.
#[test]
fn the_keys_stand_back_for_the_pointer() {
    let mut stir = Stir::default();
    let mut keyed = Touch::NONE;
    keyed.keyed = true;
    run(&mut stir, &keyed, 1.0);
    let look = stir.look(Layer::Shield);
    assert!((stir.light() - KEYS).abs() < 0.01);
    assert!((look.outline - 1.0).abs() < 1e-3);
    assert!((-10.0..-9.5).contains(&look.pose.shift.1), "{look:?}");
    assert!(look.runs.1.abs() < 1e-3 && look.stands.1.abs() < 1e-3);
    assert!(stir.wants_its_slip());
    keyed.elsewhere = true;
    run(&mut stir, &keyed, 1.0);
    assert!(stir.light() < 0.01 && !stir.wants_its_slip());
    let look = stir.look(Layer::Shield);
    assert!((look.outline - 1.0).abs() < 1e-3 && look.pose.shift.1.abs() < 0.01);
}

/// What cannot be entered greys and stays where it is; a press shakes it a
/// little, and it comes to rest.
#[test]
fn a_barred_thing_refuses_without_rising() {
    use super::super::Why;
    let mut stir = Stir::default();
    let barred = Touch {
        answers: false,
        stand: Stand::Barred(Why::SignIn),
        ..on(0.5)
    };
    run(&mut stir, &barred, 0.5);
    let look = stir.look(Layer::Shield);
    assert!(away(&stir) < 0.01, "it rose");
    assert!(look.grey > 0.5 && look.dark < 1e-3);
    assert!((stir.light() - 0.25).abs() < 0.01);
    stir.refuse();
    let mut far: (f32, f32) = (0.0, 0.0);
    for _ in 0..48 {
        stir.pass(&barred, false, FRAME);
        let x = stir.look(Layer::Shield).pose.shift.0;
        far = (far.0.min(x), far.1.max(x));
    }
    assert!(far.0 < -1.0 && far.1 > 1.0, "to both sides: {far:?}");
    assert!(away(&stir) < 0.01);
}

/// The cards leave for the page they open and are back when it closes.
#[test]
fn the_cards_come_along_to_the_page() {
    let mut stir = Stir::default();
    run(&mut stir, &on(0.0), 0.3);
    stir.leave(true);
    run(&mut stir, &Touch::NONE, 0.2);
    let gone = stir.look(Layer::Cards);
    assert!(gone.there < 0.01 && gone.pose.shift.1 < -30.0, "{gone:?}");
    assert!((stir.look(Layer::Box).there - 1.0).abs() < f32::EPSILON);
    stir.leave(false);
    run(&mut stir, &Touch::NONE, 1.0);
    let back = stir.look(Layer::Cards);
    assert!(back.over.abs() < 1e-3 && (back.there - 1.0).abs() < 1e-3);
}

/// An hourglass let go swings past its foot and comes to rest.
#[test]
fn the_hourglass_swings_out() {
    let mut stir = Stir::default();
    run(&mut stir, &on(1.0), 1.0);
    assert!((stir.swing.now() - 2.5).abs() < 0.05);
    let (mut turns, mut was) = (0, stir.swing.now());
    for _ in 0..1200 {
        stir.pass(&Touch::NONE, false, FRAME);
        let now = stir.swing.now();
        if now * was < 0.0 {
            turns += 1;
        }
        was = now;
    }
    assert!(
        (3..=16).contains(&turns),
        "{turns} times through its middle"
    );
    assert!(stir.at_rest());
}

/// With reduced motion only light fades, and a press is a pixel down.
#[test]
fn reduced_motion_only_fades() {
    let mut stir = Stir::default();
    let mut touch = on(0.7);
    stir.pass(&touch, true, 1.0 / 60.0);
    assert!((0.05..0.5).contains(&stir.attention()), "it fades in");
    for _ in 0..12 {
        stir.pass(&touch, true, 1.0 / 60.0);
        assert!(away(&stir) < 1e-3, "it moved");
    }
    assert!((stir.light() - 1.0).abs() < f32::EPSILON);
    let look = stir.look(Layer::Map);
    assert!(look.runs.1 + look.stands.1 + look.dark + look.ripple.1 + look.fresh < 1e-6);
    touch.down = true;
    stir.pass(&touch, true, 1.0 / 60.0);
    assert!((1.0..2.0).contains(&away(&stir)));
    assert!(stir.spread() < 0.87);
}

/// A thing the pointer rests on, and one nothing touches, look the same a
/// second later: the home's shaders are told nothing new, and no material is
/// written for a table that lies still (`table::draw`, `face::draw`).
#[test]
fn a_thing_at_rest_is_told_nothing_new() {
    let fresh = Touch {
        fresh: true,
        quiet: true,
        ..Touch::NONE
    };
    for (touch, what) in [
        (on(0.3), "pointed"),
        (Touch::NONE, "alone"),
        (fresh, "news"),
    ] {
        let mut stir = Stir::default();
        run(&mut stir, &touch, 8.0);
        let before = Layer::ALL.map(|layer| stir.look(layer));
        run(&mut stir, &touch, 1.0);
        let after = Layer::ALL.map(|layer| stir.look(layer));
        assert_eq!(before, after, "{what}");
    }
}
