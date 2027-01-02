//! The sender with an encoder that does what a test says.

use std::{
    sync::{
        Arc, Mutex,
        mpsc::{Receiver, Sender as Gate, channel},
    },
    time::Duration,
};

use super::*;
use crate::live::{From, How, Made, mark::Mark};

/// What one picture was made like.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Was {
    size: Size,
    bits: u32,
    rate: u32,
    from: From,
    light: u8,
}

/// Each picture waits for a word, if there is a gate.
struct Fake {
    aim: Aim,
    most: Size,
    swift: bool,
    gate: Option<Arc<Mutex<Receiver<()>>>>,
    seen: Gate<Was>,
    bytes: usize,
    /// What it cannot be told.
    deaf: fn(Aim) -> bool,
    _end: End,
}

/// Says on which thread an encoder is closed, to whoever wants to know.
#[derive(Default)]
struct End(Option<Gate<Option<String>>>);

impl Drop for End {
    fn drop(&mut self) {
        if let Some(to) = &self.0 {
            let _ = to.send(std::thread::current().name().map(str::to_owned));
        }
    }
}

impl Fake {
    fn new(aim: Aim, seen: &Gate<Was>) -> Self {
        Self {
            aim,
            most: aim.size,
            swift: false,
            gate: None,
            seen: seen.clone(),
            bytes: 2500,
            deaf: |_| false,
            _end: End::default(),
        }
    }
}

impl Coder for Fake {
    fn code(&mut self, nv12: &[u8], how: How, out: &mut Vec<u8>) -> Result<Made, Refused> {
        assert_eq!(nv12.len(), bytes((self.aim.size.wide, self.aim.size.high)));
        if let Some(gate) = &self.gate {
            gate.lock().unwrap().recv().unwrap();
        }
        let light = nv12[0];
        if light == 66 {
            return Err(NOT_NOW);
        }
        let Aim { size, rate, bits } = self.aim;
        let from = how.from;
        // The one that only warms it up is nobody's business.
        if light != 128 {
            let _ = self.seen.send(Was {
                size,
                bits,
                rate,
                from,
                light,
            });
        }
        out.resize(self.bytes, 7);
        Ok(Made {
            key: from == From::Nothing,
            kept: how.keep,
            loose: how.loose,
        })
    }

    fn aim(&mut self, aim: Aim) -> Result<(), Refused> {
        if (self.deaf)(aim) {
            return Err(NOT_NOW);
        }
        self.aim = aim;
        Ok(())
    }

    fn keeps(&self) -> u8 {
        2
    }

    fn swift(&self, size: Size) -> bool {
        self.swift && size.wide <= self.most.wide && size.high <= self.most.high
    }
}

const NOT_NOW: Refused = Refused {
    what: "a picture",
    code: 1,
};
const WISH: Wish = Wish {
    side: 640,
    rate: 30,
    bits: 600_000,
};
const LONG: Duration = Duration::from_secs(20);

fn size(wide: u32, high: u32) -> Size {
    Size::new(wide, high).unwrap()
}

/// A sender whose encoders are made by `fake`, and what they see.
fn sender(
    fake: impl Fn(Aim) -> Result<Fake, Refused> + Send + Sync + 'static,
) -> (Sender, Receiver<Packet>) {
    let (out, packets) = channel();
    let open = move |_, aim| Ok(Box::new(fake(aim)?) as Box<dyn Coder>);
    let sender = Sender::with(Codec::H264, 0, Arc::new(open), move |packet| {
        let _ = out.send(packet);
    });
    sender.wish(Some(WISH));
    (sender, packets)
}

/// Hands over a picture that is this bright everywhere, the `number`th of its
/// camera.
fn push(sender: &Sender, size: (u32, u32), light: u8, number: u64) -> bool {
    // With gaps behind the lines, but for the last one.
    let (wide, high) = (size.0 as usize, size.1 as usize);
    let (strides, high) = ((wide + 64, wide + 32), (high, high / 2));
    let bright = vec![light; strides.0 * (high.0 - 1) + wide];
    let colour = vec![light; strides.1 * (high.1 - 1) + wide];
    sender.push(&Seen {
        size,
        bright: Lines {
            bytes: &bright,
            stride: strides.0,
        },
        colour: Lines {
            bytes: &colour,
            stride: strides.1,
        },
        colours: Colours::SENT,
        at: at(number),
    })
}

