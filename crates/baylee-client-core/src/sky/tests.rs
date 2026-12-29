//! What the hours look like, and how one becomes another.

use super::*;

/// How bright a colour is to the eye, of the display's own numbers.
fn light(c: [f32; 3]) -> f32 {
    c[0] * 0.30 + c[1] * 0.59 + c[2] * 0.11
}

fn hours() -> impl Iterator<Item = (f32, Palette)> {
    (0_u16..24 * 60).map(|minute| {
        let hour = f32::from(minute) / 60.0;
        (hour, palette(phase(SkyMode::Auto, hour)))
    })
}

/// It is a background at every hour: nothing in it comes near the white of a
/// card, noon's clouds included, and nothing goes black, which is a hole and
/// not a night.
#[test]
fn every_hour_stays_behind_the_cards_and_none_is_black() {
    for (hour, sky) in hours() {
        for c in [sky.zenith, sky.middle, sky.horizon, sky.lit, sky.shade] {
            assert!(light(c) < 0.85, "{hour}: {c:?}");
            assert!(light(c) > 0.028, "{hour}: {c:?}");
        }
        assert!(
            light(sky.lit) > light(sky.shade) * 1.3,
            "{hour}: flat clouds"
        );
        assert!(light(sky.hills) < light(sky.horizon), "{hour}: hills glow");
    }
}

/// The air is lightest over the hills and deepest overhead, at every hour:
/// that order is what makes a gradient a sky.
#[test]
fn the_sky_deepens_upwards() {
    for (hour, sky) in hours() {
        assert!(light(sky.horizon) > light(sky.middle), "{hour}");
        assert!(light(sky.middle) > light(sky.zenith), "{hour}");
    }
}

/// Night is blue. So is the hour before it, and stronger.
#[test]
fn the_night_and_the_blue_hour_are_blue() {
    for hour in [20.2, 20.6, 21.0, 22.0, 0.0, 3.0, 5.6] {
        let sky = palette(phase(SkyMode::Auto, hour));
        for c in [sky.zenith, sky.middle] {
            assert!(c[2] > c[0] * 1.5 && c[2] > c[1] * 1.3, "{hour}: {c:?}");
        }
    }
    let blue = palette(phase(SkyMode::Auto, 20.4)).zenith;
    let night = palette(phase(SkyMode::Auto, 1.0)).zenith;
    assert!(blue[2] - blue[0] > (night[2] - night[0]) * 2.0);
}

/// A dusk is warm at the horizon, a dawn paler: both redder than blue, the
/// evening by more.
#[test]
fn a_dawn_is_paler_than_a_dusk() {
    let warmth = |hour: f32| {
        let c = palette(phase(SkyMode::Auto, hour)).horizon;
        c[0] - c[2]
    };
    assert!(warmth(6.5) > 0.15);
    assert!(warmth(19.5) > warmth(6.5) + 0.1);
}

/// No minute of a day is a step: the colours of one are the next one's to a
/// few steps of a byte, noon and midnight included, where the morning's
/// table hands over to the evening's.
#[test]
fn no_minute_of_the_day_is_a_step() {
    let day: Vec<_> = hours().collect();
    for i in 0..day.len() {
        let ((hour, a), (_, b)) = (day[i], day[(i + 1) % day.len()]);
        let step = |x: [f32; 3], y: [f32; 3]| {
            x.iter()
                .zip(y)
                .map(|(x, y)| (x - y).abs())
                .fold(0.0, f32::max)
        };
        let worst = [
            step(a.zenith, b.zenith),
            step(a.middle, b.middle),
            step(a.horizon, b.horizon),
            step(a.lit, b.lit),
            step(a.shade, b.shade),
            step(a.hills, b.hills),
            (a.stars - b.stars).abs(),
            (a.cover - b.cover).abs(),
            (a.sun[1] - b.sun[1]).abs(),
            (a.moon[1] - b.moon[1]).abs(),
        ]
        .into_iter()
        .fold(0.0, f32::max);
        assert!(worst < 0.03, "{hour}: a step of {worst}");
    }
}

/// The sun and the moon are never both there in force, and there is always
/// a while with neither: that is the blue hour.
#[test]
fn the_moon_waits_for_the_sun_to_be_gone() {
    let mut neither = 0;
    for (hour, sky) in hours() {
        assert!(sky.sun_strength.min(sky.moon_strength) < 0.05, "{hour}");
        neither += usize::from(sky.sun_strength < 0.2 && sky.moon_strength < 0.3);
        if sky.sun_strength < 0.01 {
            assert!(sky.sun[1] > 0.70, "{hour}: the sun goes out in mid air");
        }
    }
    assert!(neither > 20, "{neither} minutes of a day");
}

