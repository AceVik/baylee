//! Whole calls between two ends, over simulated networks and in simulated
//! time: letters, packets and sound.

#![expect(
    clippy::cast_precision_loss,
    reason = "a few seconds of sound, and shares of them"
)]

use str0m_netem::{Input as NetIn, LossModel, Netem, NetemConfig, Output as NetOut, RandomLoss};

use super::*;
use crate::voice::tests::sing;
use baylee_audio::denoise::Strength;

const ALL: [Coding; 3] = [Coding::Av1, Coding::H265, Coding::H264];
/// A letter's way through Central.
const TRIP: Duration = Duration::from_millis(80);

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

struct Side {
    talk: Talk,
    me: Device,
    address: SocketAddr,
    coming: Netem<Parcel>,
    wait: Instant,
    deeds: Vec<Deed>,
    heard: Vec<f32>,
    /// What the microphone hears, as a count of frames; silence at none.
    sings: Option<u64>,
}

struct Rig {
    sides: [Side; 2],
    now: Instant,
    post: Vec<(Instant, usize, Vec<u8>)>,
    steps: u64,
    /// Nothing reaches anybody, neither packets nor letters.
    cut: bool,
}

fn good() -> NetemConfig {
    NetemConfig::new().latency(Duration::from_millis(25))
}

impl Rig {
    fn new(net: NetemConfig) -> Self {
        let now = Instant::now();
        let side = |tag: u32, address: &str| Side {
            talk: {
                let mut talk = Talk::new(tag, &ALL);
                // The made-up voice is not one that the network knows.
                talk.treat(Treatment {
                    noise: Strength::Limited(0.0),
                    echo: false,
                    gain: 0.0,
                });
                talk
            },
            me: Device {
                tag,
                id: format!("device-{tag}"),
            },
            address: address.parse().unwrap(),
            coming: Netem::new(net.seed(u64::from(tag))),
            wait: now,
            deeds: Vec::new(),
            heard: Vec::new(),
            sings: Some(0),
        };
        Self {
            sides: [side(1, "192.168.1.2:50000"), side(2, "192.168.1.3:50000")],
            now,
            post: Vec::new(),
            steps: 0,
            cut: false,
        }
    }

    fn ring(&mut self, own: usize) {
        let with = vec![self.sides[1 - own].me.clone()];
        let id = Uuid::from_u128(0x0190_0000_0000_7000_8000_0000_0000_0000 + own as u128);
        assert!(self.sides[own].talk.ring(self.now, id, with, false));
        self.drain(own);
    }

    fn take(&mut self, own: usize) {
        assert!(self.sides[own].talk.take(self.now));
        self.drain(own);
    }

    /// Does what one end asks for, until it waits.
    fn drain(&mut self, own: usize) {
        let now = self.now;
        loop {
            match self.sides[own].talk.poll(now) {
                Deed::Wait(until) => {
                    self.sides[own].wait = until;
                    return;
                }
                Deed::Places => {
                    let here = (self.sides[own].address, Place::Own);
                    self.sides[own].talk.here(&[here]);
                }
                Deed::Tell { to, letter } => {
                    assert!(to.iter().all(|one| *one == self.sides[1 - own].me));
                    self.post.push((now + TRIP, 1 - own, letter));
                }
                Deed::Send { from, to, bytes } => {
                    let there = self.sides[own].address == from && !self.cut;
                    let other = &mut self.sides[1 - own];
                    if there && other.address == to {
                        let parcel = Parcel { from, to, bytes };
                        other.coming.handle_input(NetIn::Packet(now, parcel));
                    }
                }
                deed => self.sides[own].deeds.push(deed),
            }
        }
    }

    /// Lets time pass, with a microphone and a loudspeaker at both ends.
    fn pass(&mut self, time: Duration) {
        let until = self.now + time;
        while self.now < until {
            let step = self.now + Duration::from_millis(10);
            self.carry(step);
            self.now = step;
            for own in 0..2 {
                let side = &mut self.sides[own];
                let mut frame = [0.0; STEP];
                if let Some(count) = side.sings {
                    let whole = sing(count + self.steps / 2);
                    frame.copy_from_slice(&whole.as_chunks::<STEP>().0[(self.steps % 2) as usize]);
                }
                side.talk.say(step, &mut frame, &[0.0; STEP]);
                let mut out = [0.0; STEP];
                side.talk.give(&mut out);
                side.heard.extend(out);
                self.drain(own);
            }
            self.steps += 1;
        }
    }

