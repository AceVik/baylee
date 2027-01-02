//! Calls over lines that do what real ones do, in simulated time.

use super::*;

const MS: Duration = Duration::from_millis(1);
const HD: (u32, u32) = (1920, 1080);

/// A line: what it carries now, and what whoever sends finds out about it, by
/// the rules such estimates follow.
struct Line {
    /// Bits a second at each time in milliseconds.
    carries: Box<dyn Fn(u64) -> f64>,
    /// Bits that wait.
    waits: f64,
    found: f64,
    /// Bits that arrived in each of the last ticks.
    came: std::collections::VecDeque<f64>,
    eased: u64,
    probed: u64,
}

/// How often the line and the ladder are looked at, in milliseconds.
const TICK: u64 = 20;

impl Line {
    fn new(carries: impl Fn(u64) -> f64 + 'static) -> Self {
        Self {
            carries: Box::new(carries),
            waits: 0.,
            found: 300_000.,
            came: std::collections::VecDeque::new(),
            eased: 0,
            probed: 0,
        }
    }

    /// How long what is sent now waits, in seconds.
    fn wait(&self, at: u64) -> f64 {
        // Through a silence, and as long as what is before it takes.
        let (mut left, mut passed) = (self.waits, 0);
        while left > 0. && passed < 3000 {
            left -= (self.carries)(at + passed) * 0.02;
            passed += TICK;
        }
        passed as f64 / 1000.
    }

    fn pass(&mut self, at: u64, sent: f64, wants: f64) {
        let carries = (self.carries)(at) * 0.02;
        self.waits += sent;
        // Nothing is known while nothing arrives, and a silence does not count
        // as a slow line afterwards: see the runs over the real one.
        if carries == 0. {
            return;
        }
        let went = self.waits.min(carries);
        self.waits = (self.waits - went).min(1_500_000.);
        self.came.push_back(went);
        if self.came.len() > 25 {
            self.came.pop_front();
        }
        let came = self.came.iter().sum::<f64>() * 50. / self.came.len() as f64;
        let waited = self.waits / (carries / 0.02);
        if waited > 0.03 {
            if at > self.eased + 300 {
                self.found = self.found.min(came * 0.85).max(30_000.);
                self.eased = at;
            }
            self.probed = at;
        } else if at > self.eased + 500 {
            self.found = (self.found * 1.0016).min(wants);
            if at > self.probed + 5000 && self.found < wants {
                self.found = (self.found * 2.).min(wants).min((self.carries)(at) * 0.95);
                self.probed = at;
            }
        }
    }
}

/// What came of a call.
#[derive(Debug, Default)]
struct Call {
    /// The side at every look, or nothing where there were no pictures.
    sides: Vec<Option<u32>>,
    /// When it changed, in milliseconds, and to what.
    turns: Vec<(u64, Option<u32>)>,
    waits: Vec<f64>,
    bits: Vec<u32>,
    rates: Vec<u32>,
    left_out: usize,
    pictures: usize,
}

impl Call {
    fn last(&self) -> Option<u32> {
        *self.sides.last().unwrap()
    }

    /// Changes from this second on.
    fn later(&self, second: u64) -> usize {
        let later = |turn: &&(u64, _)| turn.0 >= second * 1000;
        self.turns.iter().filter(later).count()
    }

    /// The share of the time from this second on with at least this side.
    fn share(&self, second: u64, side: u32) -> f64 {
        let sides = &self.sides[(second * 1000 / TICK) as usize..];
        let fine = sides.iter().filter(|now| **now >= Some(side)).count();
        fine as f64 / sides.len() as f64
    }

    /// So many of a hundred pictures wait no longer than this, in seconds.
    fn wait(&self, percent: usize) -> f64 {
        let mut waits = self.waits.clone();
        waits.sort_by(f64::total_cmp);
        waits[(waits.len() - 1) * percent / 100]
    }
}

