//! Two ends over a simulated network, in simulated time.

use str0m_netem::{
    Bitrate as Rate, DataSize, Input as NetIn, LossModel, Netem, NetemConfig, Output as NetOut,
    Probability, RandomLoss,
};

use super::*;
use crate::voice::{Ear, FRAME, Packet, Plan, STEP, Speaker, tests::sing};

const ALL: [Coding; 3] = [Coding::Av1, Coding::H265, Coding::H264];

#[derive(Clone)]
struct Parcel {
    from: SocketAddr,
    to: SocketAddr,
    bytes: Vec<u8>,
}

impl AsRef<[u8]> for Parcel {
    fn as_ref(&self) -> &[u8] {
        &self.bytes
    }
}

struct End {
    wire: Box<Wire>,
    address: SocketAddr,
    /// What is on its way to this end.
    coming: Netem<Parcel>,
    wait: Instant,
    got: Vec<(Duration, Happens)>,
    sent: usize,
}

impl End {
    fn new(wire: Wire, address: &str, net: NetemConfig, now: Instant) -> Self {
        Self {
            wire: Box::new(wire),
            address: address.parse().unwrap(),
            coming: Netem::new(net),
            wait: now,
            got: Vec::new(),
            sent: 0,
        }
    }
}

struct Line {
    ends: [End; 2],
    begun: Instant,
    now: Instant,
}

impl Line {
    fn new(net: NetemConfig) -> Self {
        Self::over(net, net)
    }

    fn over(there: NetemConfig, back: NetemConfig) -> Self {
        Self::of(there, back, &ALL)
    }

    fn of(there: NetemConfig, back: NetemConfig, taker: &[Coding]) -> Self {
        let now = Instant::now();
        let (caller, letter) = Wire::call(now, &ALL).unwrap();
        let (taker, back_letter) = Wire::answer(now, taker, &letter).unwrap();
        assert!(letter.len() < MOST_LETTER, "{}", letter.len());
        assert!(back_letter.len() < MOST_LETTER, "{}", back_letter.len());
        let mut line = Self {
            ends: [
                End::new(caller, "192.168.1.2:50000", back.seed(1), now),
                End::new(taker, "192.168.1.3:50000", there.seed(2), now),
            ],
            begun: now,
            now,
        };
        line.ends[0].wire.settle(&back_letter).unwrap();
        for (own, other) in [(0, 1), (1, 0)] {
            let address = line.ends[own].address;
            let place = line.ends[own].wire.here(address, Place::Own).unwrap();
            assert!(line.ends[other].wire.there(&place), "{place}");
        }
        line.drain();
        line
    }

    /// The caller looks for another way, and the letters take `trip` each.
    fn again(&mut self, trip: Duration) {
        let letter = self.ends[0].wire.again().unwrap();
        assert!(letter.len() < MOST_LETTER, "{}", letter.len());
        self.drain();
        self.pass(trip);
        let back = self.ends[1].wire.again_too(&letter).unwrap();
        self.drain();
        self.pass(trip);
        self.ends[0].wire.settle(&back).unwrap();
        for (own, other) in [(0, 1), (1, 0)] {
            let address = self.ends[own].address;
            // The one who stayed has given its address before.
            if let Some(place) = self.ends[own].wire.here(address, Place::Own) {
                self.ends[other].wire.there(&place);
            }
        }
        self.drain();
    }

    fn talk(&mut self, time: Duration, at: &mut u64) -> [usize; 2] {
        let before = self.sounds();
        let until = self.now + time;
        while self.now < until {
            for own in 0..2 {
                let now = self.now;
                self.ends[own].wire.say(now, *at, &[0xf8, 1, 2, 3]).unwrap();
                self.drain();
            }
            *at += FRAME as u64;
            self.pass(Duration::from_millis(20));
        }
        let after = self.sounds();
        [after[0] - before[0], after[1] - before[1]]
    }

    fn sounds(&self) -> [usize; 2] {
        let count = |end: &End| {
            let sounds = end
                .got
                .iter()
                .filter(|(_, it)| matches!(it, Happens::Sound(_)));
            sounds.count()
        };
        [count(&self.ends[0]), count(&self.ends[1])]
    }