    fn carry(&mut self, until: Instant) {
        loop {
            let now = self.now;
            for own in 0..2 {
                let side = &mut self.sides[own];
                side.coming.handle_input(NetIn::Timeout(now));
                let mut arrived = Vec::new();
                while let Some(NetOut::Packet(parcel)) = side.coming.poll_output() {
                    arrived.push(parcel);
                }
                if side.wait <= now {
                    side.talk.tick(now);
                    self.drain(own);
                }
                for parcel in arrived {
                    let talk = &mut self.sides[own].talk;
                    talk.packet(now, parcel.from, parcel.to, &parcel.bytes);
                    self.drain(own);
                }
            }
            let due: Vec<_> = self.post.extract_if(.., |(at, ..)| *at <= now).collect();
            for (_, to, letter) in due {
                if !self.cut {
                    let from = self.sides[1 - to].me.clone();
                    self.sides[to].talk.letter(now, &from, &letter);
                    self.drain(to);
                }
            }
            if now >= until {
                return;
            }
            let sides = self.sides.iter();
            let next = sides
                .flat_map(|side| [side.wait, side.coming.poll_timeout()])
                .chain(self.post.iter().map(|(at, ..)| *at))
                .min()
                .unwrap();
            self.now = next.max(now + Duration::from_micros(50)).min(until);
        }
    }

    fn has(&self, own: usize, deed: impl Fn(&Deed) -> bool) -> bool {
        self.sides[own].deeds.iter().any(deed)
    }

    /// Rings, takes it after a second, and talks until both hear each other.
    fn connected(net: NetemConfig) -> (Self, Duration) {
        let mut rig = Self::new(net);
        rig.ring(0);
        rig.pass(Duration::from_secs(1));
        assert!(rig.has(0, |deed| matches!(deed, Deed::Reached)));
        assert!(rig.has(1, |deed| matches!(
            deed,
            Deed::Ringing {
                tag: 1,
                film: false
            }
        )));
        rig.take(1);
        let begun = rig.now;
        while !(0..2).all(|own| rig.talks(own)) {
            rig.pass(Duration::from_millis(10));
            assert!(rig.now - begun < Duration::from_secs(8), "never connected");
        }
        let took = rig.now - begun;
        (rig, took)
    }

    fn talks(&self, own: usize) -> bool {
        let stages = self.sides[own].deeds.iter().rev();
        let last = stages.into_iter().find_map(|deed| match deed {
            Deed::Stage(stage) => Some(*stage),
            _ => None,
        });
        last == Some(Some(Stage::Talking))
    }

    /// How loud each side heard the other in the last `seconds`.
    fn loud(&self, seconds: usize) -> [f32; 2] {
        [0, 1].map(|own| {
            let heard = &self.sides[own].heard;
            let last = &heard[heard.len() - seconds * 48_000..];
            (last.iter().map(|x| x * x).sum::<f32>() / last.len() as f32).sqrt()
        })
    }
}

#[test]
fn a_call_is_taken_and_both_hear_each_other() {
    let (mut rig, took) = Rig::connected(good());
    assert!(took < Duration::from_millis(350), "{took:?}");
    rig.pass(Duration::from_secs(5));
    for loud in rig.loud(3) {
        assert!((0.05..0.35).contains(&loud), "{loud}");
    }
    let state = rig.sides[0].talk.state().unwrap();
    assert!(state.health.trip.unwrap() < Duration::from_millis(120));
    assert!(state.room > 150_000, "{}", state.room);
    rig.sides[0].talk.leave(rig.now);
    rig.drain(0);
    rig.pass(Duration::from_millis(500));
    for own in 0..2 {
        assert!(rig.has(own, |deed| matches!(deed, Deed::Over(End::HungUp))));
        assert!(rig.sides[own].talk.state().is_none());
    }
    assert!(!rig.has(0, |deed| matches!(deed, Deed::Missed { .. })));
    // And nothing stays behind for the next one.
    rig.pass(Duration::from_secs(1));
    assert_eq!(rig.loud(1), [0.0; 2]);
}

#[test]
fn no_address_is_named_before_the_call_is_taken() {
    let mut rig = Rig::new(good());
    rig.ring(0);
    rig.pass(Duration::from_secs(2));
    assert!(rig.sides[1].talk.line.is_none());
    assert!(!rig.has(1, |deed| matches!(deed, Deed::Places)));
    rig.sides[1].talk.leave(rig.now);
    rig.drain(1);
    rig.pass(Duration::from_secs(1));
    assert!(rig.has(0, |deed| matches!(deed, Deed::Over(End::Declined))));
}