fn signs() -> Signs {
    Signs {
        spare: 0,
        loss: 0.,
        trip: 40 * MS,
        busy: 5 * MS,
        camera: HD,
        pace: 30,
        most: 3840,
        theirs: Note {
            side: 255,
            pace: 30,
            ..Note::default()
        },
    }
}

/// A call of so many seconds. `also` changes what is known besides the line.
fn call(
    line: impl Fn(u64) -> f64 + 'static,
    seconds: u64,
    also: impl Fn(u64, Option<u32>, &mut Signs),
) -> Call {
    let (begin, mut line) = (Instant::now(), Line::new(line));
    let mut ladder = Ladder::new(begin, Coding::Av1);
    let mut call = Call::default();
    let (mut side, mut due) = (None, 0);
    let mut big = true;
    for at in (0..seconds * 1000).step_by(TICK as usize) {
        let now = begin + Duration::from_millis(at);
        let wait = line.wait(at);
        let mut signs = Signs {
            spare: line.found as u64,
            trip: 40 * MS + Duration::from_secs_f64(wait),
            ..signs()
        };
        also(at, side, &mut signs);
        let goal = ladder.look(now, &signs);
        let wanted = goal.ok().map(|goal| goal.side);
        if wanted != side || at == 0 {
            call.turns.push((at, wanted));
            big = true;
        }
        side = wanted;
        call.sides.push(side);
        let mut sent = 0.;
        if let Ok(goal) = goal
            && at >= due
        {
            due += 1000 / u64::from(goal.rate);
            call.rates.push(goal.rate);
            if ladder.turn(now) {
                // One that stands for itself is twice as large, and none is
                // exactly what it should be.
                let uneven = 0.8 + 0.4 * ((at * 7919) % 101) as f64 / 101.;
                let times = if std::mem::take(&mut big) { 2. } else { uneven };
                sent = f64::from(goal.bits) / f64::from(goal.rate) * times;
                ladder.sent(now, (sent / 8.) as usize);
                call.pictures += 1;
                call.bits.push(goal.bits);
                call.waits.push(line.wait(at));
            } else {
                call.left_out += 1;
            }
        }
        due = due.max(at.saturating_sub(40));
        line.pass(at, sent, ladder.wants(&signs) as f64);
    }
    call
}

fn plain(line: impl Fn(u64) -> f64 + 'static, seconds: u64) -> Call {
    call(line, seconds, |_, _, _| ())
}

const MBIT: f64 = 1_000_000.;

#[test]
fn a_steady_line_finds_its_size_and_keeps_it() {
    for (carries, side) in [
        (0.12, 320),
        (0.15, 480),
        (0.35, 640),
        (0.70, 960),
        (1.30, 1280),
        (3.00, 1920),
        (20.0, 1920),
    ] {
        let call = plain(move |_| carries * MBIT, 600);
        assert_eq!(call.last(), Some(side), "{carries}: {:?}", call.turns);
        // Within ten seconds, and nothing afterwards.
        assert_eq!(call.later(30), 0, "{carries}: {:?}", call.turns);
        assert!(call.share(15, side) > 0.99, "{carries}: {:?}", call.turns);
        assert!(call.rates.iter().all(|rate| *rate == 30));
        assert!(call.wait(99) < 0.1, "{carries}: {}", call.wait(99));
        let left_out = call.left_out as f64 / call.pictures as f64;
        assert!(left_out < 0.01, "{carries}: {left_out}");
    }
}

#[test]
fn a_camera_of_4k_goes_out_as_such_where_everything_carries_it() {
    let large = |_, _, signs: &mut Signs| signs.camera = (3840, 2160);
    let call = call(|_| 25. * MBIT, 120, large);
    assert_eq!(call.last(), Some(3840), "{:?}", call.turns);
    assert!(call.share(30, 3840) > 0.99, "{:?}", call.turns);
}