    fn drain(&mut self) {
        for own in 0..2 {
            loop {
                match self.ends[own].wire.poll().unwrap() {
                    Happens::Wait(until) => {
                        self.ends[own].wait = until;
                        break;
                    }
                    Happens::Send { from, to, bytes } => {
                        self.ends[own].sent += bytes.len();
                        let other = &self.ends[1 - own];
                        // Nobody is at home where somebody moved away.
                        if to != other.address || from != self.ends[own].address {
                            continue;
                        }
                        let other = &mut self.ends[1 - own];
                        let parcel = Parcel { from, to, bytes };
                        other.coming.handle_input(NetIn::Packet(self.now, parcel));
                    }
                    happens => {
                        let at = self.now - self.begun;
                        self.ends[own].got.push((at, happens));
                    }
                }
            }
        }
    }

    /// Lets `time` pass.
    fn pass(&mut self, time: Duration) {
        let until = self.now + time;
        loop {
            for own in 0..2 {
                let now = self.now;
                let end = &mut self.ends[own];
                end.coming.handle_input(NetIn::Timeout(now));
                let mut arrived = Vec::new();
                while let Some(NetOut::Packet(parcel)) = end.coming.poll_output() {
                    arrived.push(parcel);
                }
                if end.wait <= now {
                    end.wire.tick(now).unwrap();
                }
                self.drain();
                for parcel in arrived {
                    let wire = &mut self.ends[own].wire;
                    wire.hear(now, parcel.from, parcel.to, &parcel.bytes)
                        .unwrap();
                    self.drain();
                }
            }
            if self.now >= until {
                return;
            }
            let next = self
                .ends
                .iter()
                .flat_map(|end| [end.wait, end.coming.poll_timeout()])
                .min()
                .unwrap();
            self.now = next.max(self.now + Duration::from_micros(50)).min(until);
        }
    }

    fn up(&mut self) -> Duration {
        for _ in 0..500 {
            self.pass(Duration::from_millis(10));
            let both = self
                .ends
                .iter()
                .all(|end| end.got.iter().any(|(_, it)| matches!(it, Happens::Up)));
            if both {
                return self.now - self.begun;
            }
        }
        panic!("the two ends never found each other");
    }
}

fn net(ms: u64) -> NetemConfig {
    NetemConfig::new().latency(Duration::from_millis(ms))
}

fn losing(share: f32) -> LossModel {
    LossModel::Random(RandomLoss::new(Probability::new(share)))
}

#[test]
fn the_two_ends_find_each_other_and_agree_on_everything_both_can() {
    let mut line = Line::new(net(20));
    let time = line.up();
    assert!(time < Duration::from_millis(700), "{time:?}");
    for end in &mut line.ends {
        assert_eq!(end.wire.codings(), ALL);
    }
}

#[test]
fn only_what_both_can_is_agreed_on() {
    let mut line = Line::of(net(20), net(20), &[Coding::H265]);
    line.up();
    for end in &mut line.ends {
        assert_eq!(end.wire.codings(), [Coding::H265]);
    }
}

/// A quarter of a minute of a made-up voice from one end to the other.
fn talk(net: NetemConfig, plan: Plan) -> crate::voice::Account {
    let mut line = Line::new(net);
    line.up();
    let mut speaker = Speaker::new(plan).unwrap();
    line.ends[0].wire.repeat(plan.copies);
    let mut ear = Ear::new();
    let mut heard = 0;
    let mut out = [0.; STEP];
    for count in 0..750_u64 {
        let now = line.now;
        let packet = speaker.say(&sing(count)).unwrap().to_vec();
        line.ends[0]
            .wire
            .say(now, count * FRAME as u64, &packet)
            .unwrap();
        line.drain();
        for _ in 0..2 {
            line.pass(Duration::from_millis(10));
            let got = &line.ends[1].got;
            for (_, happens) in &got[heard..] {
                if let Happens::Sound(sound) = happens {
                    ear.take(Packet {
                        number: sound.number,
                        at: sound.at,
                        bytes: &sound.bytes,
                    });
                }
            }
            heard = got.len();
            ear.give(&mut out);
        }
    }
    ear.account()
}

const PLAN: Plan = Plan {
    bits: 32_000,
    loss: 0.,
    near: false,
    copies: false,
    sketch: 0,
};

#[test]
fn a_voice_crosses_a_line_that_loses_every_tenth_packet() {
    let bad = net(30).loss(losing(0.1));
    let heard = talk(
        bad,
        Plan {
            copies: true,
            ..PLAN
        },
    );
    assert!(heard.invented * 100 < heard.given, "{heard:?}");
    assert!(heard.waiting < 90, "{heard:?}");
}

