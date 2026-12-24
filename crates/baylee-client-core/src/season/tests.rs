use super::greeting::Greeting;
use super::show::{APART, Programme, SHELLS, Shape, Show, TINTS};
use super::*;
use crate::lobby::home::{Area, Fit, View};

fn wall(text: &str) -> Civil {
    read(text).unwrap_or_else(|| panic!("no time: {text}"))
}

fn at(text: &str) -> Season {
    Season::at(wall(text))
}

/// Every boundary, a second before it, on it and a second after.
#[test]
fn each_look_begins_at_its_midnight() {
    for (moment, look, before) in [
        ("2026-11-30T23:59:59", Look::Plain, Look::NewYear),
        ("2026-12-01T00:00:00", Look::Christmas, Look::Plain),
        ("2026-12-01T00:00:01", Look::Christmas, Look::Plain),
        ("2026-12-31T23:59:59.999", Look::Christmas, Look::Plain),
        ("2027-01-01T00:00:00", Look::NewYear, Look::Christmas),
        ("2027-01-01T00:00:01", Look::NewYear, Look::Christmas),
        ("2027-01-06T23:59:59", Look::NewYear, Look::Christmas),
        ("2027-01-07T00:00:00", Look::Plain, Look::NewYear),
        ("2027-07-15T12:00:00", Look::Plain, Look::NewYear),
        // A leap year has no other holidays.
        ("2028-02-29T12:00:00", Look::Plain, Look::NewYear),
        ("2028-12-01T00:00:00", Look::Christmas, Look::Plain),
        ("2029-01-01T00:00:00", Look::NewYear, Look::Christmas),
    ] {
        let season = at(moment);
        assert_eq!((season.look, season.before), (look, before), "{moment}");
    }
}

#[test]
fn a_season_says_how_long_it_has_stood_and_what_comes() {
    let eve = at("2026-12-31T23:59:50");
    assert_eq!(eve.next, (10.0, Look::NewYear));
    assert_eq!(eve.year, 2027);
    let day = at("2027-01-01T00:00:04");
    assert!((day.since - 4.0).abs() < 1e-6);
    assert!((day.turned() - 0.5).abs() < 1e-6);
    assert_eq!(day.year, 2027);
    assert_eq!(day.next, (6.0 * 86_400.0 - 4.0, Look::Plain));
    // From one leap day over the next: the days are counted by the calendar.
    let leap = at("2028-02-28T00:00:00").day;
    assert_eq!(at("2028-03-01T00:00:00").day - leap, 2);
    let short = at("2027-02-28T00:00:00").day;
    assert_eq!(at("2027-03-01T00:00:00").day - short, 1);
    assert!((at("2026-12-01T00:00:08").turned() - 1.0).abs() < 1e-6);
}

/// The same instant is another moment in another place: midnight comes to
/// Kiritimati a day before it comes to Honolulu.
#[test]
fn the_wall_decides_and_not_the_instant() {
    let instant = wall("2026-12-31T10:00:00").assume_utc().unix_timestamp() * 1000;
    let look = |hours: i32| Season::at(civil(instant, hours * 3600).unwrap()).look;
    assert_eq!(look(14), Look::NewYear);
    assert_eq!(look(0), Look::Christmas);
    assert_eq!(look(-10), Look::Christmas);
    let there = civil(instant, 5 * 3600 + 45 * 60).unwrap();
    assert_eq!(there, wall("2026-12-31T15:45:00"));
    assert_eq!(civil(-1, 0), Some(wall("1969-12-31T23:59:59.999")));
    assert_eq!(civil(i64::MAX, 0), None);
    assert_eq!(civil(0, i32::MAX), None);
}

#[test]
fn a_time_is_read_as_it_is_written() {
    assert_eq!(
        wall("2026-12-31T23:59:50"),
        wall(" 2026-12-31 23:59:50.000 ")
    );
    assert_eq!(wall("2026-12-31T23:59"), wall("2026-12-31T23:59:00"));
    assert_eq!(wall("2026-12-31T23:59:50.25").millisecond(), 250);
    for wrong in [
        "",
        "2026-12-31",
        "2026-13-01T00:00:00",
        "2027-02-29T00:00:00",
        "2026-12-31T24:00:00",
        "2026-12-31T23:59:50.x",
        "2026-12-31T23:59:50.é",
        "31.12.2026T00:00:00",
    ] {
        assert_eq!(read(wrong), None, "{wrong}");
    }
}

