//! Sends pictures through this machine's encoder and writes the file a
//! message would be, to be measured against the source:
//!
//! ```sh
//! ffmpeg -i in.mkv -f rawvideo -pix_fmt p010le - |
//!     cargo run --release -p baylee-video --example encode -- h265 1920x1080 30 quality=60 out.mp4
//! ```

use std::{
    error::Error,
    io::{Read, Write, stdin, stdout},
    time::{Duration, Instant},
};

use baylee_video::{
    Codec, Movie, Planes, Setup, Size, Video,
    encode::{Aim, Config, open},
    file::Picture,
};

fn main() -> Result<(), Box<dyn Error>> {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let [codec, size, rate, aim, to] = &words[..] else {
        return Err("codec WxH rate quality=N|bits=N|live=N file".into());
    };
    let codec = match codec.as_str() {
        "av1" => Codec::Av1,
        "h265" => Codec::H265,
        _ => Codec::H264,
    };
    let (wide, high) = size.split_once('x').ok_or("size")?;
    let (wide, high): (u32, u32) = (wide.parse()?, high.parse()?);
    let size = Size::new(wide, high)?;
    let rate: u32 = rate.parse()?;
    let (aim, number) = aim.split_once('=').ok_or("aim")?;
    let aim = match aim {
        "quality" => Aim::Quality(number.parse()?),
        "bits" => Aim::Bits(number.parse()?),
        _ => Aim::Live(number.parse()?),
    };
    let live = matches!(aim, Aim::Live(_));

    let mut bytes = vec![0; planes_len(size)];
    let (mut frames, mut input) = (Vec::new(), stdin().lock());
    // All of them first: reading is not what is measured.
    while input.read_exact(&mut bytes).is_ok() {
        let mut planes = Planes::new(size);
        for (to, from) in planes
            .samples_mut()
            .iter_mut()
            .zip(bytes.as_chunks::<2>().0)
        {
            *to = u16::from_le_bytes(*from);
        }
        frames.push(planes);
    }

    let begin = Instant::now();
    let mut encoder = open(codec, Config { size, rate, aim })?;
    let opened = begin.elapsed();
    let (mut packets, mut slowest) = (Vec::new(), Duration::ZERO);
    let start = Instant::now();
    for (at, frame) in frames.iter().enumerate() {
        let (one, had) = (Instant::now(), packets.len());
        encoder.push(
            frame,
            u32::try_from(at)? * 1000 / rate,
            at == 0,
            &mut packets,
        )?;
        if live {
            while packets.len() == had && one.elapsed() < Duration::from_secs(1) {
                std::thread::sleep(Duration::from_micros(200));
                encoder.finish(&mut packets)?;
            }
            slowest = slowest.max(one.elapsed());
        }
    }
    encoder.finish(&mut packets)?;
    let took = start.elapsed();

    let setup = Setup::find(codec, &packets.first().ok_or("nothing came out")?.coded)?;
    let mut kept = Vec::new();
    for packet in &packets {
        kept.push((packet.ms, setup.picture(&packet.coded)?.0));
    }
    let count = frames.len();
    let ms = u32::try_from(count)? * 1000 / rate;
    let coded = setup.shape()?.size;
    let movie = Movie {
        video: Video {
            setup,
            pictures: kept
                .iter()
                .map(|(ms, coded)| Picture { ms: *ms, coded })
                .collect(),
            cut: (coded.0 - wide, coded.1 - high),
        },
        sound: None,
        ms,
    };
    let file = movie.write()?;
    std::fs::write(to, &file)?;
    writeln!(
        stdout(),
        "{} pictures in, {} out, {} bytes, {:.0} kbit/s, {:.1} a second, opened in {:.0} ms, slowest {:.1} ms",
        count,
        packets.len(),
        file.len(),
        f64::from(u32::try_from(file.len())?) * 8.0 / f64::from(ms),
        f64::from(u32::try_from(count)?) / took.as_secs_f64(),
        opened.as_secs_f64() * 1000.0,
        slowest.as_secs_f64() * 1000.0,
    )?;
    Ok(())
}

fn planes_len(size: Size) -> usize {
    size.area() as usize * 3
}