/// So that the test above is about the copies.
#[test]
fn without_copies_such_a_line_is_heard() {
    let heard = talk(net(30).loss(losing(0.1)), PLAN);
    assert!(heard.invented * 20 > heard.given, "{heard:?}");
}

#[test]
fn a_picture_of_many_packets_arrives_whole() {
    let mut line = Line::new(net(20));
    line.up();
    // A key frame of AV1: a temporal delimiter, a sequence header and a frame.
    let mut picture = vec![0x12, 0x00, 0x0a, 0x0b];
    picture.extend([
        0x00, 0x00, 0x00, 0x24, 0xcf, 0x7f, 0x0d, 0xbf, 0xff, 0x30, 0x08,
    ]);
    let body: Vec<u8> = (0..90_000_u32).map(|i| (i * 31 % 251) as u8).collect();
    picture.push(0x32);
    let mut size = body.len();
    while size > 127 {
        picture.push(size as u8 | 0x80);
        size >>= 7;
    }
    picture.push(size as u8);
    picture.extend(&body);
    let now = line.now;
    line.ends[0]
        .wire
        .show(now, 1_000, Coding::Av1, &picture)
        .unwrap();
    line.drain();
    line.pass(Duration::from_secs(3));
    let films: Vec<_> = line.ends[1]
        .got
        .iter()
        .filter_map(|(_, it)| match it {
            Happens::Film(film) => Some(film),
            _ => None,
        })
        .collect();
    assert_eq!(films.len(), 1);
    assert_eq!(films[0].coding, Coding::Av1);
    assert!(films[0].bytes.windows(body.len()).any(|part| part == body));
}

#[test]
fn the_room_found_is_about_what_the_line_carries() {
    for kbit in [500, 2_000, 6_000] {
        let link = net(25).link(Rate::kbps(kbit), DataSize::kbytes(60));
        let mut line = Line::over(link, net(25));
        line.up();
        line.ends[0].wire.want(8_000_000);
        let mut room = FIRST_ROOM;
        let mut read = 0;
        for count in 0..900_u64 {
            for (_, happens) in &line.ends[0].got[read..] {
                if let Happens::Room(bits) = happens {
                    room = *bits;
                }
            }
            read = line.ends[0].got.len();
            let size = (room / 30 / 8) as usize;
            let mut picture = vec![0, 0, 0, 1, if count == 0 { 0x65 } else { 0x41 }];
            picture.resize(size.max(200), 0x55);
            let now = line.now;
            line.ends[0]
                .wire
                .show(now, count * 3_000, Coding::H264, &picture)
                .unwrap();
            line.drain();
            line.pass(Duration::from_micros(33_333));
        }
        let found = room / 1000;
        println!("{kbit} kbit/s: found {found}");
        assert!(
            found > kbit * 6 / 10 && found < kbit * 13 / 10,
            "{kbit}: {found}"
        );
    }
}

#[test]
fn a_letter_that_is_none_is_refused_and_never_breaks_anything() {
    let now = Instant::now();
    let (_, letter) = Wire::call(now, &ALL).unwrap();
    assert!(Wire::answer(now, &ALL, &"a".repeat(MOST_LETTER + 1)).is_err());
    assert!(Wire::answer(now, &ALL, "").is_err());
    let mut state = 7_u32;
    let mut roll = || {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (state >> 8) as usize
    };
    let mut taken = 0;
    for _ in 0..3_000 {
        let mut bytes = letter.clone().into_bytes();
        for _ in 0..=roll() % 4 {
            let at = roll() % bytes.len();
            match roll() % 4 {
                0 => bytes[at] = (32 + roll() % 95) as u8,
                1 => drop(bytes.drain(at..(at + roll() % 40).min(bytes.len()))),
                2 => bytes[at] = b'\n',
                _ => {
                    let part = bytes[at..(at + roll() % 60).min(bytes.len())].to_vec();
                    bytes.splice(at..at, part);
                }
            }
        }
        let Ok(text) = String::from_utf8(bytes) else {
            continue;
        };
        if let Ok((mut wire, _)) = Wire::answer(now, &ALL, &text) {
            taken += 1;
            for _ in 0..50 {
                if matches!(wire.poll(), Err(_) | Ok(Happens::Wait(_))) {
                    break;
                }
            }
        }
    }
    // Most of them are still letters, or this tried nothing.
    assert!(taken > 300, "{taken}");
}