#[test]
fn the_countdown_hangs_from_the_morning_on_and_grows_at_the_end() {
    use Countdown::{Hours, Minutes, Seconds};
    for (moment, says, large) in [
        ("2026-12-31T05:59:59", None, false),
        ("2026-12-31T06:00:00", Some(Hours(18, 0)), false),
        ("2026-12-31T18:16:30", Some(Hours(5, 44)), false),
        ("2026-12-31T22:59:59", Some(Hours(1, 1)), false),
        ("2026-12-31T23:00:00", Some(Hours(1, 0)), false),
        ("2026-12-31T23:00:01", Some(Hours(1, 0)), false),
        ("2026-12-31T23:01:00", Some(Minutes(59)), false),
        ("2026-12-31T23:49:59", Some(Minutes(11)), false),
        ("2026-12-31T23:50:00", Some(Minutes(10)), true),
        ("2026-12-31T23:58:59", Some(Minutes(2)), true),
        ("2026-12-31T23:59:00", Some(Seconds(60)), true),
        ("2026-12-31T23:59:50", Some(Seconds(10)), true),
        ("2026-12-31T23:59:59.500", Some(Seconds(1)), true),
        ("2027-01-01T00:00:00", None, false),
        ("2026-12-30T23:59:59", None, false),
    ] {
        let season = at(moment);
        assert_eq!(
            (season.countdown(), season.large()),
            (says, large),
            "{moment}"
        );
    }
}

/// Lets time pass in frames of a sixtieth, each at its own moment.
fn watch(shown: &mut Shown, from: &str, seconds: f32) {
    let mut now = wall(from);
    let frame = 1.0 / 60.0;
    let mut left = seconds;
    while left > 0.0 {
        shown.follow(Season::at(now).look, frame, true);
        now += time::Duration::seconds_f32(frame);
        left -= frame;
    }
}

fn sum(shown: &Shown) -> f32 {
    Look::ALL.iter().map(|look| shown.much(*look)).sum()
}

/// The largest change any look makes from one frame to the next.
fn step(a: &Shown, b: &Shown) -> f32 {
    Look::ALL
        .iter()
        .map(|look| (a.much(*look) - b.much(*look)).abs())
        .fold(0.0, f32::max)
}

#[test]
fn whoever_watches_a_boundary_sees_a_dissolve() {
    for (start, old, new) in [
        ("2026-11-30T23:59:58", Look::Plain, Look::Christmas),
        ("2026-12-31T23:59:58", Look::Christmas, Look::NewYear),
        ("2027-01-06T23:59:58", Look::NewYear, Look::Plain),
    ] {
        let mut shown = Shown::at(&at(start));
        assert!((shown.much(old) - 1.0).abs() < 1e-6, "{start}");
        let mut now = wall(start);
        for _ in 0..60 * 12 {
            let before = shown;
            shown.follow(Season::at(now).look, 1.0 / 60.0, true);
            assert!(step(&before, &shown) < 0.004, "{start}: a cut at {now}");
            assert!((sum(&shown) - 1.0).abs() < 1e-5);
            now += time::Duration::seconds_f32(1.0 / 60.0);
        }
        assert!((shown.much(new) - 1.0).abs() < 1e-6, "{start}: {shown:?}");
        assert!(shown.much(old) <= 0.0);
        assert_eq!(shown.plain(), new == Look::Plain);
    }
}

/// Half way through the eight seconds both looks are there alike, for whoever
/// watched from before and for whoever comes just now.
#[test]
fn the_middle_of_a_dissolve_is_the_same_for_whoever_comes_and_whoever_watched() {
    let come = Shown::at(&at("2027-01-01T00:00:04"));
    assert!((come.much(Look::NewYear) - 0.5).abs() < 1e-6);
    let mut stayed = Shown::at(&at("2026-12-31T23:59:59"));
    watch(&mut stayed, "2026-12-31T23:59:59", 5.0);
    assert!(
        (stayed.much(Look::NewYear) - 0.5).abs() < 0.01,
        "{stayed:?}"
    );
}

