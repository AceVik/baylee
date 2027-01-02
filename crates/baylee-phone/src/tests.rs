//! Two phones on this machine, over its real sockets and in real time, with
//! devices made up of a thread each.

#![expect(clippy::cast_precision_loss, reason = "a few seconds of sound")]

use std::f32::consts::TAU;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use baylee_audio::denoise::Strength;
use baylee_call::ring::{Device, End, Stage};
use baylee_call::voice::Treatment;
use uuid::Uuid;

use super::*;
use crate::film::eye::{self, Eye, Refused, Shot, Wish};
use crate::film::{Cinema, Place, Without};
use crate::sound::made::Made;

mod relay;

const RATE: u32 = 48_000;

struct Side {
    phone: Phone,
    me: Device,
    played: Arc<Mutex<Vec<f32>>>,
    stage: Option<Stage>,
    over: Option<End>,
    rings: bool,
}

fn side(tag: u32, pitch: u16) -> Side {
    seated(tag, pitch, None)
}

fn filmed(tag: u32, pitch: u16, cinema: Cinema) -> Side {
    seated(tag, pitch, Some(cinema))
}

fn seated(tag: u32, pitch: u16, cinema: Option<Cinema>) -> Side {
    let played = Arc::<Mutex<Vec<f32>>>::default();
    let kept = played.clone();
    let sound =
        move || Made::new(pitch, 0.0).heard_by(move |sample| kept.lock().unwrap().push(sample));
    let phone = Phone::new(tag, cinema, sound, || {}).unwrap();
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
    relays: &[relay::Made],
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
                    News::Way { call, .. } => {
                        let doors = relays.iter().map(|one| one.door(own)).collect();
                        sides[own].phone.order(Order::Way { call, doors });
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
fn talk(sides: &mut [Side; 2], relays: &[relay::Made]) {
    begin(sides, relays);
    hear(sides, relays);
    sides[0].phone.order(Order::Leave);
    let over = |side: &Side| side.over == Some(End::HungUp) && side.stage.is_none();
    let long = Duration::from_secs(5);
    assert!(carry(sides, relays, long, |sides| sides.iter().all(over)));
}

fn talking(sides: &[Side; 2]) -> bool {
    let mut all = sides.iter();
    all.all(|side| side.stage == Some(Stage::Talking))
}

fn begin(sides: &mut [Side; 2], relays: &[relay::Made]) {
    sides[0].phone.order(Order::Ring {
        id: Uuid::from_u128(0x0190_0000_0000_7000_8000_0000_0000_0001),
        devices: vec![sides[1].me.clone()],
        film: false,
    });
    let long = Duration::from_secs(5);
    assert!(carry(sides, relays, long, |sides| sides[1].rings));
    // Nobody listens before the call is taken.
    let quiet = |side: &Side| side.played.lock().unwrap().is_empty();
    assert!(sides.iter().all(quiet));
    sides[1].phone.order(Order::Take);
    assert!(carry(sides, relays, Duration::from_secs(12), talking));
}

fn hear(sides: &mut [Side; 2], relays: &[relay::Made]) {
    carry(sides, relays, Duration::from_secs(3), |_| false);
    for (own, other) in [(0, 240.0), (1, 180.0)] {
        let played = sides[own].played.lock().unwrap();
        let found = voice(&played[played.len() - RATE as usize..], other);
        assert!(found > 0.5, "{own} hears {found} of the other");
        drop(played);
        let look = sides[own].phone.look();
        assert_eq!(look.with, Some(sides[1 - own].me.tag));
        assert!(look.level.own > 0.2 && look.level.theirs > 0.2, "{look:?}");
        // A block, and the most that is ever kept for a device that ran dry.
        assert!(look.level.waits <= 90, "{look:?}");
        assert_eq!(look.relayed, !relays.is_empty(), "{look:?}");
    }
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
        talk(&mut [side(1, 180), side(2, 240)], &[]);
    }
}

#[test]
fn two_that_stay_unseen_talk_over_a_gateway() {
    if is_alone() {
        return;
    }
    let mut sides = [side(3, 180), side(2, 240)];
    // One that does not want to be seen is enough.
    sides[1].phone.order(Order::Direct(false));
    talk(&mut sides, &[relay::Made::new("https://one.example", true)]);
}

#[test]
fn where_no_datagrams_get_through_a_tunnel_does() {
    if is_alone() {
        return;
    }
    talk(
        &mut unseen(),
        &[relay::Made::new("https://one.example", false)],
    );
}

/// Two that do not want to be seen.
fn unseen() -> [Side; 2] {
    let sides = [side(1, 180), side(2, 240)];
    for side in &sides {
        side.phone.order(Order::Direct(false));
    }
    sides
}

fn two_gateways() -> [relay::Made; 2] {
    ["https://one.example", "https://two.example"].map(|name| relay::Made::new(name, true))
}

/// The second gateway is asked when the first is gone during the call, and the
/// two go on over it.
#[test]
fn a_gateway_that_dies_hands_the_call_to_the_next() {
    if is_alone() {
        return;
    }
    let (mut sides, relays) = (unseen(), two_gateways());
    begin(&mut sides, &relays);
    hear(&mut sides, &relays);
    assert!(relays[0].is_used() && !relays[1].is_used());
    relays[0].end();
    let long = Duration::from_secs(5);
    let lost = |sides: &[Side; 2]| !talking(sides);
    assert!(carry(&mut sides, &relays, long, lost));
    let long = Duration::from_secs(10);
    assert!(carry(&mut sides, &relays, long, talking));
    assert!(relays[1].is_used());
    hear(&mut sides, &relays);
}

/// One end gets no place at the first gateway: the other, which has one,
/// follows it to the second.
#[test]
fn both_go_where_both_get_a_place() {
    if is_alone() {
        return;
    }
    let (mut sides, relays) = (unseen(), two_gateways());
    relays[0].refuse(0);
    begin(&mut sides, &relays);
    hear(&mut sides, &relays);
    assert!(relays[1].is_used());
}

#[test]
fn a_phone_that_is_put_away_says_so() {
    let mut sides = [side(1, 180), side(2, 240)];
    sides[0].phone.order(Order::Ring {
        id: Uuid::from_u128(0x0190_0000_0000_7000_8000_0000_0000_0002),
        devices: vec![sides[1].me.clone()],
        film: false,
    });
    assert!(carry(&mut sides, &[], Duration::from_secs(5), |sides| {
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
    let side = side(1, 180);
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

/// A camera that counts how many of it run, and how often one was opened.
fn counted() -> (Cinema, Arc<(AtomicU32, AtomicU32)>) {
    struct Counted(Box<dyn Eye>, Arc<(AtomicU32, AtomicU32)>);
    impl Eye for Counted {
        fn look(&mut self, most: Duration, to: &mut dyn FnMut(&Shot<'_>)) {
            self.0.look(most, to);
        }
        fn wish(&mut self, wish: Wish) {
            self.0.wish(wish);
        }
        fn pace(&self) -> u32 {
            self.0.pace()
        }
        fn ended(&self) -> Option<Refused> {
            self.0.ended()
        }
    }
    impl Drop for Counted {
        fn drop(&mut self) {
            self.1.0.fetch_sub(1, Ordering::Relaxed);
        }
    }
    let count = Arc::<(AtomicU32, AtomicU32)>::default();
    let (kept, made) = (count.clone(), eye::Made::open(9));
    let open: eye::Open = Arc::new(move |id, wish| {
        if id == Some("gone") {
            return Err(Refused::Missing);
        }
        let eye = made(id, wish)?;
        let others = kept.0.fetch_add(1, Ordering::Relaxed);
        kept.1.fetch_add(1, Ordering::Relaxed);
        assert_eq!(others, 0, "two at once");
        Ok(Box::new(Counted(eye, kept.clone())))
    });
    let place = Place::Thread;
    (Cinema { open, place }, count)
}

/// The camera runs when it is wanted in a call that was taken, and at no other
/// time.
#[test]
fn a_camera_looks_only_while_it_may() {
    let (cinema, count) = counted();
    let mut sides = [side(1, 180), filmed(2, 240, cinema)];
    let runs = |want: u32| {
        let count = count.clone();
        move |_: &[Side; 2]| count.0.load(Ordering::Relaxed) == want
    };
    let (long, short) = (Duration::from_secs(5), Duration::from_millis(400));
    // Nobody rings.
    sides[1].phone.order(Order::Film(true));
    assert!(!carry(&mut sides, &[], short, runs(1)));
    sides[0].phone.order(Order::Ring {
        id: Uuid::from_u128(0x0190_0000_0000_7000_8000_0000_0000_0003),
        devices: vec![sides[1].me.clone()],
        film: true,
    });
    assert!(carry(&mut sides, &[], long, |sides| sides[1].rings));
    // It rings, and nobody took it.
    assert!(!carry(&mut sides, &[], short, runs(1)));
    sides[1].phone.order(Order::Take);
    assert!(carry(&mut sides, &[], long, runs(1)));
    let own = || sides[1].phone.own(None);
    let until = Instant::now() + long;
    let size = loop {
        if let Some(picture) = own() {
            break picture.size;
        }
        assert!(Instant::now() < until);
        std::thread::sleep(Duration::from_millis(5));
    };
    assert_eq!(size, (640, 360));
    sides[1].phone.order(Order::Film(false));
    assert!(carry(&mut sides, &[], long, runs(0)));
    carry(&mut sides, &[], short, |_| false);
    assert!(sides[1].phone.own(None).is_none());
    // Another one, which is not there, and the first again.
    sides[1].phone.order(Order::Film(true));
    assert!(carry(&mut sides, &[], long, runs(1)));
    sides[1].phone.order(Order::Through(Some("gone".into())));
    assert!(carry(&mut sides, &[], long, |sides| {
        let film = sides[1].phone.look().film;
        !film.on && film.without == Some(Without::Camera(Refused::Missing))
    }));
    // Nobody is seen by a camera they did not ask for.
    sides[1].phone.order(Order::Through(None));
    assert!(!carry(&mut sides, &[], short, runs(1)));
    sides[1].phone.order(Order::Film(true));
    assert!(carry(&mut sides, &[], long, runs(1)));
    assert!(carry(&mut sides, &[], long, |sides| {
        sides[1].phone.look().film.without.is_none()
    }));
    // The call is over, and the next one begins unseen.
    sides[0].phone.order(Order::Leave);
    assert!(carry(&mut sides, &[], long, runs(0)));
    sides[1].phone.order(Order::Ring {
        id: Uuid::from_u128(0x0190_0000_0000_7000_8000_0000_0000_0004),
        devices: vec![sides[0].me.clone()],
        film: false,
    });
    assert!(!carry(&mut sides, &[], short, runs(1)));
    assert!(sides[1].stage.is_some());
    // One who rings is seen by themselves at once.
    sides[1].phone.order(Order::Film(true));
    assert!(carry(&mut sides, &[], long, runs(1)));
    drop(sides);
    let until = Instant::now() + long;
    while count.0.load(Ordering::Relaxed) > 0 {
        assert!(Instant::now() < until, "it runs on");
        std::thread::sleep(Duration::from_millis(5));
    }
}
