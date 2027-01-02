//! The ladder over the real line, whose guess of the room is the library's:
//! two ends over a simulated network, in simulated time.

use std::time::Duration;

use str0m_netem::{Bitrate as Rate, DataSize, LossModel, NetemConfig, Probability, RandomLoss};

use super::ladder::{Goal, Ladder, Signs};
use crate::{
    voice::FRAME,
    wire::{Coding, FIRST_ROOM, Happens, Note, tests::Line},
};

/// What a voice takes, as [`crate::talk`] leaves it out.
const VOICE: u64 = 190_000;
const STEP: u64 = 20;

/// What came of a call.
#[derive(Default)]
struct Call {
    /// When the size changed, in milliseconds, and to what.
    turns: Vec<(u64, Option<u32>)>,
    /// What was there every 20 ms.
    sides: Vec<Option<u32>>,
    bits: Vec<u32>,
    /// How long each picture took, in milliseconds, and when it came.
    took: Vec<u64>,
    came: Vec<u64>,
    left_out: usize,
    sent: usize,
}

impl Call {
    fn share(&self, second: u64, side: u32) -> f64 {
        let sides = &self.sides[(second * 1000 / STEP) as usize..];
        sides.iter().filter(|now| **now >= Some(side)).count() as f64 / sides.len() as f64
    }

    /// Bits a second in the second half.
    fn mean(&self) -> u64 {
        let late = &self.bits[self.bits.len() / 2..];
        late.iter().map(|bits| u64::from(*bits)).sum::<u64>() / late.len() as u64
    }

    fn later(&self, second: u64) -> usize {
        self.turns
            .iter()
            .filter(|turn| turn.0 >= second * 1000)
            .count()
    }

    fn took(&self, percent: usize) -> u64 {
        let mut took = self.took.clone();
        took.sort_unstable();
        took[(took.len() - 1) * percent / 100]
    }

    /// The times without a new picture that are longer than this.
    fn stood(&self, ms: u64) -> usize {
        self.came
            .windows(2)
            .filter(|two| two[1] > two[0] + ms)
            .count()
    }

    fn say(&self, name: &str) {
        println!(
            "{name}: {} of {} left out, took {}/{}/{} ms, stood {} times, {:?}",
            self.left_out,
            self.left_out + self.sent,
            self.took(50),
            self.took(95),
            self.took(99),
            self.stood(150),
            self.turns,
        );
    }
}

/// What the line is like: bits a second and the way in milliseconds, or
/// nothing at all.
#[derive(Clone, Copy, PartialEq)]
struct Net {
    bits: u64,
    ms: u64,
    /// How much longer or shorter a packet may take, and how many get lost.
    jitter: u64,
    loss: f32,
}

const fn net(kbit: u64) -> Net {
    Net {
        bits: kbit * 1000,
        ms: 25,
        jitter: 0,
        loss: 0.,
    }
}

fn config(net: Net) -> NetemConfig {
    let Net {
        bits,
        ms,
        jitter,
        loss,
    } = net;
    // What a router keeps before it throws away.
    let holds = (bits / 8 * 3 / 10).max(30_000) as usize;
    NetemConfig::new()
        .latency(Duration::from_millis(ms))
        .jitter(Duration::from_millis(jitter))
        .loss(LossModel::Random(RandomLoss::new(Probability::new(loss))))
        .link(Rate::from(bits), DataSize::from(holds))
        .seed(7)
}

fn call(seconds: u64, line: impl Fn(u64) -> Option<Net>) -> Call {
    weighing(seconds, line, 1.)
}