#[test]
fn a_start_beside_a_boundary_shows_that_moment_at_once() {
    let before = Shown::at(&at("2026-12-31T23:59:59"));
    assert!((before.much(Look::Christmas) - 1.0).abs() < 1e-6);
    let after = Shown::at(&at("2027-01-01T00:00:01"));
    let new = after.much(Look::NewYear);
    assert!(new > 0.0 && new < 0.1, "{new}");
    let late = Shown::at(&at("2027-01-01T09:00:00"));
    assert!((late.much(Look::NewYear) - 1.0).abs() < 1e-6);
    assert!(Shown::at(&at("2026-06-01T00:00:00")).plain());
}

/// A lid that was closed on 30.12. and opened on 2.1., a clock that is set
/// forwards or back, even in the middle of a dissolve: never a cut.
#[test]
fn sleep_and_a_clock_that_is_set_are_no_cut() {
    let mut shown = Shown::at(&at("2026-12-30T20:00:00"));
    let mut last = shown;
    let mut go = |look, seconds: f32, frames: usize| {
        for _ in 0..frames {
            shown.follow(look, seconds, true);
            assert!(step(&last, &shown) < 0.02, "a cut to {look:?}");
            last = shown;
        }
        shown
    };
    // The first frame after the sleep reports three days.
    go(at("2027-01-02T08:00:00").look, 259_200.0, 1);
    let half = go(Look::NewYear, 1.0 / 60.0, 240);
    assert!(half.much(Look::NewYear) > 0.4 && half.much(Look::NewYear) < 0.6);
    // The clock is set back into the autumn, and then to the right day.
    let turned = go(at("2026-10-01T08:00:00").look, 1.0 / 60.0, 120);
    assert!(turned.much(Look::Plain) > 0.0 && turned.much(Look::Christmas) > 0.0);
    let whole = go(Look::Christmas, 1.0 / 60.0, 60 * 9);
    assert!(
        (whole.much(Look::Christmas) - 1.0).abs() < 1e-6,
        "{whole:?}"
    );
}

#[test]
fn a_look_waits_for_its_pictures() {
    let mut shown = Shown::default();
    for _ in 0..600 {
        shown.follow(Look::Christmas, 1.0 / 60.0, false);
    }
    assert!(shown.plain());
    shown.follow(Look::Christmas, 1.0 / 60.0, true);
    assert!(!shown.plain());
}

#[test]
fn the_countdown_comes_grows_and_goes_without_a_jump() {
    let mut counting = Counting::at(&at("2026-12-31T05:59:59"));
    assert!(counting.here() <= 0.0);
    let mut run = |moment: &str, frames: usize| {
        for _ in 0..frames {
            let before = counting;
            counting.follow(&at(moment), 1.0 / 60.0, false, false);
            assert!((counting.here() - before.here()).abs() < 0.06);
            assert!((counting.large() - before.large()).abs() < 0.06);
        }
        counting
    };
    let small = run("2026-12-31T06:00:00", 120);
    assert!(small.here() >= 1.0 && small.large() <= 0.0);
    let large = run("2026-12-31T23:50:00", 180);
    assert!(large.large() >= 1.0);
    let gone = run("2027-01-01T00:00:00", 120);
    // It goes as large as it was.
    assert!(gone.here() <= 0.0 && gone.large() >= 1.0);
    let mut still = Counting::at(&at("2026-12-31T23:49:59"));
    still.follow(&at("2026-12-31T23:50:00"), 1.0 / 60.0, true, false);
    assert!(still.large() >= 1.0);
}

/// The first rockets are up before the stroke of twelve and burst on it, for
/// four minutes; whoever comes into the middle is in the middle.
#[test]
fn the_fireworks_go_by_the_clock() {
    let show = |moment: &str| at(moment).midnight();
    assert_eq!(show("2026-12-31T23:59:58"), None);
    assert!((show("2026-12-31T23:59:59").unwrap() + 1.0).abs() < 1e-4);
    assert_eq!(show("2027-01-01T00:00:00"), Some(0.0));
    assert!((show("2027-01-01T00:02:10").unwrap() - 130.0).abs() < 1e-3);
    assert_eq!(show("2027-01-01T00:04:00"), None);
    assert_eq!(show("2027-01-02T00:00:20"), None);
    let programme = Programme::of(Show::Midnight, 2027);
    assert!(programme.shells()[0].bursts.abs() < 1e-6);
}

