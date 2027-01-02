//! Sends pictures through this machine's encoder as a call does, one every
//! so often, and says how long each took and how much it weighs:
//!
//! ```sh
//! ffmpeg -i in.mkv -f rawvideo -pix_fmt nv12 - |
//!     cargo run --release -p baylee-video --example live -- av1 1280x720 30 600 out.webm
//! ```
//!
//! Words behind that: `fast` does not wait for the next picture's time,
//! `loose` makes every second picture one that no other needs, `halve` loses
//! those, and
//! `lose=40+5,90+2` loses five from the fortieth on and then two, on a line
//! where a word takes `trip=4` pictures there and back. What could be shown
//! then is in the file, with `anew` for a decoder that has to begin anew each
//! time, or everything that was sent with `whole`. With
//! `turn=60:300` there are 300 kbit/s from the sixtieth on.

use std::{
    collections::VecDeque,
    error::Error,
    io::{Read, Write, stdin, stdout},
    time::{Duration, Instant},
};

use baylee_video::{
    Codec, Movie, Setup, Size, Video,
    file::Picture,
    live::{
        Aim, From,
        mark::{Had, Mark, Sent, Verdict},
        open,
    },
};

#[allow(clippy::too_many_lines)] // one run, step after step
fn main() -> Result<(), Box<dyn Error>> {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let [codec, size, rate, bits, to, more @ ..] = &words[..] else {
        return Err("codec WxH rate kbit/s file [fast] [loose] [lose=N+M] [trip=N] [whole]".into());
    };
    let codec = match codec.as_str() {
        "av1" => Codec::Av1,
        "h265" => Codec::H265,
        _ => Codec::H264,
    };
    let (wide, high) = size.split_once('x').ok_or("size")?;
    let size = Size::new(wide.parse()?, high.parse()?)?;
    let rate: u32 = rate.parse()?;
    let bits = bits.parse::<u32>()? * 1000;
    let has = |word: &str| more.iter().any(|one| one == word);
    let value = |word: &str| more.iter().find_map(|one| one.strip_prefix(word));
    let mut lost = Vec::new();
    for lose in value("lose=").into_iter().flat_map(|all| all.split(',')) {
        let (from, many) = lose.split_once('+').ok_or("lose")?;
        let from: u32 = from.parse()?;
        lost.extend(from..from + many.parse::<u32>()?);
    }
    let turn = value("turn=").and_then(|turn| turn.split_once(':'));
    let turn =
        turn.map(|(at, bits)| Ok::<_, std::num::ParseIntError>((at.parse()?, bits.parse()?)));
    let (turn, less): (u32, u32) = turn.transpose()?.unwrap_or((u32::MAX, 0));
    let trip: u32 = value("trip=").unwrap_or("4").parse()?;

    let mut frames = Vec::new();
    let mut frame = vec![0; size.area() as usize * 3 / 2];
    let mut input = stdin().lock();
    // All of them first: reading is not what is measured.
    while input.read_exact(&mut frame).is_ok() {
        frames.push(frame.clone());
    }

    let aim = Aim { size, rate, bits };
    let begin = Instant::now();
    let mut coder = open(codec, aim)?;
    let opened = begin.elapsed();
    let (mut took, mut packets) = (Vec::new(), Vec::new());
    let (mut sent, mut had) = (Sent::new(coder.keeps()), Had::new(!has("anew")));
    sent.loose(has("loose"));
    // What the other side says is on its way for a while.
    let (mut words, mut asked) = (VecDeque::new(), 0);
    let (mut mended, mut whole, mut left) = (0, 0, 0);
    let pace = Duration::from_secs(1) / rate;
    let start = Instant::now();
    for (at, frame) in (0..).zip(&frames) {
        if !has("fast") {
            let due = start + pace * at;
            std::thread::sleep(due.saturating_duration_since(Instant::now()));
        }
        while let Some((_, said, asks)) = words.pop_front_if(|(due, _, _)| *due <= at) {
            sent.arrived(said);
            if asks {
                sent.mend();
            }
        }
        let one = Instant::now();
        if at == turn {
            let bits = less * 1000;
            coder.aim(Aim { bits, ..aim })?;
        }
        let how = sent.next();
        let mut coded = Vec::new();
        let made = coder.code(frame, how, &mut coded)?;
        took.push(one.elapsed());
        if coded.is_empty() {
            left += 1;
            continue;
        }
        sent.made(how, made).write(codec, &mut coded);
        whole += u32::from(made.key);
        mended += u32::from(!made.key && matches!(how.from, From::Kept(_)));
        let mut good = false;
        let mut asks = false;
        if !(lost.contains(&at) || made.loose && has("halve")) {
            let mark = Mark::read(codec, &mut coded.as_slice()).ok_or("a mark")?;
            let (verdict, name) = had.judge(mark);
            good = verdict == Verdict::Good;
            if good {
                had.read(name, mark);
            } else if at >= asked {
                asks = true;
                asked = at + trip + 1;
            }
        }
        words.push_back((at + trip, had.last(), asks));
        packets.push((at, coded, good));
    }

    let setup = Setup::find(codec, &packets.first().ok_or("no pictures")?.1)?;
    // A file begins at its beginning, even if the encoder left that out.
    let begin = packets[0].0;
    let mut kept = Vec::new();
    for (at, coded, good) in &packets {
        if *good || has("whole") {
            let mut coded = coded.as_slice();
            Mark::read(codec, &mut coded).ok_or("a mark")?;
            kept.push(((at - begin) * 1000 / rate, setup.picture(coded)?.0));
        }
    }
    let count = u32::try_from(frames.len())?;
    let coded = setup.shape()?.size;
    let movie = Movie {
        video: Video {
            setup,
            pictures: kept
                .iter()
                .map(|(ms, coded)| Picture { ms: *ms, coded })
                .collect(),
            cut: (coded.0 - size.wide, coded.1 - size.high),
        },
        sound: None,
        ms: count * 1000 / rate,
    };
    std::fs::write(to, movie.write()?)?;

    if has("each") {
        for (at, coded, _) in &packets {
            write!(stdout(), "{at}:{} ", coded.len())?;
        }
    }
    // What a picture weighs, and how much of a picture's time that is.
    let weight = |coded: &[u8]| f64::from(u32::try_from(coded.len()).unwrap_or(u32::MAX)) * 8.;
    let all: f64 = packets.iter().map(|(_, coded, _)| weight(coded)).sum();
    let share = |coded: &[u8]| weight(coded) * f64::from(rate) / f64::from(bits);
    let mut weights: Vec<f64> = packets.iter().map(|(_, coded, _)| share(coded)).collect();
    let first = weights.remove(0);
    weights.sort_by(f64::total_cmp);
    let (first_took, mut took) = (took[0], took.split_off(1));
    took.sort_unstable();
    let at = |percent: usize| took[(took.len() - 1) * percent / 100].as_secs_f64() * 1000.;
    writeln!(
        stdout(),
        "{:.0} kbit/s; delay p50 {:.1} p95 {:.1} p99 {:.1} worst {:.1} ms, first {:.1}, open {:.0}; \
         weight first {first:.1} p99 {:.1} worst {:.1}; {whole} whole, {mended} mended, {left} left out, {} shown",
        all / 1000. * f64::from(rate) / f64::from(count),
        at(50),
        at(95),
        at(99),
        at(100),
        first_took.as_secs_f64() * 1000.,
        opened.as_secs_f64() * 1000.,
        weights[(weights.len() - 1) * 99 / 100],
        weights[weights.len() - 1],
        packets.iter().filter(|(_, _, good)| *good).count(),
    )?;
    Ok(())
}
