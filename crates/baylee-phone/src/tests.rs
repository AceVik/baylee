//! Two phones on this machine, over its real sockets and in real time, with
//! devices made up of a thread each.

#![expect(clippy::cast_precision_loss, reason = "a few seconds of sound")]

use std::f32::consts::TAU;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use baylee_audio::denoise::Strength;
use baylee_call::ring::{Device, End, Stage};
use baylee_call::voice::Treatment;
use baylee_call::wire::Coding;
use uuid::Uuid;

use super::*;
use crate::sound::{Devices, Heard, Played, Sound, Wish};

mod relay;

const RATE: u32 = 48_000;
const BLOCK: usize = 480;

/// A microphone somebody hums into, and a loudspeaker that remembers.
struct Made {
    pitch: f32,
    played: Arc<Mutex<Vec<f32>>>,
    over: Option<Arc<AtomicBool>>,
}

impl Sound for Made {
    fn open(&mut self, _: &Wish) -> Devices {
        self.close();
        let began = Instant::now();
        let heard = Arc::new(Heard::new(RATE, began));
        let played = Arc::new(Played::new(RATE, began));
        let over = Arc::new(AtomicBool::new(false));
        self.over = Some(over.clone());
        let (to, from, kept, pitch) = (
            heard.clone(),
            played.clone(),
            self.played.clone(),
            self.pitch,
        );
        std::thread::spawn(move || {
            // As the system lets a real device's.
            crate::first::go();
            let mut at = 0u32;
            while !over.load(Ordering::Relaxed) {
                let due = began + Duration::from_millis(u64::from(at) * 10);
                std::thread::sleep(due.saturating_duration_since(Instant::now()));
                let begin = at as usize * BLOCK;
                to.take((begin..begin + BLOCK).map(|at| {
                    let time = at as f32 / RATE as f32;
                    // It swells, as a voice does, so that nothing takes it
                    // for a noise.
                    let swell = 0.5 + 0.5 * (time * 3.0 * TAU).sin();
                    (1..6u8)
                        .map(|k| (time * pitch * f32::from(k) * TAU).sin() / f32::from(k))
                        .sum::<f32>()
                        * swell
                        * 0.15
                }));
                let mut kept = kept.lock().unwrap();
                from.give(BLOCK, |sample| kept.push(sample));
                at += 1;
            }
        });
        Devices {
            heard: Some(heard),
            played: Some(played),
        }
    }

    fn stands(&mut self, _: &Wish) -> bool {
        self.over.is_some()
    }

    fn close(&mut self) {
        if let Some(over) = self.over.take() {
            over.store(true, Ordering::Relaxed);
        }
    }
}

impl Drop for Made {
    fn drop(&mut self) {
        self.close();
    }
}

struct Side {
    phone: Phone,
    me: Device,
    played: Arc<Mutex<Vec<f32>>>,
    stage: Option<Stage>,
    over: Option<End>,
    rings: bool,
}

fn side(tag: u32, pitch: f32) -> Side {
    let played = Arc::<Mutex<Vec<f32>>>::default();
    let kept = played.clone();
    let sound = move || Made {
        pitch,
        played: kept,
        over: None,
    };
    let phone = Phone::new(tag, &[Coding::H264], sound, || {}).unwrap();
    phone.order(Order::Treat(Treatment {
        echo: false,
        noise: Strength::Limited(0.0),
        gain: 0.0,
    }));
    Side {
        phone,
        me: Device {
            tag,
            id: format!("device-{tag}"),
        },
        played,
        stage: None,
        over: None,
        rings: false,
    }
}

