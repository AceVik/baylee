//! Decodes a received video as its player does, and says how quickly:
//!
//! ```sh
//! cargo run --release -p baylee-video --example play -- in.webm [wide high] [out.nv12]
//! ```
//!
//! `BAYLEE_VIDEO_MAKER=own` leaves it to that one, whatever else there is.

use std::{error::Error, io::Write, time::Instant};

use baylee_video::{
    Movie,
    decode::{Maker, Reader},
    view::within,
};

fn main() -> Result<(), Box<dyn Error>> {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let (from, rest) = words.split_first().ok_or("in [wide high] [out.nv12]")?;
    let bytes = std::fs::read(from)?;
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
    let room = match rest {
        [wide, high, ..] => (wide.parse()?, high.parse()?),
        _ => (u32::MAX, u32::MAX),
    };
    let to = within(reader.size(), room);
    let mut file = rest.get(2).map(std::fs::File::create).transpose()?;
    let (mut out, mut count, mut first, mut worst) = (Vec::new(), 0u32, None, 0.);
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