/// When the picture with this number is taken, 30 a second.
fn at(number: u64) -> u64 {
    number * 33_333
}

const CAMERA: (u32, u32) = (1280, 720);

#[test]
fn a_late_sender_takes_the_newest_picture() {
    let (seen, pictures) = channel();
    let (go, gate) = channel();
    let gate = Arc::new(Mutex::new(gate));
    let (sender, packets) = sender(move |aim| {
        Ok(Fake {
            gate: Some(gate.clone()),
            ..Fake::new(aim, &seen)
        })
    });
    assert!(push(&sender, CAMERA, 1, 0));
    // It is at work on that one as soon as the next one is not taken away.
    while sender.shared.state().next.is_some() {
        std::thread::yield_now();
    }
    for light in 2..=5 {
        assert!(push(&sender, CAMERA, light, light.into()));
    }
    go.send(()).unwrap();
    go.send(()).unwrap();
    let first = packets.recv_timeout(LONG).unwrap();
    let second = packets.recv_timeout(LONG).unwrap();
    assert_eq!((first.at, second.at), (at(0), at(5)));
    assert_eq!((first.key, second.key), (true, false));
    assert_eq!((first.size, second.size), (size(640, 368), size(640, 368)));
    let lights: Vec<u8> = pictures.try_iter().map(|seen| seen.light).collect();
    assert_eq!(lights, [1, 5]);
    let mut coded = first.coded.as_slice();
    assert!(Mark::read(Codec::H264, &mut coded).is_some() && coded.len() == 2500);
}

/// Sends pictures one by one until one comes in this size, and says how many
/// came before in another.
fn until(
    sender: &Sender,
    packets: &Receiver<Packet>,
    (from, to): (u64, Size),
    mut more: impl FnMut(),
) -> (u32, Packet) {
    for number in from..from + 10_000 {
        assert!(push(sender, CAMERA, 9, number));
        let packet = packets.recv_timeout(LONG).unwrap();
        assert_eq!(packet.at, at(number), "none is left out");
        if packet.size == to {
            return (u32::try_from(number - from).unwrap(), packet);
        }
        assert!(!packet.key, "{number}");
        more();
    }
    panic!("it never came");
}

#[test]
fn another_size_costs_no_picture() {
    let (seen, _pictures) = channel();
    let (go, gate) = channel();
    let gate = Mutex::new(gate);
    let (sender, packets) = sender(move |aim| {
        if aim.size.wide == 1280 {
            gate.lock().unwrap().recv().unwrap();
        }
        Ok(Fake::new(aim, &seen))
    });
    let (_, first) = until(&sender, &packets, (0, size(640, 368)), || ());
    assert!(first.key);
    sender.wish(Some(Wish { side: 1280, ..WISH }));
    // The new one opens when ten more went out with the old one.
    let mut count = 0;
    let (before, packet) = until(&sender, &packets, (1, size(1280, 720)), || {
        count += 1;
        if count == 10 {
            go.send(()).unwrap();
        }
    });
    assert!(before >= 10 && packet.key, "{before}");
}

#[test]
fn a_swift_encoder_turns_at_once() {
    let (seen, pictures) = channel();
    let opened = Arc::new(Mutex::new(Vec::new()));
    let list = opened.clone();
    let (sender, packets) = sender(move |aim| {
        list.lock().unwrap().push(aim.size);
        Ok(Fake {
            swift: true,
            ..Fake::new(aim, &seen)
        })
    });
    until(&sender, &packets, (0, size(640, 368)), || ());
    sender.wish(Some(Wish {
        side: 480,
        rate: 30,
        bits: 300_000,
    }));
    let (before, packet) = until(&sender, &packets, (1, size(480, 272)), || ());
    assert!(before <= 1 && packet.key);
    assert_eq!(*opened.lock().unwrap(), [size(640, 368)]);
    assert_eq!(pictures.try_iter().last().unwrap().bits, 300_000);
}

#[test]
fn a_size_that_is_refused_changes_nothing() {
    let (seen, _pictures) = channel();
    let asked = Arc::new(Mutex::new(0));
    let count = asked.clone();
    let (sender, packets) = sender(move |aim| {
        if aim.size.wide == 1280 {
            *count.lock().unwrap() += 1;
            return Err(NOT_NOW);
        }
        Ok(Fake::new(aim, &seen))
    });
    push(&sender, CAMERA, 1, 0);
    packets.recv_timeout(LONG).unwrap();
    sender.wish(Some(Wish { side: 1280, ..WISH }));
    for number in 1..300 {
        push(&sender, CAMERA, 1, number);
        let packet = packets.recv_timeout(LONG).unwrap();
        assert_eq!((packet.key, packet.size.wide), (false, 640));
        // The thread that asks needs time too.
        std::thread::sleep(Duration::from_millis(1));
    }
    assert_eq!(*asked.lock().unwrap(), 1);
}