#[test]
fn a_programme_beats_no_more_than_three_times_a_second() {
    for (show, seed) in (0..40).flat_map(|n| [(Show::Midnight, n), (Show::Short, n)]) {
        let programme = Programme::of(show, seed);
        let shells = programme.shells();
        let mut beats: Vec<f32> = shells.iter().map(|shell| shell.bursts).collect();
        beats.dedup();
        for pair in beats.windows(2) {
            assert!(
                pair[1] - pair[0] >= APART - 1e-4,
                "{show:?} {seed}: {pair:?}"
            );
        }
        for one in shells {
            let within = beats
                .iter()
                .filter(|other| (0.0..1.0).contains(&(*other - one.bursts)))
                .count();
            assert!(within <= 3, "{show:?} {seed}: {within} in a second");
            assert!(one.rises >= show.begins() && one.rises < one.bursts);
            assert!(one.gone() <= show.ends(), "{show:?} {seed}: {one:?}");
            assert!((0.0..=1.0).contains(&one.at.0) && (0.0..=1.0).contains(&one.at.1));
            assert!(one.tints.0 < TINTS.len() && one.tints.1 < TINTS.len());
        }
    }
}

/// The same for the light that falls on the room, as WCAG 2.3.1 counts it: a
/// flash is a rise of a tenth or more and the fall after it.
#[test]
fn the_room_never_flashes_more_than_three_times_a_second() {
    for (show, seed) in (0..12).flat_map(|n| [(Show::Midnight, n), (Show::Short, n)]) {
        let programme = Programme::of(show, seed);
        let mut flashes: Vec<f32> = Vec::new();
        let (mut low, mut high, mut up) = (0.0f32, 0.0f32, true);
        let mut t = show.begins();
        while t < show.ends() {
            let light: f32 = programme.around(t, 0.0).map(|shell| shell.light(t)).sum();
            if up {
                high = high.max(light);
                if high - low >= 0.1 && light < high - 0.1 {
                    flashes.push(t);
                    (up, low) = (false, light);
                }
            } else {
                low = low.min(light);
                if light > low + 0.1 {
                    (up, high) = (true, light);
                }
            }
            t += 1.0 / 120.0;
        }
        assert!(flashes.len() > 5, "{show:?} {seed}: {}", flashes.len());
        for four in flashes.windows(4) {
            assert!(four[3] - four[0] >= 1.0, "{show:?} {seed}: {four:?}");
        }
    }
}

/// A salvo on the stroke, a calmer middle, and a finale in the last twenty
/// seconds before the embers.
#[test]
fn a_programme_has_a_course() {
    for seed in 0..40 {
        let midnight = Programme::of(Show::Midnight, seed);
        let burst = |from: f32, to: f32| {
            let within = |shell: &&super::show::Shell| (from..to).contains(&shell.bursts);
            #[allow(clippy::cast_precision_loss)] // hundreds
            let many = midnight.shells().iter().filter(within).count() as f32;
            many / (to - from)
        };
        let on_the_stroke = midnight.shells().iter().filter(|s| s.bursts == 0.0).count();
        assert_eq!(on_the_stroke, 3);
        assert_eq!(midnight.shells()[0].tints, (0, 2));
        let (salvo, middle, finale) = (burst(0.0, 16.0), burst(46.0, 213.0), burst(214.5, 235.0));
        assert!(salvo > 2.4, "{seed}: {salvo}");
        assert!((0.55..1.1).contains(&middle), "{seed}: {middle}");
        assert!(finale > 3.0, "{seed}: {finale}");
        let short = Programme::of(Show::Short, seed);
        let late = short.shells().iter().filter(|s| s.bursts > 4.7).count();
        assert!(late * 2 > short.shells().len(), "{seed}: {late}");
        assert!(
            short
                .shells()
                .last()
                .is_some_and(|s| s.shape == Shape::Willow)
        );
        // Three to five are seen at once for most of the salvo.
        let seen = |t: f32| midnight.around(t, 0.0).filter(|s| s.bursts < t).count();
        assert!((3..=12).contains(&seen(8.0)), "{seed}: {}", seen(8.0));
    }
}

#[test]
fn a_light_writes_the_wish_and_stillness_fades_it_in() {
    for show in [Show::Midnight, Show::Short] {
        assert!(show.wishes(show.begins()) && !show.wishes(show.ends()));
        assert_eq!(show.wish(show.begins(), false), (0.0, 0.0));
        let (much, written) = show.wish(1.6, false);
        assert!(much > 0.999 && written > 0.4 && written < 0.9, "{written}");
        let (much, written) = show.wish(1.2, true);
        assert!(written > 0.999 && much > 0.1 && much < 1.0, "{much}");
        assert_eq!(show.wish(6.0, false), (1.0, 1.0));
        assert_eq!(show.wish(show.ends(), false).0, 0.0);
    }
}