#[test]
fn only_so_many_places_and_none_of_a_known_service() {
    let (mut wire, _) = Wire::call(Instant::now(), &[]).unwrap();
    let place = |port: u16| format!("candidate:1 1 udp 2130706431 10.0.0.9 {port} typ host");
    assert!(!wire.there(&place(53)));
    assert!(!wire.there(&place(1023)));
    assert!(!wire.there("candidate:1 1 tcp 2130706431 10.0.0.9 5000 typ host"));
    assert!(!wire.there(&"x".repeat(MOST_PLACE + 1)));
    let taken = (0..100).filter(|i| wire.there(&place(5_000 + i))).count();
    assert_eq!(taken, MOST_PLACES);
}

#[test]
fn bytes_from_strangers_change_nothing() {
    let mut line = Line::new(net(20));
    line.up();
    let (from, to) = ("203.0.113.9:4000".parse().unwrap(), line.ends[0].address);
    let mut state = 3_u32;
    for count in 0..20_000_usize {
        let bytes: Vec<u8> = (0..count % 200)
            .map(|_| {
                state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                (state >> 16) as u8
            })
            .collect();
        let now = line.now;
        let source = if count % 2 == 0 {
            from
        } else {
            line.ends[1].address
        };
        line.ends[0].wire.hear(now, source, to, &bytes).unwrap();
        line.drain();
    }
    line.pass(Duration::from_secs(8));
    let lost = |end: &End| {
        end.got
            .iter()
            .any(|(_, it)| matches!(it, Happens::Down | Happens::Over))
    };
    assert!(!line.ends.iter().any(lost));
}

#[test]
fn whoever_moves_to_another_network_is_found_again() {
    let mut line = Line::new(net(20));
    line.up();
    let mut at = 0;
    assert!(line.talk(Duration::from_secs(1), &mut at)[1] >= 48);
    line.ends[0].address = "10.20.30.40:41000".parse().unwrap();
    assert_eq!(line.talk(Duration::from_secs(1), &mut at), [0, 0]);
    let moved = line.now;
    line.again(Duration::from_millis(60));
    line.ends.iter_mut().for_each(|end| end.got.clear());
    line.begun = line.now;
    line.up();
    let took = line.now - moved;
    assert!(took < Duration::from_millis(600), "{took:?}");
    let heard = line.talk(Duration::from_secs(1), &mut at);
    assert!(heard.iter().all(|heard| *heard >= 48), "{heard:?}");
}

#[test]
fn looking_again_where_nothing_moved_loses_little() {
    let mut line = Line::new(net(20));
    line.up();
    let mut at = 0;
    line.talk(Duration::from_secs(1), &mut at);
    for _ in 0..3 {
        line.again(Duration::from_millis(40));
        line.ends.iter_mut().for_each(|end| end.got.clear());
        line.up();
        let heard = line.talk(Duration::from_secs(1), &mut at);
        assert!(heard.iter().all(|heard| *heard >= 48), "{heard:?}");
    }
}

#[test]
fn what_one_end_says_of_itself_arrives_with_its_voice() {
    let mut line = Line::over(net(20).loss(losing(0.2)), net(20));
    line.up();
    let mut at = 0;
    let note = Note {
        mute: true,
        film: true,
        run: 3,
        side: 240,
        pace: 30,
        late: 5,
    };
    line.ends[0].wire.note(note);
    line.talk(Duration::from_millis(300), &mut at);
    let notes = |end: &End| {
        let got = end.got.iter().filter_map(|(_, it)| match it {
            Happens::Note(note) => Some(*note),
            _ => None,
        });
        got.collect::<Vec<_>>()
    };
    assert_eq!(notes(&line.ends[1]).last(), Some(&note));
    assert_eq!(notes(&line.ends[0]).last(), Some(&Note::default()));
}

#[test]
fn a_letter_that_wants_more_than_a_call_is_none() {
    let now = Instant::now();
    let (_, letter) = Wire::call(now, &ALL).unwrap();
    let more = format!("{letter}m=application 9 UDP/DTLS/SCTP webrtc-datachannel\r\n");
    let answer = Wire::answer(now, &ALL, &more);
    assert!(matches!(answer, Err(Error::Letter)));
}