/// A camera that suddenly sees less, in a size that no encoder takes.
#[test]
fn a_call_outlives_a_size_that_is_not_to_be_had() {
    let (seen, _pictures) = channel();
    let (sender, packets) = sender(move |aim| {
        if aim.size.wide == 320 {
            return Err(NOT_NOW);
        }
        Ok(Fake::new(aim, &seen))
    });
    push(&sender, CAMERA, 1, 0);
    assert!(packets.recv_timeout(LONG).unwrap().key);
    let little = (320, 240);
    for number in 1..20 {
        assert!(push(&sender, little, 1, number));
        while sender.shared.state().next.is_some() {
            std::thread::yield_now();
        }
    }
    push(&sender, CAMERA, 1, 30);
    let packet = packets.recv_timeout(LONG).unwrap();
    assert_eq!((packet.at, packet.key), (at(30), false));
    // For good, there is no point in going on.
    for number in 31..200 {
        push(&sender, little, 1, number);
        while sender.shared.state().next.is_some() && sender.broken().is_none() {
            std::thread::yield_now();
        }
    }
    assert_eq!(sender.broken(), Some(NOT_NOW));
}

/// Pushes a picture and waits until it was coded or left out.
fn pass(sender: &Sender, number: u64) {
    assert!(push(sender, CAMERA, 9, number));
    while sender.shared.state().next.is_some() && sender.broken().is_none() {
        std::thread::yield_now();
    }
}

/// Fewer bits that nobody can be told: nothing goes out that is more than the
/// line has room for, and the encoder goes on when it has room again.
#[test]
fn bits_that_are_refused_are_not_taken_for_set() {
    let (seen, pictures) = channel();
    let few = |aim: Aim| aim.bits < 100_000;
    let (sender, packets) = sender(move |aim| {
        if few(aim) {
            return Err(NOT_NOW);
        }
        Ok(Fake {
            deaf: few,
            ..Fake::new(aim, &seen)
        })
    });
    push(&sender, CAMERA, 1, 0);
    assert!(packets.recv_timeout(LONG).unwrap().key);
    sender.wish(Some(Wish {
        bits: 60_000,
        ..WISH
    }));
    for number in 1..20 {
        pass(&sender, number);
    }
    sender.wish(Some(WISH));
    push(&sender, CAMERA, 1, 20);
    let packet = packets.recv_timeout(LONG).unwrap();
    assert_eq!((packet.at, packet.key), (at(20), false));
    assert_eq!(pictures.try_iter().count(), 2);
    // For good, there is no point in going on.
    sender.wish(Some(Wish {
        bits: 60_000,
        ..WISH
    }));
    for number in 21.. {
        if !push(&sender, CAMERA, 1, number) {
            break;
        }
        while sender.shared.state().next.is_some() && sender.broken().is_none() {
            std::thread::yield_now();
        }
    }
    while sender.broken().is_none() {
        std::thread::yield_now();
    }
    assert_eq!(sender.broken(), Some(NOT_NOW));
    assert_eq!(pictures.try_iter().count(), 0);
}

/// More bits that nobody can be told: what is there goes on with fewer, and
/// nobody asks again at each picture.
#[test]
fn more_bits_than_an_encoder_takes_change_nothing() {
    let (seen, pictures) = channel();
    let asked = Arc::new(Mutex::new(0));
    let count = asked.clone();
    let many = |aim: Aim| aim.bits > 1_000_000;
    let (sender, packets) = sender(move |aim| {
        *count.lock().unwrap() += 1;
        if many(aim) {
            return Err(NOT_NOW);
        }
        Ok(Fake {
            deaf: many,
            ..Fake::new(aim, &seen)
        })
    });
    push(&sender, CAMERA, 1, 0);
    assert!(packets.recv_timeout(LONG).unwrap().key);
    sender.wish(Some(Wish {
        bits: 2_000_000,
        ..WISH
    }));
    for number in 1..100 {
        push(&sender, CAMERA, 1, number);
        assert!(!packets.recv_timeout(LONG).unwrap().key);
    }
    assert!(pictures.try_iter().all(|was| was.bits == WISH.bits));
    // Once, and when the purse asks for a little more.
    assert!(*asked.lock().unwrap() <= 5);
    // Fewer pictures a second, each of which may be larger.
    sender.wish(Some(Wish {
        bits: 300_000,
        rate: 15,
        ..WISH
    }));
    push(&sender, CAMERA, 1, 104);
    packets.recv_timeout(LONG).unwrap();
    let was = pictures.try_iter().last().unwrap();
    assert!(was.rate == 15 && was.bits < 400_000, "{was:?}");
}

