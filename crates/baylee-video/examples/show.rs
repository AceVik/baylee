//! Shows a call's pictures through the locked process, as a client does, and
//! says how long each took from its coded bytes to the pixels:
//!
//! ```sh
//! cargo run --release -p baylee-video --example show -- \
//!     av1 30 1280x720:1500:a.nv12 1920x1080:3000:b.nv12
//! ```
//!
//! Each of the files is a part of the call in a size of its own. This
//! machine's encoder makes the pictures before anything is measured. At the
//! end comes half a second of silence, and all of it at once.

use std::{
    error::Error,
    io::Write,
    time::{Duration, Instant},
};

use baylee_video::{
    Codec, Size,
    apart::{Place, Scene, helper_if_asked},
    live::{Aim, mark::Sent, open},
};

struct Part {
    name: String,
    coded: Vec<Vec<u8>>,
}

fn part(codec: Codec, rate: u32, word: &str, sent: &mut Sent) -> Result<Part, Box<dyn Error>> {
    let mut words = word.splitn(3, ':');
    let (size, bits) = (words.next().ok_or("size")?, words.next().ok_or("kbit/s")?);
    let raw = std::fs::read(words.next().ok_or("file")?)?;
    let (wide, high) = size.split_once('x').ok_or("size")?;
    let size = Size::new(wide.parse()?, high.parse()?)?;
    let bits = bits.parse::<u32>()? * 1000;
    let mut coder = open(codec, Aim { size, rate, bits })?;
    sent.anew(coder.keeps());
    let mut coded = Vec::new();
    for frame in raw.chunks_exact(size.area() as usize * 3 / 2).take(150) {
        let how = sent.next();
        let mut out = Vec::new();
        let made = coder.code(frame, how, &mut out)?;
        if !out.is_empty() {
            sent.made(how, made).write(codec, &mut out);
            coded.push(out);
        }
    }
    let name = word.rsplit_once(':').map_or(word, |(name, _)| name);
    Ok(Part {
        name: name.to_owned(),
        coded,
    })
}

/// Waits for the next picture, and how long that took.
fn next(scene: &Scene, old: Option<Vec<u8>>) -> Result<(Duration, Vec<u8>), Box<dyn Error>> {
    let begun = Instant::now();
    let mut old = old;
    loop {
        // As if its time had come.
        let now = Instant::now() + Duration::from_secs(5);
        if let Some(picture) = scene.picture(now, old.take()) {
            return Ok((begun.elapsed(), picture.nv12));
        }
        if scene.broken() || begun.elapsed().as_secs() > 9 {
            return Err("it broke off".into());
        }
        std::thread::sleep(Duration::from_micros(100));
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    if helper_if_asked(|| ()) {
        return Ok(());
    }
    let words: Vec<String> = std::env::args().skip(1).collect();
    let [codec, rate, parts @ ..] = &words[..] else {
        return Err("codec rate WxH:kbit/s:file…".into());
    };
    let codec = match codec.as_str() {
        "av1" => Codec::Av1,
        "h265" => Codec::H265,
        _ => Codec::H264,
    };
    let rate: u32 = rate.parse()?;
    let mut sent = Sent::new(0);
    let parts = parts.iter().map(|word| part(codec, rate, word, &mut sent));
    let parts = parts.collect::<Result<Vec<_>, _>>()?;
    let mut out = std::io::stdout();
    let scene = Scene::start((3840, 2160), Place::Process).ok_or("no process")?;
    let (mut at, mut old) = (0, None);
    let mut due = Instant::now();
    let mut push = |coded: &[u8]| {
        at += 1;
        scene.push(codec, at * 90_000 / u64::from(rate), coded);
    };
    for part in &parts {
        let mut took = Vec::new();
        for coded in &part.coded {
            std::thread::sleep(due.saturating_duration_since(Instant::now()));
            due = Instant::now().max(due) + Duration::from_secs(1) / rate;
            push(coded);
            let (time, pixels) = next(&scene, old.take())?;
            took.push(time.as_secs_f64() * 1000.);
            old = Some(pixels);
        }
        let first = took.remove(0);
        took.sort_by(f64::total_cmp);
        let of = |share: usize| took[(took.len() - 1) * share / 100];
        writeln!(
            out,
            "{codec:?} {}: p50 {:.1} p95 {:.1} p99 {:.1} worst {:.1} ms, first {first:.0}; \
             could read {} a second",
            part.name,
            of(50),
            of(95),
            of(99),
            of(100),
            scene.pace(),
        )?;
    }
    // All of half a second at once, with one before it that begins anew.
    let last = &parts[parts.len() - 1].coded;
    let many = rate as usize / 2;
    let begun = Instant::now();
    for coded in &last[..many] {
        push(coded);
    }
    let (mut count, mut done) = (0, begun);
    while done.elapsed() < Duration::from_millis(500) {
        if scene
            .picture(Instant::now() + Duration::from_secs(5), None)
            .is_some()
        {
            (count, done) = (count + 1, Instant::now());
        }
        std::thread::sleep(Duration::from_micros(200));
    }
    let time = (done - begun).as_secs_f64() * 1000.;
    writeln!(
        out,
        "  {many} at once: the newest after {time:.0} ms, {count} seen on the way"
    )?;
    Ok(())
}