/// The same with pictures that need only such a share of what they may weigh.
fn weighing(seconds: u64, line: impl Fn(u64) -> Option<Net>, share: f64) -> Call {
    let first = line(0).unwrap();
    let mut wires = Line::over(
        config(first),
        NetemConfig::new().latency(Duration::from_millis(first.ms)),
    );
    wires.up();
    let begin = wires.now;
    let mut ladder = Ladder::new(begin, Coding::Av1);
    let mut signs = Signs {
        spare: FIRST_ROOM - VOICE,
        loss: 0.,
        trip: Duration::from_millis(2 * first.ms),
        busy: Duration::from_millis(5),
        camera: (1920, 1080),
        pace: 30,
        most: 3840,
        theirs: Note {
            side: 120,
            pace: 30,
            ..Note::default()
        },
    };
    let (mut call, mut was) = (Call::default(), Some(first));
    let (mut read, mut side, mut due) = ([0, 0], None, 0);
    for at in (0..seconds * 1000).step_by(STEP as usize) {
        let now = wires.now;
        let is = line(at);
        if is != was {
            wires.hold(is.is_none());
            if let Some(is) = is {
                wires.ends[1].coming.set_config(config(is));
            }
            was = is;
        }
        for (_, happens) in &wires.ends[0].got[read[0]..] {
            match happens {
                Happens::Room(bits) => {
                    signs.spare = bits.saturating_sub(VOICE);
                }
                Happens::Health(health) => {
                    signs.trip = health.trip.unwrap_or(signs.trip);
                    signs.loss = health.loss.unwrap_or_default();
                }
                _ => {}
            }
        }
        for (_, happens) in &wires.ends[1].got[read[1]..] {
            if let Happens::Film(film) = happens {
                call.took.push(at.saturating_sub(film.at / 90));
                call.came.push(at);
            }
        }
        read = [0, 1].map(|end| wires.ends[end].got.len());

        let goal = ladder.look(now, &signs).ok();
        let wanted = goal.map(|goal| goal.side);
        let big = wanted != side || at == 0;
        if big {
            call.turns.push((at, wanted));
        }
        side = wanted;
        call.sides.push(side);
        for end in &mut wires.ends {
            let voice = [0x78; 100];
            end.wire.say(now, at / STEP * FRAME as u64, &voice).unwrap();
        }
        if let Some(Goal { rate, bits, .. }) = goal
            && at * u64::from(rate) >= due * 1000
        {
            due = (due + 1).max(at * u64::from(rate) / 1000);
            if ladder.turn(now) {
                let uneven = 0.8 + 0.4 * ((at * 7919) % 101) as f64 / 101.;
                let times = if big { 2. } else { uneven };
                let size = f64::from(bits) / f64::from(rate) / 8. * times * share;
                let mut picture = vec![0, 0, 0, 1, if big { 0x65 } else { 0x41 }];
                picture.resize((size as usize).max(200), 0x55);
                ladder.sent(now, picture.len());
                wires.ends[0]
                    .wire
                    .show(now, at * 90, Coding::H264, &picture)
                    .unwrap();
                call.sent += 1;
                call.bits.push(bits);
            } else {
                call.left_out += 1;
            }
        }
        wires.ends[0].wire.want(VOICE + ladder.wants(&signs));
        wires.drain();
        wires.pass(Duration::from_millis(STEP));
    }
    call
}

/// Every second another room, as phones on their way have it.
fn phone(seed: u64) -> Vec<Net> {
    let mut seed = seed * 104_729;
    let mut noise = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 11) as f64 / (1_u64 << 53) as f64
    };
    let mut kbit = 3000_f64;
    (0..150)
        .map(|_| {
            kbit = (kbit * (0.5 * (noise() - 0.5)).exp()).clamp(150., 12_000.);
            Net {
                ms: 35,
                jitter: 10,
                ..net(kbit as u64)
            }
        })
        .collect()
}

#[test]
fn a_steady_line_is_used_without_filling_it_up() {
    for (kbit, side, least) in [(400, 640, 150), (1_500, 1280, 1_000), (4_000, 1920, 2_600)] {
        let call = call(90, |_| Some(net(kbit)));
        call.say(&format!("{kbit} kbit/s"));
        assert_eq!(call.later(30), 0);
        assert!(call.share(30, side) > 0.99);
        // The way takes 25 ms, and looks are 20 ms apart. The library's guess
        // alone has pictures wait half a second here.
        assert!(call.took(50) <= 80 && call.took(99) <= 300);
        assert_eq!(call.stood(200), 0);
        assert!(call.mean() > least * 1000, "{}", call.mean());
    }
}

#[test]
fn a_scene_that_needs_little_keeps_its_size() {
    // Somebody who hardly moves in front of a plain wall.
    for share in [0.5, 0.2, 0.05] {
        let call = weighing(180, |_| Some(net(4_000)), share);
        call.say(&format!("{share} of what they may weigh"));
        assert_eq!(call.later(30), 0, "{share}");
        assert!(call.share(30, 1920) > 0.99, "{share}");
    }
}

#[test]
fn wifi_that_falls_silent_changes_no_size() {
    let call = call(120, |at| {
        (at < 20_000 || at % 12_000 > 500).then_some(net(6_000))
    });
    call.say("silent for half a second every 12 s");
    assert_eq!(call.later(15), 0);
    assert!(call.share(15, 1920) > 0.99);
}