#[test]
fn a_line_that_gets_narrow_is_followed_at_once() {
    let line = |at| if at < 60_000 { 4. * MBIT } else { 0.5 * MBIT };
    let call = plain(line, 180);
    assert!(call.share(0, 1920) > 0.2, "{:?}", call.turns);
    let fell = call.turns.iter().find(|(at, _)| *at >= 60_000).unwrap();
    assert!(fell.0 < 62_000, "{:?}", call.turns);
    // The size it comes to is the last one, and nobody waits long for the
    // voice, which waits behind what was sent before.
    assert!(call.later(65) <= 1, "{:?}", call.turns);
    assert!(call.last() >= Some(640) && call.last() <= Some(960));
    let after = &call.waits[call.waits.len() * 64 / 180..];
    let worst = after.iter().copied().fold(0., f64::max);
    assert!(worst < 0.2, "{worst} s");
}

#[test]
fn a_line_that_gets_wide_is_tried_after_ten_calm_seconds() {
    let line = |at| {
        if (30_000..90_000).contains(&at) {
            0.5 * MBIT
        } else {
            4. * MBIT
        }
    };
    let call = plain(line, 180);
    let up = call.turns.iter().find(|(at, _)| *at >= 90_000).unwrap();
    assert!((100_000..125_000).contains(&up.0), "{:?}", call.turns);
    assert_eq!(call.last(), Some(1920), "{:?}", call.turns);
}

#[test]
fn a_line_that_wobbles_does_not_swing_the_picture() {
    for period in [2_u64, 5, 12, 25, 40, 90] {
        for (low, high) in [(0.7, 1.4), (1.0, 3.0), (0.3, 3.0), (1.6, 2.4)] {
            let line = move |at: u64| {
                let high_now = at / (period * 500) % 2 == 0;
                MBIT * if high_now { high } else { low }
            };
            let call = plain(line, 1200);
            let (all, late) = (call.later(0), call.later(600));
            assert!(all <= 14, "{period} s, {low} to {high}: {:?}", call.turns);
            assert!(late <= 4, "{period} s, {low} to {high}: {:?}", call.turns);
            assert!(call.rates.iter().all(|rate| *rate == 30));
        }
    }
}

/// Numbers without a pattern, the same each time.
fn noise(mut seed: u64) -> impl FnMut() -> f64 {
    move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 11) as f64 / (1_u64 << 53) as f64
    }
}

#[test]
fn wifi_that_falls_silent_changes_no_size() {
    for seed in 1..=8 {
        let mut noise = noise(seed * 7919);
        let (mut at, mut silent) = (0, Vec::new());
        while at < 600_000 {
            at += 8_000 + (noise() * 30_000.) as u64;
            silent.push(at..at + 200 + (noise() * 600.) as u64);
        }
        let line = move |at: u64| {
            let quiet = silent.iter().any(|gap| gap.contains(&at));
            if quiet { 0. } else { 6. * MBIT }
        };
        let call = plain(line, 600);
        assert_eq!(call.last(), Some(1920), "{seed}: {:?}", call.turns);
        assert!(call.later(30) <= 2, "{seed}: {:?}", call.turns);
        assert!(call.share(30, 1920) > 0.95, "{seed}: {:?}", call.turns);
    }
}

#[test]
fn a_phone_on_its_way_keeps_talking_and_mostly_sees() {
    for seed in 1..=12 {
        let mut noise = noise(seed * 104_729);
        // Another tower, a tunnel, a bridge: every second another room, as
        // such lines were recorded, between nothing and 12 Mbit/s.
        let mut carries = 3.0_f64;
        let trace: Vec<f64> = (0..900)
            .map(|_| {
                carries = (carries * (0.35 * (noise() - 0.5) * 2.).exp()).clamp(0.05, 12.);
                MBIT * if noise() < 0.01 {
                    carries / 8.
                } else {
                    carries
                }
            })
            .collect();
        let line = move |at: u64| trace[(at / 1000) as usize % 900];
        let call = plain(line, 900);
        let minutes = 15;
        assert!(
            call.turns.len() <= 4 * minutes,
            "{seed}: {} turns",
            call.turns.len()
        );
        assert!(call.wait(90) < 0.25, "{seed}: {}", call.wait(90));
        assert!(call.wait(50) < 0.05, "{seed}: {}", call.wait(50));
        assert!(call.rates.iter().all(|rate| *rate == 30));
    }
}