#[test]
fn smoke_gathers_and_thins_out() {
    let midnight = Programme::of(Show::Midnight, 2027);
    assert_eq!(midnight.haze(Show::Midnight.begins()), 0.0);
    let mut t = Show::Midnight.begins();
    while t < Show::Midnight.ends() {
        let (now, then) = (midnight.haze(t), midnight.haze(t + 1.0 / 60.0));
        assert!(
            (0.0..=1.0).contains(&now) && (then - now).abs() < 0.02,
            "{t}"
        );
        t += 1.0 / 60.0;
    }
    assert!(midnight.haze(12.0) > 0.6);
    assert!(midnight.haze(90.0) < midnight.haze(230.0));
}

#[test]
fn a_programme_fits_the_shader_and_its_time() {
    for seed in 0..40 {
        let midnight = Programme::of(Show::Midnight, seed);
        let short = Programme::of(Show::Short, seed);
        for (programme, show) in [(&midnight, Show::Midnight), (&short, Show::Short)] {
            let mut t = show.begins();
            while t < show.ends() {
                // Handed over a little before they leave.
                assert!(
                    programme.around(t, 0.5).count() <= SHELLS,
                    "{show:?} {seed} at {t}"
                );
                t += 0.1;
            }
        }
        assert!(
            (210..=330).contains(&midnight.shells().len()),
            "{}",
            midnight.shells().len()
        );
        assert!(
            (16..=30).contains(&short.shells().len()),
            "{}",
            short.shells().len()
        );
        let kinds: std::collections::HashSet<Shape> =
            midnight.shells().iter().map(|shell| shell.shape).collect();
        assert_eq!(kinds.len(), Shape::ALL.len());
    }
    assert_eq!(
        Programme::of(Show::Midnight, 7),
        Programme::of(Show::Midnight, 7)
    );
    assert_ne!(
        Programme::of(Show::Midnight, 7),
        Programme::of(Show::Midnight, 8)
    );
}

/// The light on the room never jumps, however many burst.
#[test]
fn the_light_of_the_fireworks_swells_and_falls() {
    let programme = Programme::of(Show::Midnight, 2027);
    let light = |t: f32| -> f32 { programme.around(t, 0.0).map(|s| s.light(t)).sum() };
    let mut t = Show::Midnight.begins();
    while t < Show::Midnight.ends() {
        let change = (light(t + 1.0 / 60.0) - light(t)).abs();
        assert!(change < 0.25, "{change} at {t}");
        assert!(light(t) < 3.0);
        t += 1.0 / 60.0;
    }
}

fn days(greeting: &mut Greeting, moment: &str, seconds: f32, seen: bool) -> Vec<Show> {
    let mut shows = Vec::new();
    let mut now = wall(moment);
    let mut left = seconds;
    while left > 0.0 {
        greeting.follow(&Season::at(now), 0.05, seen);
        if let Some((show, _)) = greeting.show()
            && shows.last() != Some(&show)
        {
            shows.push(show);
        }
        now += time::Duration::milliseconds(50);
        left -= 0.05;
    }
    shows
}

fn started(moment: &str, greeted: Option<i32>) -> Greeting {
    Greeting::new(at(moment).day, greeted)
}

#[test]
fn whoever_is_there_at_midnight_gets_the_long_one_and_no_other() {
    let mut greeting = started("2026-12-31T21:00:00", None);
    assert_eq!(
        days(&mut greeting, "2026-12-31T23:59:50", 300.0, true),
        [Show::Midnight]
    );
    assert_eq!(greeting.greeted(), Some(at("2027-01-01T00:00:00").day));
    assert_eq!(days(&mut greeting, "2027-01-02T09:00:00", 30.0, true), []);
    // Started again on the same day: it was wished already.
    let mut again = started("2027-01-01T10:00:00", greeting.greeted());
    assert_eq!(days(&mut again, "2027-01-01T10:00:00", 30.0, true), []);
}