/// Closing takes a while, and the next picture does not wait for it.
#[test]
fn encoders_are_closed_beside_the_pictures() {
    let (seen, _pictures) = channel();
    let (ends, ended) = channel();
    let (sender, packets) = sender(move |aim| {
        Ok(Fake {
            _end: End(Some(ends.clone())),
            ..Fake::new(aim, &seen)
        })
    });
    let end = || ended.recv_timeout(LONG).unwrap();
    let beside = || Some("call-encoder".to_owned());
    until(&sender, &packets, (0, size(640, 368)), || ());
    // For another size.
    sender.wish(Some(Wish { side: 1280, ..WISH }));
    until(&sender, &packets, (1, size(1280, 720)), || ());
    assert_eq!(end(), beside());
    // One that broke. The next one does too, and with it ends the thread.
    push(&sender, CAMERA, 66, 20_000);
    assert!([end(), end()].contains(&beside()));
    drop(packets);
}

/// One that was opened for a size that nobody wants any more.
#[test]
fn an_encoder_that_nobody_wants_any_more_is_closed_beside_the_pictures() {
    let (seen, _pictures) = channel();
    let (ends, ended) = channel();
    let (sender, packets) = sender(move |aim| {
        Ok(Fake {
            _end: End(Some(ends.clone())),
            ..Fake::new(aim, &seen)
        })
    });
    until(&sender, &packets, (0, size(640, 368)), || ());
    sender.wish(Some(Wish { side: 1280, ..WISH }));
    push(&sender, CAMERA, 1, 1);
    packets.recv_timeout(LONG).unwrap();
    // It is opening now, and one of the next pictures finds it.
    sender.wish(Some(WISH));
    for number in 2.. {
        push(&sender, CAMERA, 1, number);
        assert_eq!(packets.recv_timeout(LONG).unwrap().size, size(640, 368));
        if let Ok(on) = ended.try_recv() {
            assert_eq!(on.as_deref(), Some("call-encoder"));
            break;
        }
    }
}

#[test]
fn what_breaks_is_opened_once_more_and_then_given_up() {
    let (seen, _pictures) = channel();
    let (sender, packets) = sender(move |aim| Ok(Fake::new(aim, &seen)));
    push(&sender, CAMERA, 1, 0);
    packets.recv_timeout(LONG).unwrap();
    assert_eq!(sender.broken(), None);
    push(&sender, CAMERA, 66, 1);
    assert!(packets.recv_timeout(LONG).is_err(), "the thread has ended");
    while sender.broken().is_none() {
        std::thread::yield_now();
    }
    assert_eq!(sender.broken(), Some(NOT_NOW));
    assert!(!push(&sender, CAMERA, 1, 2));
}

#[test]
fn lines_that_are_not_all_there_are_refused() {
    let lines = |len, stride| Lines {
        bytes: &[0; 4096][..len],
        stride,
    };
    assert!(lines(64 * 31 + 60, 64).hold(60, 32));
    assert!(!lines(64 * 31 + 59, 64).hold(60, 32));
    assert!(!lines(4096, 59).hold(60, 32));
    assert!(!lines(4096, 64).hold(60, 0));
    assert!(!lines(4096, usize::MAX).hold(60, 32));
}

