//! Decodes a received video as its player does, and says how quickly:
//!
//! ```sh
//! cargo run --release -p baylee-video --example play -- in.webm [wide high] [out.nv12]
//! ```
//!
//! `BAYLEE_VIDEO_APART=1` does it in a process of its own, as the client does.
//! `BAYLEE_VIDEO_MAKER=own` leaves it to that one, whatever else there is.

use std::{error::Error, io::Write, time::Instant};

use baylee_video::{
    Movie,
    apart::{Place, Show, helper_if_asked},
    decode::{Maker, Reader},
    view::{bytes as size_of, within},
};

/// As quickly as the pictures come over.
fn apart(bytes: Vec<u8>, room: (u32, u32)) -> Result<(), Box<dyn Error>> {
    let begin = Instant::now();
    let show = Show::received(|| Some(bytes), room, Place::Process).ok_or("no process")?;
    let (mut count, mut first, mut heard, mut at, mut old) = (0u32, None, None, 0, None);
    while !show.ended() {
        if show.broken() {
            return Err("it broke off".into());
        }
        if heard.is_none() && show.heard().is_some() {
            heard = Some(begin.elapsed());
        }
        // One at a time, or those in between would be left out.
        if let Some(picture) = show.picture(at, old.take()) {
            first.get_or_insert_with(|| begin.elapsed());
            count += 1;
            old = Some(picture.nv12);
        } else if show.ready() {
            at += 1;
        } else {
            std::thread::sleep(std::time::Duration::from_micros(200));
        }
    }
    let first = first.unwrap_or_default();
    writeln!(
        std::io::stdout(),
        "apart: {count} pictures, {:.0} in a second; first {first:.1?}, sound {:.1?}",
        f64::from(count) / begin.elapsed().saturating_sub(first).as_secs_f64(),
        heard.unwrap_or_default(),
    )?;
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    if helper_if_asked(|| ()) {
        return Ok(());
    }
    let words: Vec<String> = std::env::args().skip(1).collect();
    let (from, rest) = words.split_first().ok_or("in [wide high] [out.nv12]")?;
    let bytes = std::fs::read(from)?;
    let room = match rest {
        [wide, high, ..] => (wide.parse()?, high.parse()?),
        _ => (u32::MAX, u32::MAX),
    };
    if std::env::var_os("BAYLEE_VIDEO_APART").is_some() {
        return apart(bytes, room);
    }
    let begin = Instant::now();
    let movie = Movie::read(&bytes, 64 << 20)?;
    let read = begin.elapsed();
    let named = std::env::var("BAYLEE_VIDEO_MAKER").unwrap_or_default();
    let makers: Vec<Maker> = Maker::ALL
        .iter()
        .copied()
        .filter(|maker| named.is_empty() || format!("{maker:?}").eq_ignore_ascii_case(&named))
        .collect();
    let mut reader = Reader::open_by(&movie, &makers)?;
    let open = begin.elapsed();
    let to = within(reader.size(), room);
    let mut file = rest.get(2).map(std::fs::File::create).transpose()?;
    let (mut count, mut first, mut worst) = (0u32, None, 0.);
    let mut out = vec![0; size_of(to)];
    let start = Instant::now();
    let mut last = start;
    while reader.next(to, &mut out)?.is_some() {
        count += 1;
        let now = Instant::now();
        first.get_or_insert_with(|| begin.elapsed());
        if count > 1 {
            worst = f64::max(worst, (now - last).as_secs_f64() * 1000.);
        }
        last = now;
        if let Some(file) = &mut file {
            file.write_all(&out)?;
        }
    }
    writeln!(
        std::io::stdout(),
        "{:?}, {:?} as {to:?}: {count} pictures, {:.0} in a second, the slowest {worst:.1} ms; read {read:.1?}, open {open:.1?}, first {:.1?}",
        reader.maker(),
        reader.size(),
        f64::from(count) / start.elapsed().as_secs_f64(),
        first.unwrap_or_default(),
    )?;
    Ok(())
}