#[test]
fn one_late_word_is_no_reason_for_anything() {
    let late = |at, _, signs: &mut Signs| {
        if at % 20_000 < 200 && at > 20_000 {
            signs.trip = 700 * MS;
        }
    };
    let call = call(|_| 4. * MBIT, 120, late);
    assert_eq!(call.later(15), 0, "{:?}", call.turns);
    assert_eq!(call.last(), Some(1920));
}

#[test]
fn a_slow_machine_counts_like_a_narrow_line() {
    // It needs so many milliseconds for a picture of 1920.
    for (full, side) in [(10, 1920), (30, 1280), (60, 960), (150, 640), (400, 320)] {
        let slow = move |_, side: Option<u32>, signs: &mut Signs| {
            let side = u64::from(side.unwrap_or(320));
            signs.busy = Duration::from_micros(full * 1000 * side * side / (1920 * 1920));
        };
        let call = call(|_| 8. * MBIT, 1800, slow);
        assert_eq!(call.last(), Some(side), "{full}: {:?}", call.turns);
        assert!(call.later(60) <= 2, "{full}: {:?}", call.turns);
        assert_eq!(call.rates.last(), Some(&30));
    }
}

#[test]
fn the_number_of_pictures_goes_down_last() {
    // Even the smallest size is too much for it, for two minutes.
    let slow = |at, side: Option<u32>, signs: &mut Signs| {
        let times = (side.unwrap_or(320) / 320).pow(2);
        signs.busy = if (60_000..180_000).contains(&at) {
            30 * times * MS
        } else {
            100 * times * MS / 1000
        };
    };
    let call = call(|_| 8. * MBIT, 900, slow);
    let first = call.rates.iter().position(|rate| *rate < 30).unwrap();
    let small = call.turns.iter().find(|turn| turn.1 == Some(320)).unwrap();
    assert!(first as u64 * 33 >= small.0 - 200, "{:?}", call.turns);
    assert!(call.rates.iter().all(|rate| *rate >= 15));
    assert_eq!(call.rates.last(), Some(&30), "and comes back");
    assert_eq!(call.last(), Some(1920), "{:?}", call.turns);
}

#[test]
fn smaller_pictures_are_not_sent_where_they_take_as_long() {
    // The card has others to serve: most of the time is waiting for it.
    for (waits, rate) in [(18, 30), (24, 24), (29, 20), (40, 15)] {
        let slow = move |_, side: Option<u32>, signs: &mut Signs| {
            let side = u64::from(side.unwrap_or(320));
            signs.busy = waits * MS + Duration::from_micros(2_000 * side * side / (1920 * 1920));
        };
        let call = call(|_| 8. * MBIT, 900, slow);
        assert_eq!(call.last(), Some(1920), "{waits}: {:?}", call.turns);
        assert_eq!(call.rates.last(), Some(&rate), "{waits}");
        assert!(call.share(30, 1280) > 0.95, "{waits}: {:?}", call.turns);
        assert!(call.later(60) <= 2, "{waits}: {:?}", call.turns);
    }
}

#[test]
fn without_room_there_are_no_pictures_and_that_is_said() {
    let line = |at| {
        MBIT * if (60_000..120_000).contains(&at) {
            0.06
        } else {
            1.
        }
    };
    let (begin, mut ladder) = (Instant::now(), None);
    let call = plain(line, 240);
    let rests = call.turns.iter().find(|turn| turn.1.is_none()).unwrap();
    assert!((60_000..70_000).contains(&rests.0), "{:?}", call.turns);
    let back = call.turns.iter().find(|turn| turn.0 > rests.0).unwrap();
    assert!((120_000..140_000).contains(&back.0), "{:?}", call.turns);
    assert!(call.last() >= Some(960));

    let ladder = ladder.get_or_insert_with(|| Ladder::new(begin, Coding::Av1));
    let mut seen = Vec::new();
    for at in 0..50 {
        let narrow = Signs {
            spare: 50_000,
            ..signs()
        };
        seen.push(ladder.look(begin + at * 100 * MS, &narrow));
    }
    assert_eq!(seen.last(), Some(&Err(Rest::Narrow)));
    assert!(seen[0].is_ok(), "not at the first sign");
}

