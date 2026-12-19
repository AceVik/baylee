use super::*;

#[test]
fn each_finish_gets_each_mark_once_per_cycle() {
    for side in 0..2 {
        let mut counts = [0; 8];
        for variant in 0..8 {
            counts[Roll::demo(variant).faces[side] as usize] += 1;
        }
        assert_eq!(counts, [1; 8]);
    }
}

#[test]
fn play_each_contact_once_on_its_first_frame() {
    for rate in [24., 60., 144.] {
        for speed in [0.5, 1., 2.] {
            for variant in 0..8 {
                let mut roll = Roll::demo(variant);
                let mut counts = [[0; 5]; 2];
                let dt = speed / rate;
                while roll.seconds < motion::DURATION + 0.1 {
                    let before = roll.seconds;
                    roll.step(dt, false, |side, step| {
                        let time = motion::impacts(side, variant)[step];
                        assert!(before < time && before + dt >= time);
                        counts[side][step] += 1;
                    });
                }
                assert_eq!(counts, [[1; 5]; 2]);
            }
        }
    }
}

#[test]
fn no_delayed_burst_on_resume_or_with_motion_disabled() {
    let mut skipped = Roll::demo(1);
    skipped.step(3., false, |_, _| panic!("stale impact"));
    assert!(!skipped.rolling());
    let mut reduced = Roll::demo(1);
    let mut taps = Vec::new();
    for _ in 0..120 {
        reduced.step(1. / 60., true, |side, step| taps.push((side, step)));
        assert!(!reduced.rolling());
    }
    assert_eq!(taps, [(0, 4)]);
}