/// A change of setting runs the sun down through the twilight: the dusk is
/// on screen for a good part of it, the sky never turns back, and it is
/// there when its time is up.
#[test]
fn a_passage_goes_through_the_dusk() {
    let night = phase(SkyMode::Night, 0.0);
    let mut sky = Passage::at(phase(SkyMode::Day, 0.0));
    let (mut last, mut dusk, mut evening) = (sky.shown(), 0, 0);
    for _ in 0..360 {
        sky.toward(night, 6.0, 1.0 / 60.0);
        let now = sky.shown();
        assert!(now.sun <= last.sun + 1e-6, "the sun came back up");
        assert!((now.sun - last.sun).abs() < 0.08, "it jumped");
        dusk += usize::from(now.glow > 0.3);
        evening += usize::from(now.sun.abs() < 0.3 && now.side > 0.9);
        last = now;
    }
    assert!(dusk > 80, "{dusk} of 360 frames show a dusk");
    assert!(evening > 100, "a sky that darkens goes through an evening");
    // One frame more: 360 sixtieths of a second add up to a hair under six.
    sky.toward(night, 6.0, 1.0 / 60.0);
    assert_eq!(sky.shown(), night);
    assert!(!sky.toward(night, 6.0, 0.1), "and then nothing changes");
}

/// Back again it is a morning, whatever the clock says.
#[test]
fn a_sky_that_lightens_goes_through_a_morning() {
    let mut sky = Passage::at(phase(SkyMode::Auto, 22.0));
    let day = phase(SkyMode::Day, 0.0);
    let mut mornings = 0;
    for _ in 0..120 {
        sky.toward(day, 1.2, 1.0 / 60.0);
        let now = sky.shown();
        mornings += usize::from(now.sun.abs() < 0.3 && now.side < -0.9);
    }
    assert!(mornings > 20, "{mornings} frames");
    assert_eq!(sky.shown(), day);
}

/// Changing the mind half way turns round from where the sky is.
#[test]
fn a_passage_turns_round_where_it_is() {
    let (day, night) = (phase(SkyMode::Day, 0.0), phase(SkyMode::Night, 0.0));
    let mut sky = Passage::at(day);
    for _ in 0..180 {
        sky.toward(night, 6.0, 1.0 / 60.0);
    }
    let half = sky.shown();
    sky.toward(day, 1.2, 1.0 / 60.0);
    assert!((sky.shown().sun - half.sun).abs() < 0.02);
    for _ in 0..80 {
        sky.toward(day, 1.2, 1.0 / 60.0);
    }
    assert_eq!(sky.shown(), day);
}

/// The clock is followed without a passage, and only when it moved enough to
/// be drawn: a sky that wrote itself every frame would upload every frame.
#[test]
fn the_clock_moves_the_sky_a_few_times_a_minute_at_most() {
    let mut sky = Passage::at(phase(SkyMode::Auto, 19.0));
    let mut written = 0;
    for frame in 0_u16..3600 {
        let hour = 19.0 + f32::from(frame) / 60.0 / 3600.0;
        written += usize::from(sky.toward(phase(SkyMode::Auto, hour), 6.0, 1.0 / 60.0));
    }
    assert!((1..=8).contains(&written), "{written} writes in a minute");
}

/// With no time to take, the sky is there at once.
#[test]
fn a_passage_of_no_length_is_a_switch() {
    let mut sky = Passage::at(phase(SkyMode::Day, 0.0));
    let night = phase(SkyMode::Night, 0.0);
    assert!(sky.toward(night, 0.0, 0.0));
    assert_eq!(sky.shown(), night);
}

/// A morning has mist and an evening is lit from below, never the other way
/// round, and neither is there at noon or at night.
#[test]
fn mist_is_for_mornings_and_light_from_below_for_evenings() {
    for (hour, sky) in hours() {
        if hour > 12.0 {
            assert!(sky.mist < 0.01, "{hour}: mist {}", sky.mist);
        } else {
            assert!(sky.from_below < 0.01, "{hour}: {}", sky.from_below);
        }
    }
    let at = |hour| palette(phase(SkyMode::Auto, hour));
    assert!(at(6.6).mist > 0.6 && at(19.2).from_below > 0.4);
    for hour in [0.0, 12.0] {
        assert!(at(hour).mist + at(hour).from_below < 0.01);
    }
}