#[test]
fn around_the_least_it_does_not_blink() {
    for period in [3_u64, 10, 20] {
        let line = move |at: u64| {
            if at / (period * 500) % 2 == 0 {
                70_000.
            } else {
                170_000.
            }
        };
        let call = plain(line, 1200);
        assert!(call.later(600) <= 6, "{period}: {:?}", call.turns);
    }
}

#[test]
fn nobody_gets_more_than_they_show() {
    let window = |at, _, signs: &mut Signs| {
        signs.theirs.side = match at {
            0..30_000 => 40,
            // Somebody tries sizes for a moment.
            60_000..61_000 => 20,
            _ => 120,
        };
    };
    let call = call(|_| 8. * MBIT, 90, window);
    assert_eq!(
        call.share(0, 641),
        call.share(29, 641) * 61. / 90.,
        "{:?}",
        call.turns
    );
    assert!(
        call.turns
            .iter()
            .any(|turn| (30_000..32_000).contains(&turn.0))
    );
    assert_eq!(call.last(), Some(1920));
    assert_eq!(call.later(45), 0, "{:?}", call.turns);

    let mut ladder = Ladder::new(Instant::now(), Coding::H264);
    let mut hidden = signs();
    hidden.theirs.side = 0;
    assert_eq!(ladder.look(Instant::now(), &hidden), Err(Rest::Unseen));
}

/// The sizes of a camera of 4K on a good line, by what the other side wants to
/// show, which may go by what it gets.
fn wanted(seconds: u64, side: impl Fn(u64, Option<u32>) -> u8) -> Call {
    call(
        |_| 30. * MBIT,
        seconds,
        move |at, now, signs| {
            signs.camera = (3840, 2160);
            signs.theirs.side = side(at, now);
        },
    )
}

/// Each change costs a whole picture and some machines a new encoder. So
/// whoever wants to see large and small in turn gets fewer and fewer of them.
#[test]
fn wishes_for_another_size_are_not_followed_for_ever() {
    let in_turn = |call: &Call, name: &str| {
        let minute = |minute: u64| {
            let here = |turn: &&(u64, _)| turn.0 / 60_000 == minute;
            call.turns.iter().filter(here).count()
        };
        let minutes: Vec<_> = (0..20).map(minute).collect();
        println!("{name}: {minutes:?}");
        assert!(minutes.iter().all(|turns| *turns <= 20), "{name}");
        let late = minutes[10..].iter().sum::<usize>();
        assert!(late <= 20, "{name}: {late} in the last ten minutes");
    };
    for period in [500, 1500, 2100, 2500, 4000, 8000, 20_000, 45_000] {
        let call = wanted(1200, |at, _| if at / period % 2 == 0 { 240 } else { 20 });
        in_turn(&call, &format!("every {period} ms"));
    }
    // Something else is wanted as soon as the last wish came true.
    let large = std::cell::Cell::new(true);
    let call = wanted(1200, move |_, now| {
        match now {
            Some(3840) => large.set(false),
            Some(..=320) => large.set(true),
            _ => {}
        }
        if large.get() { 240 } else { 20 }
    });
    in_turn(&call, "always the other one");
    // And one step of it after the other.
    let goes = std::cell::Cell::new((0, 1));
    let call = wanted(1200, move |_, now| {
        let (at, way) = goes.get();
        let (side, _) = SIZES[at as usize];
        if now == Some(side) {
            let way = match at {
                0 => 1,
                7 => -1,
                _ => way,
            };
            goes.set((at + way, way));
        }
        (side / 16) as u8
    });
    in_turn(&call, "step by step");
}

