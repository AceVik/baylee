//! Two phones that see each other, over this machine's real sockets and in
//! real time. What one camera gives is coded by the graphics chip and read by
//! the process that is locked in, which is this program started again.

#![cfg(not(target_arch = "wasm32"))]

use std::io::Write;
use std::net::UdpSocket;
use std::time::{Duration, Instant};

use baylee_phone::film::{Cinema, Place, Without, eye};
use baylee_phone::sound::made::Made;
use baylee_phone::{Device, End, News, Order, Phone, Stage};
use baylee_video::apart::helper_if_asked;
use uuid::Uuid;

const NAME: &str = "two_phones_see_each_other";
const LONG: Duration = Duration::from_secs(12);

struct Side {
    phone: Phone,
    me: Device,
    stage: Option<Stage>,
    over: Option<End>,
    rings: bool,
    /// The other side's pictures: how many, and the last one.
    count: u32,
    size: (u32, u32),
    last: Vec<u8>,
    /// How long it stood still at most, and since when it does.
    still: Duration,
    since: Option<Instant>,
}

impl Side {
    fn new(tag: u32, hue: u8) -> Self {
        let cinema = Cinema {
            open: eye::Made::open(hue),
            place: Place::Process,
        };
        let sound = || Made::new(200, 0.0);
        Self {
            phone: Phone::new(tag, Some(cinema), sound, || {}).unwrap(),
            me: Device {
                tag,
                id: format!("device-{tag}"),
            },
            stage: None,
            over: None,
            rings: false,
            count: 0,
            size: (0, 0),
            last: Vec::new(),
            still: Duration::ZERO,
            since: None,
        }
    }

    fn look(&mut self) {
        let now = Instant::now();
        let since = *self.since.get_or_insert(now);
        self.still = self.still.max(now - since);
        if let Some(picture) = self.phone.theirs(None) {
            (self.size, self.last) = (picture.size, picture.nv12);
            (self.count, self.since) = (self.count + 1, Some(now));
        }
    }

    /// The colour in the middle of the lower edge, where somebody sits.
    fn shirt(&self) -> [u8; 2] {
        let (wide, high) = (self.size.0 as usize, self.size.1 as usize);
        let line = wide * high + (high / 2 - high / 20) * wide;
        let at = line + wide / 4 * 2;
        [self.last[at], self.last[at + 1]]
    }
}