#[test]
fn a_line_that_gets_narrow_is_empty_again_within_seconds() {
    let call = call(90, |at| Some(net(if at < 30_000 { 4_000 } else { 700 })));
    call.say("4 to 0.7 Mbit/s");
    let late = |after: u64| {
        let took = call.came.iter().zip(&call.took);
        let took = took.filter(|(at, _)| **at > after).map(|(_, took)| *took);
        took.max().unwrap()
    };
    assert!(late(30_000) > 1000, "so that there is something to do");
    assert!(late(38_000) < 400, "{}", late(38_000));
    assert!(call.later(37) <= 1);
    assert!((Some(640)..=Some(960)).contains(call.sides.last().unwrap()));
    // Of the 510 kbit/s that the voice leaves. Who comes back slowly after the
    // line was emptied gets no 200 for a minute.
    assert!(call.mean() > 400_000, "{}", call.mean());
}

#[test]
fn a_line_that_gets_wide_is_tried_soon() {
    let call = call(120, |at| Some(net(if at < 30_000 { 700 } else { 5_000 })));
    call.say("0.7 to 5 Mbit/s");
    assert!(call.share(80, 1920) > 0.99);
    assert!(call.took(99) < 200);
}

#[test]
fn neither_loss_nor_jitter_swings_the_picture() {
    for (jitter, loss) in [(30, 0.), (10, 0.05), (30, 0.1)] {
        let line = Net {
            ms: 40,
            jitter,
            loss,
            ..net(3_000)
        };
        let call = call(90, |_| Some(line));
        call.say(&format!("{jitter} ms more or less, {loss} lost"));
        assert!(call.later(30) <= 1);
        assert!(call.share(30, 1280) > 0.99);
        // What is lost again when it is sent again makes the last of them.
        assert!(call.took(95) < 450 && call.took(99) < 800);
    }
}

#[test]
fn a_phone_on_its_way_and_a_line_that_wobbles_are_not_followed_all_the_time() {
    let wobble = call(120, |at| {
        Some(net(if at / 5_000 % 2 == 0 { 3_000 } else { 1_200 }))
    });
    wobble.say("3 and 1.2 Mbit/s in turn");
    assert!(wobble.later(20) <= 2);
    for seed in [1, 2] {
        let trace = phone(seed);
        let call = call(150, |at| Some(trace[at as usize / 1000]));
        call.say(&format!("phone {seed}"));
        assert!(call.later(15) <= 5);
        assert!(call.took(95) < 400);
    }
}

/// Small pictures are one packet each, so that one is missing as a whole when
/// it is lost. Those behind it wait for it, but not for long.
#[test]
fn what_is_lost_does_not_hold_up_the_rest_for_long() {
    for (ms, jitter, loss) in [(30, 10, 0.1), (80, 20, 0.05)] {
        let line = Net {
            ms,
            jitter,
            loss,
            ..net(5_000)
        };
        let back = NetemConfig::new().latency(Duration::from_millis(ms));
        let mut wires = Line::over(config(line), back);
        wires.up();
        let count = 1800;
        for number in 0..count * 2 {
            let now = wires.now;
            for end in &mut wires.ends {
                let at = number * FRAME as u64;
                end.wire.say(now, at, &[0x78; 100]).unwrap();
            }
            // 25 a second.
            if number % 2 == 0 {
                let mut picture = vec![0, 0, 0, 1, 0x41];
                picture.resize(900, 0x55);
                // Each says when it was sent.
                let at = number * STEP * 90;
                let wire = &mut wires.ends[0].wire;
                wire.show(now, at, Coding::H264, &picture).unwrap();
            }
            wires.drain();
            wires.pass(Duration::from_millis(STEP));
        }
        let took = wires.ends[1].got.iter().filter_map(|(when, it)| match it {
            Happens::Film(film) => Some(when.saturating_sub(Duration::from_millis(film.at / 90))),
            _ => None,
        });
        let quickest = took.clone().min().unwrap();
        let mut took: Vec<_> = took
            .map(|took| took.saturating_sub(quickest).as_millis())
            .collect();
        took.sort_unstable();
        let last = took[took.len() * 99 / 100];
        println!("{ms} ms: {} of {count}, {last} ms", took.len());
        assert!(took.len() as u64 > count * 97 / 100, "{}", took.len());
        assert!(last < 350, "{last}");
    }
}