#[test]
fn a_window_that_somebody_drags_soon_has_its_size() {
    let call = wanted(120, |at, _| match at {
        // For some seconds it goes all ways.
        40_000..44_000 => [200, 120, 50, 30, 40, 90, 120, 100][(at / 500 % 8) as usize],
        // Then it stays at a size, and later fills the screen.
        44_000..80_000 => 80,
        _ => 240,
    });
    let at = |second: u64| call.sides[(second * 1000 / TICK) as usize];
    println!("{:?}", call.turns);
    assert_eq!(at(39), Some(3840));
    let here = |turn: &&(u64, _)| (40_000..60_000).contains(&turn.0);
    assert!(call.turns.iter().filter(here).count() <= 3);
    assert_eq!(at(49), Some(1280));
    assert_eq!(at(79), Some(1280));
    // At once as large as the line is known to carry, and the rest soon.
    assert!(at(82) >= Some(1920));
    assert_eq!(at(90), Some(3840));
}

/// What goes into a line that throws things away only pushes out something
/// else. So for as long as it takes to empty it there is no picture.
#[test]
fn a_line_that_overflows_is_left_alone_until_it_is_empty() {
    let begin = Instant::now();
    let fine = Signs {
        spare: 2_000_000,
        ..signs()
    };
    let after = |trip: Duration, loss: f32| {
        let mut ladder = Ladder::new(begin, Coding::Av1);
        for at in 0..50 {
            let now = begin + at * 100 * MS;
            ladder.look(now, &fine).unwrap();
            assert!(ladder.turn(now));
        }
        let now = begin + 5000 * MS;
        let full = Signs { loss, trip, ..fine };
        // Nothing of it changes until the next word of the line.
        let waits = (0..40).take_while(|at| {
            let now = now + at * 20 * MS;
            ladder.look(now, &full).unwrap();
            !ladder.turn(now)
        });
        waits.count() * 20
    };
    // What waits for 260 ms is gone after that time, less what one picture
    // may have before it.
    let empties = after(300 * MS, 0.2);
    assert!((160..=260).contains(&empties), "{empties}");
    // A long way alone is no such line, and neither are losses alone.
    assert_eq!(after(300 * MS, 0.), 0);
    assert_eq!(after(40 * MS, 0.2), 0);
    assert_eq!(after(160 * MS, 0.2), 0);
}

#[test]
fn a_heavy_picture_is_paid_for_before_the_next_one() {
    let begin = Instant::now();
    let mut ladder = Ladder::new(begin, Coding::Av1);
    let line = Signs {
        spare: 900_000,
        ..signs()
    };
    ladder.look(begin, &line).unwrap();
    assert!(ladder.turn(begin));
    // As much as four pictures.
    ladder.sent(begin, 4 * 900_000 / 30 / 8);
    assert!(!ladder.turn(begin + 33 * MS));
    assert!(ladder.turn(begin + 68 * MS));
}

#[test]
fn a_guess_that_collapses_by_itself_is_not_believed_at_once() {
    // As the library's went on a line of 400 kbit/s, where nothing waited and
    // nothing was lost.
    let (begin, mut ladder) = (Instant::now(), Ladder::new(Instant::now(), Coding::Av1));
    let mut look = |at: u32, kbit: u64, trip: Duration| {
        let signs = Signs {
            spare: kbit * 1000,
            trip,
            ..signs()
        };
        ladder.look(begin + at * 100 * MS, &signs)
    };
    for at in 0..300 {
        look(at, 270, 60 * MS).unwrap();
    }
    for (at, kbit) in (300..).zip([174, 96, 71, 58, 47, 36, 36, 46, 57, 68]) {
        let goal = look(at, kbit, 60 * MS).unwrap();
        assert!(goal.bits > 120_000, "{kbit}: {goal:?}");
    }
    for at in 310..330 {
        assert!(look(at, 68 + u64::from(at - 310) * 5, 60 * MS).is_ok());
    }
    // With a trip that grows it is the line.
    for at in 330..400 {
        let _ = look(at, 50, 400 * MS);
    }
    assert_eq!(look(400, 50, 400 * MS), Err(Rest::Narrow));
}