#[test]
fn a_bad_line_is_hardly_heard() {
    let bad = good().loss(LossModel::Random(RandomLoss::new(
        str0m_netem::Probability::new(0.12),
    )));
    let (mut rig, _) = Rig::connected(bad);
    rig.pass(Duration::from_secs(8));
    assert!(rig.sides[0].talk.line.as_ref().unwrap().plan.copies);
    let before = rig.sides[1].talk.state().unwrap().voice;
    rig.pass(Duration::from_secs(10));
    let after = rig.sides[1].talk.state().unwrap().voice;
    let invented = after.invented - before.invented;
    let given = after.given - before.given;
    assert!(
        (invented as f64) < given as f64 * 0.02,
        "{invented} of {given}"
    );
}

#[test]
fn what_goes_missing_is_counted_and_told() {
    let net = good().loss(LossModel::Random(RandomLoss::new(
        str0m_netem::Probability::new(0.15),
    )));
    let (mut rig, _) = Rig::connected(net);
    rig.pass(Duration::from_secs(3));
    let mut all = 0.;
    for _ in 0..30 {
        rig.pass(Duration::from_secs(1));
        all += f32::from(rig.sides[0].talk.state().unwrap().theirs.lost) / 255. / 30.;
    }
    assert!((0.11..0.19).contains(&all), "{all}");
    let (mut rig, _) = Rig::connected(good());
    rig.pass(Duration::from_secs(5));
    let state = rig.sides[0].talk.state().unwrap();
    assert_eq!((state.theirs.lost, state.theirs.run), (0, 0));
    assert_eq!(state.health.loss, Some(0.));
}

#[test]
fn a_line_that_drops_out_again_and_again_is_still_talked_over() {
    // A sixth of everything goes missing, six in a row and more.
    let net = good()
        .jitter(Duration::from_millis(15))
        .loss(LossModel::GilbertElliot(
            str0m_netem::GilbertElliot::new()
                .good_duration(40.)
                .bad_duration(6.)
                .loss_in_bad(str0m_netem::Probability::new(0.8)),
        ));
    let (mut rig, _) = Rig::connected(net);
    rig.pass(Duration::from_secs(8));
    let before = [0, 1].map(|own| rig.sides[own].talk.state().unwrap().voice);
    rig.pass(Duration::from_secs(60));
    let after = [0, 1].map(|own| rig.sides[own].talk.state().unwrap().voice);
    let gaps: u64 = (0..2).map(|own| after[own].gaps - before[own].gaps).sum();
    assert!(gaps <= 20, "{gaps} gaps in two minutes of voice");
}

#[test]
fn a_packet_lost_now_and_then_is_never_heard() {
    // A good wireless line: nothing for a while, and then one.
    let net = good()
        .jitter(Duration::from_millis(6))
        .loss(LossModel::Random(RandomLoss::new(
            str0m_netem::Probability::new(0.01),
        )));
    let (mut rig, _) = Rig::connected(net);
    rig.pass(Duration::from_secs(8));
    let voices = |rig: &Rig| [0, 1].map(|own| rig.sides[own].talk.state().unwrap().voice);
    let before = voices(&rig);
    rig.pass(Duration::from_secs(50));
    for (before, after) in before.iter().zip(voices(&rig)) {
        assert!(after.given > before.given + 2_000_000);
        assert_eq!(after.invented, before.invented);
    }
}

#[test]
fn a_muted_microphone_says_so_and_sends_nothing_of_the_voice() {
    let (mut rig, _) = Rig::connected(good());
    rig.pass(Duration::from_secs(2));
    rig.sides[0].talk.mute(true);
    rig.drain(0);
    rig.pass(Duration::from_secs(2));
    assert!(rig.sides[1].talk.state().unwrap().theirs.mute);
    rig.pass(Duration::from_secs(1));
    let [here, there] = rig.loud(1);
    assert!(there < 0.001 && here > 0.05, "{here} {there}");
}

#[test]
fn who_moves_to_another_network_is_heard_again_soon() {
    for own in 0..2 {
        let (mut rig, _) = Rig::connected(good());
        rig.pass(Duration::from_secs(3));
        rig.sides[own].address = "10.0.0.7:40000".parse().unwrap();
        let now = rig.now;
        rig.sides[own].talk.moved(now);
        rig.drain(own);
        rig.pass(Duration::from_millis(50));
        while !(0..2).all(|side| rig.talks(side)) {
            rig.pass(Duration::from_millis(10));
            assert!(rig.now - now < Duration::from_secs(3), "{own} stays away");
        }
        rig.pass(Duration::from_secs(3));
        for loud in rig.loud(1) {
            assert!(
                loud > 0.05,
                "{own}: {:?} {:?} {:?}",
                rig.loud(1),
                rig.sides[0].talk.state(),
                rig.sides[1].talk.state()
            );
        }
    }
}

#[test]
fn a_line_that_never_comes_back_ends_the_call() {
    let (mut rig, _) = Rig::connected(good());
    rig.pass(Duration::from_secs(2));
    rig.cut = true;
    rig.pass(Duration::from_secs(45));
    for own in 0..2 {
        assert!(
            rig.has(own, |deed| matches!(deed, Deed::Over(End::Lost))),
            "{own} {:?}",
            rig.sides[own].deeds
        );
    }
}

