//! Sends a camera's pictures as a call does, at the pace they are taken, and
//! says how long each took to become a packet and how far those are apart:
//!
//! ```sh
//! ffmpeg -i in.mkv -f rawvideo -pix_fmt nv12 - |
//!     cargo run --release -p baylee-video --example send -- av1 1920x1080 30 0:1280:1500 90:1920:4000
//! ```
//!
//! The last words are wishes: from which picture on, the longer side and
//! kbit/s. With `webcam` before them the numbers are taken for BT.601 in full
//! range, which costs another step. The pictures come again and again until the last wish had three
//! seconds.

use std::{
    error::Error,
    io::{Read, Write, stdin, stdout},
    sync::mpsc::channel,
    time::{Duration, Instant},
};

use baylee_video::{
    Codec,
    live::{
        colours::{Colours, Matrix},
        send::{Lines, Seen, Sender, Wish},
    },
};

#[allow(clippy::too_many_lines)] // one run, step after step
fn main() -> Result<(), Box<dyn Error>> {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let [codec, size, rate, wishes @ ..] = &words[..] else {
        return Err("codec WxH rate from:side:kbit/s …".into());
    };
    let codec = match codec.as_str() {
        "av1" => Codec::Av1,
        "h265" => Codec::H265,
        _ => Codec::H264,
    };
    let (wide, high) = size.split_once('x').ok_or("size")?;
    let size: (u32, u32) = (wide.parse()?, high.parse()?);
    let rate: u32 = rate.parse()?;
    let webcam = wishes.first().is_some_and(|word| word == "webcam");
    let colours = if webcam {
        let (matrix, full) = (Matrix::Bt601, true);
        Colours { matrix, full }
    } else {
        Colours::SENT
    };
    let mut all = Vec::new();
    for wish in &wishes[usize::from(webcam)..] {
        let numbers: Result<Vec<u32>, _> = wish.split(':').map(str::parse).collect();
        let [from, side, bits] = numbers?[..] else {
            return Err("from:side:kbit/s".into());
        };
        let bits = bits * 1000;
        all.push((from, Wish { side, rate, bits }));
    }
    let mut frames = Vec::new();
    let mut frame = vec![0; size.0 as usize * size.1 as usize * 3 / 2];
    let mut input = stdin().lock();
    while input.read_exact(&mut frame).is_ok() {
        frames.push(frame.clone());
    }

    let (out, packets) = channel();
    let sender = Sender::start(codec, 0, move |packet| {
        let _ = out.send((Instant::now(), packet));
    });
    let last = all.last().ok_or("no wish")?.0 + 3 * rate;
    let pace = Duration::from_secs(1) / rate;
    let start = Instant::now();
    let mut pushes = Vec::new();
    for (at, frame) in (0..last).zip(frames.iter().cycle()) {
        std::thread::sleep((start + pace * at).saturating_duration_since(Instant::now()));
        if let Some((_, wish)) = all.iter().find(|(from, _)| *from == at) {
            sender.wish(Some(*wish));
        }
        let begin = Instant::now();
        let stride = size.0 as usize;
        let (bright, colour) = frame.split_at(stride * size.1 as usize);
        let lines = |bytes| Lines { bytes, stride };
        sender.push(&Seen {
            size,
            bright: lines(bright),
            colour: lines(colour),
            colours,
            at: u64::from(at) * 1_000_000 / u64::from(rate),
        });
        pushes.push(begin.elapsed());
    }
    std::thread::sleep(Duration::from_millis(500));
    let broken = sender.broken();
    drop(sender);

    let packets: Vec<_> = packets.iter().collect();
    let ms = |time: Duration| time.as_secs_f64() * 1000.;
    let of = |mut all: Vec<Duration>, percent: usize| {
        all.sort_unstable();
        all.get(all.len().saturating_sub(1) * percent / 100)
            .map_or(0., |time| ms(*time))
    };
    let mut out = stdout();
    for part in packets.chunk_by(|a, b| a.1.size == b.1.size) {
        let size = part[0].1.size;
        let before = packets.iter().rfind(|one| one.0 < part[0].0);
        let took: Vec<_> = part.iter().map(|one| one.1.took).collect();
        let busy = part.iter().map(|one| one.1.busy).collect();
        let gaps: Vec<_> = part.windows(2).map(|two| two[1].0 - two[0].0).collect();
        let bytes = part.iter().map(|one| one.1.coded.len() as u64).sum::<u64>();
        writeln!(
            out,
            "{}x{} from {} on: {} packets; took first {:.1} p50 {:.1} p95 {:.1} worst {:.1} ms, \
             busy p50 {:.1}; gap before {:.0}, worst {:.0} ms; {} kbit/s, first {} bytes, {} whole",
            size.wide,
            size.high,
            part[0].1.at * u64::from(rate) / 1_000_000,
            part.len(),
            ms(took[0]),
            of(took.clone(), 50),
            of(took.clone(), 95),
            of(took, 100),
            of(busy, 50),
            before.map_or(0., |one| ms(part[0].0 - one.0)),
            of(gaps, 100),
            bytes * 8 * u64::from(rate) / 1000 / part.len() as u64,
            part[0].1.coded.len(),
            part.iter().filter(|one| one.1.key).count(),
        )?;
    }
    writeln!(
        out,
        "{} of {last} pictures went out; push p50 {:.1} worst {:.1} ms; broken: {broken:?}",
        packets.len(),
        of(pushes.clone(), 50),
        of(pushes, 100),
    )?;
    Ok(())
}