#[test]
fn whoever_comes_later_gets_a_short_one_once_a_day() {
    let mut greeted = None;
    for day in 1..=6 {
        let moment = format!("2027-01-0{day}T18:30:00");
        let mut greeting = started(&moment, greeted);
        // Signing in takes a while, and nothing is missed meanwhile.
        assert_eq!(days(&mut greeting, &moment, 40.0, false), []);
        assert_eq!(days(&mut greeting, &moment, 40.0, true), [Show::Short]);
        greeted = greeting.greeted();
        let mut second = started(&moment, greeted);
        assert_eq!(days(&mut second, &moment, 40.0, true), [], "{day}");
    }
    for not in [
        "2026-12-31T23:59:00",
        "2027-01-07T00:00:00",
        "2027-05-01T12:00:00",
    ] {
        let mut greeting = started(not, None);
        assert_eq!(days(&mut greeting, not, 40.0, true), [], "{not}");
    }
}

/// Who sat at a table over midnight, or whose lid was closed, still gets a
/// wish; and who comes into the last seconds gets a whole one.
#[test]
fn a_midnight_that_was_missed_is_made_up_for() {
    let mut greeting = started("2026-12-31T21:00:00", Some(at("2026-01-03T00:00:00").day));
    assert_eq!(days(&mut greeting, "2026-12-31T23:59:50", 300.0, false), []);
    assert_eq!(
        days(&mut greeting, "2027-01-01T00:40:00", 30.0, true),
        [Show::Short]
    );
    let mut late = started("2027-01-01T00:03:50", None);
    assert_eq!(
        days(&mut late, "2027-01-01T00:03:50", 30.0, true),
        [Show::Short]
    );
    let mut middle = started("2027-01-01T00:02:00", None);
    middle.follow(&at("2027-01-01T00:02:00"), 0.0, true);
    assert_eq!(middle.show(), Some((Show::Midnight, 120.0)));
}

/// Every size a window has: the smallest, phones both ways, desktops, and the
/// widest screens there are.
const WINDOWS: [(f32, f32); 14] = [
    (320.0, 568.0),
    (390.0, 844.0),
    (844.0, 390.0),
    (768.0, 1024.0),
    (1024.0, 640.0),
    (1179.0, 800.0),
    (1180.0, 680.0),
    (1280.0, 960.0),
    (1440.0, 900.0),
    (1512.0, 945.0),
    (1920.0, 1080.0),
    (2560.0, 1080.0),
    (3440.0, 1440.0),
    (3840.0, 2160.0),
];

fn room(window: (f32, f32), view: View) -> place::Room {
    let fit = Fit::of(window, window);
    place::Room {
        window,
        fit,
        view,
        top: fit.map_or(44.0, |fit| fit.beam),
    }
}

fn apart(a: Area, b: Area) -> bool {
    a.x1 <= b.x0 || b.x1 <= a.x0 || a.y1 <= b.y0 || b.y1 <= a.y0
}

fn inside(a: Area, room: &place::Room) -> bool {
    a.x0 >= 0.0 && a.y0 >= room.top && a.x1 <= room.window.0 && a.y1 <= room.window.1
}