/// The left part is dark, the right one bright, and what a line has behind it
/// is neither.
#[test]
fn a_picture_arrives_as_the_camera_saw_it() {
    let (wide, high, stride) = (640_usize, 368_usize, 700_usize);
    let mut bytes = Vec::new();
    for _ in 0..high + high / 2 {
        bytes.extend((0..stride).map(|x| match x {
            _ if x >= wide => 255,
            _ if x < wide / 2 => 40,
            _ => 200,
        }));
    }
    let (bright, colour) = bytes.split_at(stride * high);
    let lines = |bytes| Lines { bytes, stride };
    let seen = Seen {
        size: (640, 368),
        bright: lines(bright),
        colour: lines(colour),
        colours: Colours::SENT,
        at: 0,
    };
    for to in [size(640, 368), size(320, 176)] {
        let part = part(seen.size, to).unwrap();
        let mut out = vec![0; super::bytes((to.wide, to.high))];
        show(&part.of(&seen), (to.wide, to.high), &mut out);
        let wide = to.wide as usize;
        for line in out.chunks_exact(wide) {
            assert_eq!((line[0], line[wide / 2 - 8]), (40, 40));
            assert_eq!((line[wide / 2 + 8], line[wide - 1]), (200, 200));
        }
    }
}

#[test]
fn fewer_pictures_are_evenly_fewer() {
    // A camera that is never quite on time.
    let camera = |number: u64| at(number) + number * 7919 % 9000;
    for (rate, most) in [(30, 300), (20, 200), (15, 150), (10, 100)] {
        let mut state = State::default();
        let taken: Vec<u64> = (0..300)
            .filter(|number| state.turn(camera(*number), rate))
            .collect();
        assert!(taken.len().abs_diff(most) <= 2, "{rate}: {}", taken.len());
        let widest = taken.windows(2).map(|two| two[1] - two[0]).max();
        assert!(widest <= Some(30_u64.div_ceil(rate.into())), "{rate}");
    }
    // A clock that jumps stops nothing.
    let mut state = State::default();
    assert!(state.turn(at(1000), 30) && state.turn(at(3), 30) && state.turn(at(4), 30));
}

#[test]
fn a_picture_keeps_its_shape() {
    for (camera, side, codec, goal) in [
        (CAMERA, 1280, Codec::Av1, (1280, 720)),
        ((1920, 1080), 1920, Codec::Av1, (1920, 1072)),
        ((1920, 1080), 1280, Codec::H265, (1280, 720)),
        ((1920, 1080), 960, Codec::Av1, (960, 544)),
        ((1920, 1080), 640, Codec::H264, (640, 368)),
        ((1920, 1080), 9999, Codec::H264, (1920, 1072)),
        ((3840, 2160), 3840, Codec::Av1, (3840, 2160)),
        ((640, 480), 640, Codec::Av1, (640, 480)),
        ((1080, 1920), 960, Codec::H264, (528, 944)),
        ((1080, 1920), 960, Codec::Av1, (512, 912)),
    ] {
        let found = fits(camera, side, codec).unwrap();
        assert_eq!((found.wide, found.high), goal, "{camera:?} {side}");
        let part = part(camera, found).unwrap();
        // Nothing is drawn out, and next to nothing is cut off.
        let to = (goal.0 as usize, goal.1 as usize);
        let (one, other) = (part.size.0 * to.1, part.size.1 * to.0);
        assert!(one.abs_diff(other) < one / 250);
        let kept = part.size.0 * part.size.1 * 100 / (camera.0 * camera.1) as usize;
        assert!(kept >= 96, "{camera:?} {side}: {kept}");
        assert!(part.from.0 * 2 + part.size.0 <= camera.0 as usize);
        assert!(part.from.1 * 2 + part.size.1 <= camera.1 as usize);
    }
    assert_eq!(fits((1281, 720), 1280, Codec::H264), None);
    assert_eq!(fits((0, 0), 1280, Codec::H264), None);
    // A camera that sees less than the encoder takes.
    assert_eq!(part((320, 240), size(640, 368)), None);
}

#[test]
fn what_an_encoder_leaves_unused_is_asked_for() {
    let mut purse = Purse::default();
    let fair = WISH.bits as usize / 8 / WISH.rate as usize;
    // An encoder that spends seven eighths of what it is asked for.
    let mut spent = 0;
    for _ in 0..1000 {
        spent = purse.bits(WISH) as usize / 8 / WISH.rate as usize * 7 / 8;
        purse.spend(spent, WISH);
    }
    assert!((97..=101).contains(&(spent * 100 / fair)), "{spent} {fair}");
    // A still picture needs next to nothing, and what moves then may not
    // fill the line.
    for _ in 0..1000 {
        purse.spend(10, WISH);
    }
    assert!(purse.bits(WISH) <= WISH.bits * 5 / 4);
}
