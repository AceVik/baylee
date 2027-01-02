//! Reads a file as a message's source and puts its pictures or its sound out
//! raw, to be looked at or measured:
//!
//! ```sh
//! cargo run --release -p baylee-video --example source -- in.mov 1080 pictures |
//!     ffplay -f rawvideo -pix_fmt p010le -video_size 1920x1080 -
//! ```

use std::{
    error::Error,
    io::{Write, stderr, stdout},
    path::Path,
    time::Instant,
};

use baylee_video::{
    Planes,
    source::{Clip, Part},
};

fn main() -> Result<(), Box<dyn Error>> {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let (path, short, what) = match &words[..] {
        [path, short, what, ..] => (Path::new(path), short.parse()?, what.as_str()),
        _ => return Err("file short-side pictures|sound|none [from ms]".into()),
    };
    let begin = Instant::now();
    let clip = Clip::open(path)?;
    let look = clip.look();
    let size = look.fit(short).ok_or("its form")?;
    let number = |at: usize, or| words.get(at).map_or(Ok(or), |w| w.parse::<u32>());
    let from = number(3, 0)?;
    let part = Part {
        size,
        from,
        ms: number(4, look.ms - from)?,
    };
    writeln!(stderr(), "{look:?}, {} a second, {part:?}", look.rate())?;
    writeln!(stderr(), "opened in {:.2?}", begin.elapsed())?;
    let begin = Instant::now();
    let mut source = clip.read(part)?;
    let (mut planes, mut times) = (Planes::new(size), Vec::new());
    let mut out = stdout().lock();
    while let Some(ms) = source.picture(&mut planes)? {
        times.push(ms);
        if what == "pictures" {
            let bytes: Vec<u8> = planes
                .samples_mut()
                .iter()
                .flat_map(|s| s.to_le_bytes())
                .collect();
            out.write_all(&bytes)?;
        }
    }
    let took = begin.elapsed();
    let mut sound = Vec::new();
    while source.sound(&mut sound)? {}
    if what == "sound" {
        let bytes: Vec<u8> = sound.iter().flat_map(|s| s.to_le_bytes()).collect();
        out.write_all(&bytes)?;
    }
    let steps: Vec<u32> = times.windows(2).map(|w| w[1] - w[0]).collect();
    writeln!(
        stderr(),
        "{} pictures in {took:.2?}, from {:?} to {:?}, {:?} to {:?} ms apart; {} samples of sound in {:.2?}",
        times.len(),
        times.first(),
        times.last(),
        steps.iter().min(),
        steps.iter().max(),
        sound.len(),
        begin.elapsed().saturating_sub(took),
    )?;
    Ok(())
}