#[test]
fn a_way_that_stands_still_for_a_moment_goes_on() {
    let (mut rig, _) = Rig::connected(good());
    rig.pass(Duration::from_secs(2));
    rig.cut = true;
    rig.pass(Duration::from_secs(4));
    assert!(!rig.talks(0) && !rig.talks(1));
    rig.cut = false;
    rig.pass(Duration::from_secs(4));
    assert!(rig.talks(0) && rig.talks(1));
    for loud in rig.loud(1) {
        assert!(loud > 0.05, "{loud}");
    }
}

#[test]
fn two_who_call_each_other_at_once_are_in_one_call() {
    let mut rig = Rig::new(good());
    rig.ring(0);
    rig.ring(1);
    rig.pass(Duration::from_secs(2));
    assert!((0..2).all(|own| rig.talks(own)));
    rig.pass(Duration::from_secs(2));
    for loud in rig.loud(1) {
        assert!(loud > 0.05, "{loud}");
    }
}

/// Sends the camera's pictures of `seconds`, as large as the line has room
/// for. A picture that stands for itself is sent when one is asked for.
fn film(rig: &mut Rig, seconds: u64, most: u64) {
    rig.sides[0].talk.film(Some(most));
    let mut fresh = true;
    for count in 0..seconds * 30 {
        let asked = |deed: &Deed| matches!(deed, Deed::Fresh);
        fresh |= rig.sides[0]
            .deeds
            .extract_if(.., |deed| asked(deed))
            .count()
            > 0;
        let spare = rig.sides[0].talk.state().unwrap().spare.min(most);
        let mut picture = vec![0, 0, 0, 1, if fresh { 0x65 } else { 0x41 }];
        picture.resize((spare / 30 / 8).max(200) as usize, 0x55);
        let now = rig.now;
        let talk = &mut rig.sides[0].talk;
        fresh &= !talk.show(now, count * 3_000, Coding::H264, &picture);
        rig.drain(0);
        rig.pass(Duration::from_millis(30));
        rig.pass(Duration::from_millis(if count % 3 == 0 { 10 } else { 0 }));
        // Whoever watches asks when a picture is missing.
        let watcher = &mut rig.sides[1];
        let holes = watcher.deeds.iter().rev().take(4);
        if holes
            .into_iter()
            .any(|deed| matches!(deed, Deed::Film(film) if !film.follows && !film.fresh))
        {
            watcher.talk.ask_fresh();
            rig.drain(1);
        }
    }
}

fn films(rig: &Rig) -> Vec<&Film> {
    let deeds = rig.sides[1].deeds.iter();
    deeds
        .filter_map(|deed| match deed {
            Deed::Film(film) => Some(film),
            _ => None,
        })
        .collect()
}

#[test]
fn pictures_go_beside_the_voice_and_take_what_it_leaves() {
    let (mut rig, _) = Rig::connected(good());
    let picture = [0, 0, 0, 1, 0x65, 1, 2, 3];
    let now = rig.now;
    let shown = rig.sides[0].talk.show(now, 0, Coding::H264, &picture);
    assert!(!shown, "the camera is off");
    assert_eq!(rig.sides[0].talk.codings(), ALL);

    film(&mut rig, 8, 2_000_000);
    let state = rig.sides[0].talk.state().unwrap();
    assert!(
        state.spare + 60_000 < state.room && state.spare > 1_500_000,
        "{state:?}"
    );
    assert!(rig.sides[1].talk.state().unwrap().theirs.film);
    let seen = films(&rig);
    assert!(seen.len() >= 8 * 30 - 3, "{}", seen.len());
    assert!(seen.iter().all(|film| film.follows) && seen[0].fresh);
    for loud in rig.loud(3) {
        assert!((0.05..0.35).contains(&loud), "{loud}");
    }

    rig.sides[0].talk.film(None);
    rig.pass(Duration::from_secs(1));
    assert!(!rig.sides[1].talk.state().unwrap().theirs.film);
}

#[test]
fn a_bad_line_still_shows_nearly_every_picture() {
    let loss = RandomLoss::new(str0m_netem::Probability::new(0.05));
    let (mut rig, _) = Rig::connected(good().loss(LossModel::Random(loss)));
    film(&mut rig, 10, 1_500_000);
    let seen = films(&rig);
    let whole = seen
        .iter()
        .filter(|film| film.follows || film.fresh)
        .count();
    println!("{} of 300 came, {whole} could be shown", seen.len());
    assert!(whole >= 285, "{whole} of 300");
}