/// The tree stands in a lower corner of every window and is never cut by more
/// than its outer branches; the countdown is clear of it, small and large.
#[test]
fn everything_has_its_place_in_every_window() {
    for window in WINDOWS {
        let room = room(window, View::Home);
        let tree = room.tree().expect("a tree");
        let (w, h) = window;
        assert!(tree.y0 > room.top, "{window:?}: {tree:?}");
        assert!(tree.y1 >= h * 0.96, "{window:?}: it stands on the ground");
        let cut = (-tree.x0).max(tree.x1 - w).max(0.0) / tree.width();
        assert!(cut < 0.25, "{window:?}: {cut} of it is cut");
        assert!(tree.width() < w * 0.63, "{window:?}: {tree:?}");
        let shape = if room.branches() {
            place::BRANCHES
        } else {
            place::TREE
        };
        let ratio = tree.width() / tree.height() * shape.1 / shape.0;
        assert!((ratio - 1.0).abs() < 0.01, "{window:?}: {ratio}");
        let (small, large) = (room.small(), room.large());
        for (what, area) in [("small", small), ("large", large)] {
            assert!(inside(area, &room), "{window:?} {what}: {area:?}");
        }
        // A tree is a cone, and what hangs beside its tip is beside it.
        let beside = if room.branches() || small.y1 > h * 0.5 {
            tree
        } else {
            let (x, _) = tree.centre();
            let half = tree.width() * ((small.y1 - tree.y0) / tree.height()).max(0.0) * 0.6;
            Area::of(x - half, tree.y0, x + half, tree.y1)
        };
        assert!(apart(small, beside), "{window:?}: {small:?} {tree:?}");
        assert!(large.width() > small.width() * 1.5, "{window:?}");
        assert_eq!(room.between(0.0), small);
        for letters in [6, 15, 24] {
            let (band, size) = room.wish(letters, 0.6);
            assert!(inside(band, &room), "{window:?}: {band:?}");
            assert!(size >= 20.0 && band.height() >= size);
        }
        // The longest wish in letters as wide as they are high, the Japanese.
        let (band, size) = room.wish(15, 1.25);
        assert!(size * 15.0 * 1.25 <= band.width(), "{window:?}: {size}");
        let sky = room.fireworks();
        assert!(inside(sky, &room) && sky.height() > h * 0.6);
        // The letters themselves, from the top of the high ones to their feet,
        // are on nobody's face.
        for letters in [6, 11, 15, 18, 24] {
            let (band, size) = room.wish(letters, 0.54);
            let (x, y) = band.centre();
            #[allow(clippy::cast_precision_loss)] // two dozen
            let half = letters as f32 * 0.54 * size * 0.5;
            let written = Area::of(x - half, y - size * 0.42, x + half, y + size * 0.36);
            for heads in [place::DANCERS, place::AT_THE_BAR] {
                let Some(fit) = room.fit else {
                    continue;
                };
                let (x0, y0) = fit.point((heads.x0 * 100.0, heads.y0 * 100.0));
                let (x1, y1) = fit.point((heads.x1 * 100.0, heads.y1 * 100.0));
                let heads = Area::of(x0, y0, x1, y1);
                assert!(
                    apart(written, heads),
                    "{window:?} {letters}: {written:?} {heads:?}"
                );
            }
        }
    }
}

/// At 16:9 the tree stands where it was painted. A narrower window cuts the
/// picture at the side, and the tree moves in with the window's edge.
#[test]
fn the_tree_keeps_its_corner() {
    let at = |window| room(window, View::Home).tree().unwrap();
    let full = at((2720.0, 1536.0));
    assert!((full.x0 + 142.0).abs() < 22.0 && (full.y0 - 109.0).abs() < 1.0);
    let wide = at((3440.0, 1440.0));
    assert!(wide.x0 > 230.0, "in the painting's corner: {wide:?}");
    // The window cuts a little of the painting: the corner is the window's.
    let cut = at((1440.0, 900.0));
    assert!((cut.x0 / (900.0 / 1536.0) + 164.0).abs() < 1.0, "{cut:?}");
    // It cuts more: the tree is a smaller one by the hearth, and whole.
    let back = at((1280.0, 960.0));
    assert!(back.height() < 0.52 * 960.0 && back.y1 < 960.0 * 0.97);
    assert!(back.x0 > -back.width() * 0.2, "{back:?}");
    assert!(room((1920.0, 1080.0), View::Book).tree().is_none());
    assert!(room((1920.0, 1080.0), View::Close).tree().is_some());
}

#[test]
fn a_light_is_in_every_cell_it_reaches() {
    use super::lights::{CELLS, Kind, Lights};
    let table = r##"{"note":"ours","lights":[
        {"kind":"candle","x":50.0,"y":50.0,"r":1.3,"tint":"#ff8000","phase":0.5},
        {"kind":"star","x":5.0,"y":2.0,"r":1.0,"tint":"#ffffff","phase":0.0}]}"##;
    let lights = Lights::read(table, 0.5).unwrap();
    let candle = lights.all[0];
    assert_eq!(candle.kind, Kind::Candle);
    assert!((candle.at.0 - 0.25).abs() < 1e-3 && (candle.at.1 - 0.5).abs() < 1e-6);
    assert!((candle.colour[0] - 1.0).abs() < 1e-6 && candle.colour[1] < 0.25);
    // It hangs on the corner of four cells, and its light on the needles
    // reaches as far as a tenth of the tree and more.
    let has = |n: u8| -> Vec<usize> {
        let cells = lights.cells.iter().enumerate();
        cells
            .filter(|(_, c)| c.contains(&n))
            .map(|(i, _)| i)
            .collect()
    };
    let near = |i: &usize| {
        let (x, y) = (i % CELLS.0, i / CELLS.0);
        let off = |i: usize, at: f32, size: f32| {
            let (from, to) = (i as f32 * size, (i + 1) as f32 * size);
            (from - at).max(at - to).max(0.0)
        };
        let x = off(x, 0.25, 0.5 / CELLS.0 as f32);
        let y = off(y, 0.5, 1.0 / CELLS.1 as f32);
        x.hypot(y) < candle.size * 17.0
    };
    let reached: Vec<usize> = (0..CELLS.0 * CELLS.1).filter(near).collect();
    assert_eq!(has(0), reached);
    assert!(reached.len() < CELLS.0 * CELLS.1 / 2);
    assert_eq!(has(1), [0]);
    assert_eq!(Lights::read("{}", 0.5), None);
    assert_eq!(Lights::read(&table.replace("#ff8000", "orange"), 0.5), None);
}