/// Carries the letters until something is so, or for so long.
fn carry(
    sides: &mut [Side; 2],
    relay: Option<&relay::Made>,
    long: Duration,
    so: impl Fn(&[Side; 2]) -> bool,
) -> bool {
    let until = Instant::now() + long;
    while Instant::now() < until {
        for own in 0..2 {
            while let Some(news) = sides[own].phone.news() {
                match news {
                    News::Tell { letter, .. } => {
                        let from = sides[own].me.clone();
                        sides[1 - own].phone.order(Order::Letter { from, letter });
                    }
                    News::Stage(stage) => sides[own].stage = stage,
                    News::Over(end) => sides[own].over = Some(end),
                    News::Ringing { .. } => sides[own].rings = true,
                    News::Way(call) => {
                        if let Some(relay) = relay {
                            sides[own].phone.order(relay.way(own, call));
                        }
                    }
                    News::Reached | News::Missed { .. } => {}
                }
            }
        }
        if so(sides) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    false
}

/// How much of a sound is the voice with this pitch: its five tones, of which
/// the lowest alone holds two thirds. The sound is looked at piece by piece, as
/// the ear may stretch it a little.
fn voice(sound: &[f32], pitch: f32) -> f32 {
    let (mut found, mut all) = (0.0, 1e-9);
    for piece in sound.chunks(4800) {
        all += piece.iter().map(|sample| sample * sample).sum::<f32>();
        for tone in 1..6u8 {
            let (mut a, mut b) = (0.0, 0.0);
            for (at, sample) in piece.iter().enumerate() {
                let turns = at as f32 / RATE as f32 * pitch * f32::from(tone);
                let (sin, cos) = (turns * TAU).sin_cos();
                a += sample * sin;
                b += sample * cos;
            }
            found += (a * a + b * b) * 2.0 / piece.len() as f32;
        }
    }
    found / all
}

/// One rings, the other takes, both hear each other, and one hangs up.
fn talk(sides: &mut [Side; 2], relay: Option<&relay::Made>) {
    sides[0].phone.order(Order::Ring {
        id: Uuid::from_u128(0x0190_0000_0000_7000_8000_0000_0000_0001),
        devices: vec![sides[1].me.clone()],
        film: false,
    });
    let long = Duration::from_secs(5);
    assert!(carry(sides, relay, long, |sides| sides[1].rings));
    // Nobody listens before the call is taken.
    let quiet = |side: &Side| side.played.lock().unwrap().is_empty();
    assert!(sides.iter().all(quiet));
    sides[1].phone.order(Order::Take);
    let talking = |sides: &[Side; 2]| {
        let mut all = sides.iter();
        all.all(|side| side.stage == Some(Stage::Talking))
    };
    assert!(carry(sides, relay, Duration::from_secs(12), talking));
    carry(sides, relay, Duration::from_secs(3), |_| false);
    for (own, other) in [(0, 240.0), (1, 180.0)] {
        let played = sides[own].played.lock().unwrap();
        let found = voice(&played[played.len() - RATE as usize..], other);
        assert!(found > 0.5, "{own} hears {found} of the other");
        drop(played);
        let look = sides[own].phone.look();
        assert_eq!(look.with, Some(sides[1 - own].me.tag));
        assert!(look.level.own > 0.2 && look.level.theirs > 0.2, "{look:?}");
        // A block, and the most that is ever kept for a device that ran dry.
        assert!(look.level.waits <= 80, "{look:?}");
        assert_eq!(look.relayed, relay.is_some(), "{look:?}");
    }
    sides[0].phone.order(Order::Leave);
    let over = |side: &Side| side.over == Some(End::HungUp) && side.stage.is_none();
    assert!(carry(sides, relay, long, |sides| sides.iter().all(over)));
}

fn is_alone() -> bool {
    let alone = net::addresses().is_empty();
    if alone {
        eprintln!("this machine has no network to try it on");
    }
    alone
}

#[test]
fn two_phones_talk_over_real_sockets() {
    if !is_alone() {
        talk(&mut [side(1, 180.0), side(2, 240.0)], None);
    }
}

#[test]
fn two_that_stay_unseen_talk_through_the_server() {
    if is_alone() {
        return;
    }
    let mut sides = [side(3, 180.0), side(2, 240.0)];
    // One that does not want to be seen is enough.
    sides[1].phone.order(Order::Direct(false));
    talk(&mut sides, Some(&relay::Made::new(true)));
}

#[test]
fn where_no_datagrams_get_through_a_tunnel_does() {
    if is_alone() {
        return;
    }
    let mut sides = [side(1, 180.0), side(2, 240.0)];
    for side in &sides {
        side.phone.order(Order::Direct(false));
    }
    talk(&mut sides, Some(&relay::Made::new(false)));
}

#[test]
fn a_phone_that_is_put_away_says_so() {
    let mut sides = [side(1, 180.0), side(2, 240.0)];
    sides[0].phone.order(Order::Ring {
        id: Uuid::from_u128(0x0190_0000_0000_7000_8000_0000_0000_0002),
        devices: vec![sides[1].me.clone()],
        film: false,
    });
    assert!(carry(&mut sides, None, Duration::from_secs(5), |sides| {
        sides[1].rings
    }));
    let [caller, mut called] = sides;
    let me = caller.me.clone();
    for news in caller.phone.close() {
        if let News::Tell { letter, .. } = news {
            called.phone.order(Order::Letter {
                from: me.clone(),
                letter,
            });
        }
    }
    let until = Instant::now() + Duration::from_secs(3);
    while called.over.is_none() && Instant::now() < until {
        match called.phone.news() {
            Some(News::Over(end)) => called.over = Some(end),
            Some(_) => {}
            None => std::thread::sleep(Duration::from_millis(2)),
        }
    }
    assert!(called.over.is_some());
}

#[test]
fn the_settings_hear_the_microphone_without_a_call() {
    let side = side(1, 180.0);
    let hears = |want: bool| {
        let until = Instant::now() + Duration::from_secs(3);
        while Instant::now() < until {
            if (side.phone.look().level.own > 0.2) == want {
                return true;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        false
    };
    side.phone.order(Order::Listen(true));
    assert!(hears(true));
    assert!(side.phone.look().with.is_none());
    side.phone.order(Order::Listen(false));
    assert!(hears(false));
}