/// Carries the letters and looks at the pictures until something is so.
fn carry(sides: &mut [Side; 2], long: Duration, so: impl Fn(&[Side; 2]) -> bool) -> bool {
    let until = Instant::now() + long;
    while Instant::now() < until {
        for own in 0..2 {
            sides[own].look();
            while let Some(news) = sides[own].phone.news() {
                match news {
                    News::Tell { letter, .. } => {
                        let from = sides[own].me.clone();
                        sides[1 - own].phone.order(Order::Letter { from, letter });
                    }
                    News::Stage(stage) => sides[own].stage = stage,
                    News::Over(end) => sides[own].over = Some(end),
                    News::Ringing { .. } => sides[own].rings = true,
                    News::Way { .. } | News::Reached | News::Missed { .. } => {}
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

fn near(a: [u8; 2], b: [u8; 2]) -> bool {
    a.iter().zip(b).all(|(a, b)| a.abs_diff(b) < 12)
}

fn say(words: &str) {
    let _ = writeln!(std::io::stdout(), "{words}");
}

/// Both are seen, each by the other, for five seconds.
fn steadily(sides: &mut [Side; 2]) {
    carry(sides, Duration::from_secs(3), |_| false);
    let began = sides.each_ref().map(|side| side.count);
    for side in &mut *sides {
        (side.still, side.since) = (Duration::ZERO, None);
    }
    carry(sides, Duration::from_secs(5), |_| false);
    for (own, side) in sides.iter().enumerate() {
        let film = side.phone.look().film;
        say(&format!(
            "{own}: {:?} at {:?}, {film:?}, still {:?}",
            side.count - began[own],
            side.size,
            side.still
        ));
        // A busy machine may leave some out.
        assert!(side.count - began[own] > 60, "{own}");
        // An encoder wants whole blocks.
        assert!((side.size.0 * 9 / 16).abs_diff(side.size.1) < 16);
        assert!(side.size.0 >= 640, "{:?}", side.size);
        assert!(film.on && film.without.is_none() && !film.rests);
        assert!(film.goes.is_some() && film.comes.is_some());
    }
    let shirts = [sides[0].shirt(), sides[1].shirt()];
    let of = |hue: f32| [hue.cos(), hue.sin()].map(|part| (128.0 + 44.0 * part) as u8);
    assert!(near(shirts[0], of(std::f32::consts::PI)), "{shirts:?}");
    assert!(near(shirts[1], of(0.0)), "{shirts:?}");
}

fn sees() {
    let mut sides = [Side::new(1, 0), Side::new(2, 128)];
    sides[0].phone.order(Order::Ring {
        id: Uuid::from_u128(0x0190_0000_0000_7000_8000_0000_0000_0001),
        devices: vec![sides[1].me.clone()],
        film: true,
    });
    sides[0].phone.order(Order::Film(true));
    assert!(carry(&mut sides, LONG, |sides| sides[1].rings));
    sides[1].phone.order(Order::Take);
    let talking = |sides: &[Side; 2]| {
        let mut all = sides.iter();
        all.all(|side| side.stage == Some(Stage::Talking))
    };
    assert!(carry(&mut sides, LONG, talking));
    for side in &sides {
        side.phone.room((1280, 720));
    }

    // One of them is seen.
    let ready = |sides: &[Side; 2]| {
        sides[1].count > 20 || sides[0].phone.look().film.without == Some(Without::Coder)
    };
    assert!(
        carry(&mut sides, LONG, ready),
        "{:?}",
        sides[0].phone.look()
    );
    if sides[0].phone.look().film.without == Some(Without::Coder) {
        return say("nothing here codes pictures of a camera");
    }
    assert_eq!(sides[0].count, 0, "and the other is not");
    assert!(sides[1].phone.look().film.goes.is_none());

    // Then both, and each sees the other one.
    sides[1].phone.order(Order::Film(true));
    assert!(carry(&mut sides, LONG, |sides| sides[0].count > 20));
    steadily(&mut sides);

    // A small window gets small pictures, and one nobody looks at none.
    sides[1].phone.room((320, 180));
    let small = |sides: &[Side; 2]| {
        sides[0]
            .phone
            .look()
            .film
            .goes
            .is_some_and(|goes| goes.size.0 <= 480)
    };
    assert!(
        carry(&mut sides, LONG, small),
        "{:?}",
        sides[0].phone.look().film
    );
    assert!(sides[1].size.0 <= 480 && sides[0].size.0 >= 640);
    sides[1].phone.room((0, 0));
    let rests = |sides: &[Side; 2]| sides[0].phone.look().film.goes.is_none();
    assert!(carry(&mut sides, LONG, rests));
    assert!(
        !sides[0].phone.look().film.rests,
        "the line is not the reason"
    );
    sides[1].phone.room((1280, 720));
    let before = sides[1].count;
    assert!(carry(&mut sides, LONG, |sides| sides[1].count > before + 20));

    // Off, and on again.
    sides[0].phone.order(Order::Film(false));
    let off = |sides: &[Side; 2]| {
        let look = sides[1].phone.look();
        look.film.comes.is_none() && look.state.is_some_and(|state| !state.theirs.film)
    };
    assert!(carry(&mut sides, LONG, off));
    let before = sides[1].count;
    assert!(!carry(
        &mut sides,
        Duration::from_millis(300),
        |sides| sides[1].count > before
    ));
    sides[0].phone.order(Order::Film(true));
    assert!(carry(&mut sides, LONG, |sides| sides[1].count > before + 20));

    // Nobody is seen after the end.
    sides[1].phone.order(Order::Leave);
    let over = |side: &Side| side.over == Some(End::HungUp) && !side.phone.look().film.on;
    assert!(carry(&mut sides, LONG, |sides| sides.iter().all(over)));
    let before = sides.each_ref().map(|side| side.count);
    carry(&mut sides, Duration::from_millis(300), |_| false);
    assert_eq!(before, sides.each_ref().map(|side| side.count));
}

fn main() {
    if helper_if_asked(|| ()) {
        return;
    }
    // As a harness answers: by name, and never as one that is left out.
    let args: Vec<String> = std::env::args().skip(1).collect();
    let ignored = args.iter().any(|arg| arg == "--ignored");
    if args.iter().any(|arg| arg == "--list") {
        if !ignored {
            say(&format!("{NAME}: test"));
        }
        return;
    }
    let wanted = args.iter().find(|arg| !arg.starts_with('-'));
    if ignored || wanted.is_some_and(|name| !NAME.contains(name.as_str())) {
        return;
    }
    // Nothing is sent: a machine without a way out finds none there.
    let socket = UdpSocket::bind("0.0.0.0:0").unwrap();
    if socket.connect("192.0.2.1:9").is_err() {
        return say("this machine has no network to try it on");
    }
    sees();
}