/// The words of the home stand on the painting itself, and snow or frost
/// before them would be in the way of reading.
#[test]
fn no_snow_comes_before_a_word_on_the_table() {
    use crate::lobby::home::Thing;
    for window in WINDOWS {
        for view in [View::Home, View::Close] {
            let room = room(window, view);
            let Some(fit) = room.fit else {
                continue;
            };
            let warm = room.warm().expect("a room");
            for thing in Thing::ALL.into_iter().filter(|thing| thing.view() == view) {
                for carrier in thing.carriers() {
                    let at = fit.area(carrier.area);
                    let holds = |warm: &place::Warm| {
                        let a = warm.area;
                        a.x0 <= at.x0 && a.y0 <= at.y0 && a.x1 >= at.x1 && a.y1 >= at.y1
                    };
                    assert!(
                        warm.iter().flatten().any(holds),
                        "{window:?}: {thing:?} {at:?}"
                    );
                }
            }
        }
        assert!(room(window, View::Book).warm().is_none() || Fit::of(window, window).is_none());
    }
}

/// The frost is a rim: it leaves the middle of every window free, and where no
/// beam lies over it, the top line's words too.
#[test]
fn the_frost_is_a_rim() {
    for window in WINDOWS {
        let (w, h) = window;
        let room = room(window, View::Home);
        let (size, keeps_off) = room.frost();
        // A corner has half of the picture, which is 16 to 9.
        let corner = (size * h * 0.5 * 16.0 / 9.0, size * h * 0.5);
        assert!(corner.0 < w * 0.45 && corner.1 < h * 0.27, "{window:?}");
        assert_eq!(keeps_off > 0.0, room.fit.is_none(), "{window:?}");
        let bank = place::bank(w / h);
        assert!(bank > 0.05 && bank <= 0.30, "{window:?}: {bank}");
    }
}

/// No flake is before a face, and there is still room for some.
#[test]
fn no_flake_is_before_a_face() {
    for window in WINDOWS {
        let home = room(window, View::Home);
        let quiet: Vec<_> = home.quiet().collect();
        assert_eq!(quiet.is_empty(), home.fit.is_none(), "{window:?}");
        assert_eq!(home.passing() > 0.0, home.fit.is_some(), "{window:?}");
        if let Some(fit) = home.fit {
            let bar = fit.point((
                (place::AT_THE_BAR.x0 + place::AT_THE_BAR.x1) * 50.0,
                (place::AT_THE_BAR.y0 + place::AT_THE_BAR.y1) * 50.0,
            ));
            let holds = |a: &Area| a.x0 <= bar.0 && bar.0 <= a.x1 && a.y0 <= bar.1 && bar.1 <= a.y1;
            assert!(quiet.iter().any(holds), "{window:?}: {bar:?}");
            let taken: f32 = quiet.iter().map(|a| a.width() * a.height()).sum();
            assert!(taken < window.0 * window.1 * 0.3, "{window:?}: {taken}");
        }
        assert_eq!(room(window, View::Close).passing(), 0.0);
    }
    // At the gate the painting covers the window from its middle.
    let [left, right] = place::faces(16.0 / 9.0);
    assert!((left.y0 - 0.245).abs() < 1e-4 && (right.y1 - 0.335).abs() < 1e-4);
    let [narrow, _] = place::faces(1.0);
    assert!(narrow.x0 < left.x0 && (narrow.y0 - left.y0).abs() < 1e-4);
    let [wide, _] = place::faces(3.0);
    assert!(wide.width() > left.width() && wide.y0 < left.y0);
}
