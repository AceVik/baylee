//! Checks and measures what a machine's chips do with video, for a machine
//! that no test reaches by itself (`examples/hardware.rs`). Nothing of it is
//! in what players get.

use std::{
    fmt::Write as _,
    path::PathBuf,
    sync::{Arc, mpsc},
    time::{Duration, Instant},
};

use crate::{
    Codec, Movie, Planes, Setup, Size, Video,
    apart::{Place, Scene, Show, made},
    decode::{self, CALLS, Maker, Reader, Use, digest},
    encode::{self, Aim, Config, Refused},
    file::Picture,
    frame::shallow,
    live::{self, mark::Sent},
    stream::Shape,
    view::{Surface, bytes, show},
};

/// Nothing that works takes as long.
const LIMIT: Duration = Duration::from_secs(60);
/// Pictures in what is made here, and how many of them are different.
const PICTURES: u32 = 60;
const DIFFERENT: u32 = 8;
const START: u64 = 0xCBF2_9CE4_8422_2325;
/// A phone's recording, held upright.
const CHOSEN: &[u8] = include_bytes!("../tests/files/chosen.mp4");

/// What the pictures of the streams in `tests/files` come to. Decoders are
/// exact, so it is the same on every machine.
const TOOLS: [(Codec, u64); 2] = [
    (Codec::Av1, 0xA87B_AF4C_D4FC_CB6D),
    (Codec::H265, 0xB63E_DFB8_8F24_BAF2),
];
const CALLED: [(Codec, u64); 2] = [
    (Codec::H265, 0x5E76_D2A7_C020_0B84),
    (Codec::H264, 0x9104_4F17_049D_E739),
];

enum Said {
    Well(String),
    /// The machine does not have it.
    Missing(Refused),
    Wrong(String),
}

impl From<Refused> for Said {
    fn from(refused: Refused) -> Self {
        Self::Missing(refused)
    }
}

/// Goes through everything and tells it line by line. Whether nothing was
/// wrong. What a machine does not have is not.
pub fn run(sizes: &[(u32, u32)], place: Place, told: &mut dyn FnMut(&str)) -> bool {
    let mut table = Table { told, well: true };
    table.exact();
    table.calls();
    for (wide, high) in sizes {
        if let Ok(size) = Size::new(*wide, *high) {
            table.files(size, place);
        }
    }
    table.lives(place);
    table.chosen(place);
    table.well
}

struct Table<'a> {
    told: &'a mut dyn FnMut(&str),
    well: bool,
}

impl Table<'_> {
    /// Does something on a thread of its own, so that a driver that never
    /// answers is a line like the others.
    fn row<T: Send + 'static>(
        &mut self,
        name: &str,
        work: impl FnOnce() -> (Said, Option<T>) + Send + 'static,
    ) -> Option<T> {
        let (to, from) = mpsc::channel();
        std::thread::spawn(move || to.send(work()));
        let (said, made) = from.recv_timeout(LIMIT).unwrap_or_else(|why| {
            let why = match why {
                mpsc::RecvTimeoutError::Timeout => "does not end",
                mpsc::RecvTimeoutError::Disconnected => "broke off",
            };
            (Said::Wrong(why.into()), None)
        });
        let line = match said {
            Said::Well(text) => format!("well   {name:<30} {text}"),
            Said::Missing(refused) => format!("-      {name:<30} {refused}"),
            Said::Wrong(text) => {
                self.well = false;
                format!("WRONG  {name:<30} {text}")
            }
        };
        (self.told)(&line);
        made
    }

    /// Every decoder with streams that use all a codec has.
    fn exact(&mut self) {
        for (codec, due) in TOOLS {
            let (setup, pictures) = decode::tools(codec);
            let clip = Arc::new(Clip::new(setup, pictures, (0, 0)));
            for maker in Maker::ALL {
                let clip = Arc::clone(&clip);
                self.row(&format!("{codec:?} every tool, {maker:?}"), move || {
                    (clip.decoded(*maker, due), None::<()>)
                });
            }
        }
    }

    /// Every decoder with a call that lost pictures on its way.
    fn calls(&mut self) {
        for (codec, file) in CALLS {
            let due = CALLED.iter().find(|one| one.0 == codec).map(|one| one.1);
            for maker in Maker::ALL.iter().filter(|maker| maker.mends(codec)) {
                self.row(&format!("{codec:?} call, {maker:?}"), move || {
                    let said = call(codec, file, *maker, due.unwrap_or_default());
                    (said.unwrap_or_else(Said::from), None::<()>)
                });
            }
        }
    }

    /// What the encoders make for files, and every decoder with it.
    fn files(&mut self, size: Size, place: Place) {
        let scene: Arc<Vec<Planes>> = Arc::new((0..DIFFERENT).map(|at| scene(size, at)).collect());
        let mut largest = None;
        for codec in [Codec::Av1, Codec::H265, Codec::H264] {
            let mut usual = None;
            for aim in [
                Aim::Quality(55),
                Aim::Quality(35),
                Aim::Quality(75),
                Aim::Bits(8_000_000),
            ] {
                let scene = Arc::clone(&scene);
                let name = format!("{codec:?} {} {aim:?}", size.high);
                let clip = self.row(&name, move || match coded(codec, size, aim, &scene) {
                    Ok((text, clip)) => (Said::Well(text), Some(Arc::new(clip))),
                    Err(said) => (said, None),
                });
                if clip.is_none() {
                    break;
                }
                usual = usual.or(clip);
            }
            let Some(clip) = usual else {
                continue;
            };
            let mut first = 0;
            for maker in Maker::ALL {
                let clip = Arc::clone(&clip);
                let name = format!("{codec:?} {}, {maker:?}", size.high);
                let seen = self.row(&name, move || match clip.times(*maker) {
                    Ok((seen, text)) if first == 0 || seen == first => {
                        (Said::Well(text), Some(seen))
                    }
                    Ok((_, text)) => (Said::Wrong(format!("other pictures, {text}")), None),
                    Err(refused) => (refused.into(), None),
                });
                first = seen.unwrap_or(first);
            }
            largest.get_or_insert(clip);
        }
        if let Some(clip) = largest {
            self.row(&format!("{} through the helper", size.high), move || {
                (clip.shown(place), None::<()>)
            });
        }
    }

    /// Encoders for calls, and whoever reads them in the helper.
    fn lives(&mut self, place: Place) {
        for codec in [Codec::Av1, Codec::H265, Codec::H264] {
            for sizes in [&[(1920, 1080)][..], &[(640, 360), (1280, 720)]] {
                let high = sizes.iter().map(|size| size.1.to_string());
                let high = high.collect::<Vec<_>>().join(", then ");
                self.row(&format!("{codec:?} call made, {high}"), move || {
                    (
                        talk(codec, sizes, place).unwrap_or_else(|said| said),
                        None::<()>,
                    )
                });
            }
        }
    }

    /// A chosen file becomes a message.
    fn chosen(&mut self, place: Place) {
        self.row("a phone's file as a message", move || {
            let name = format!("baylee-hardware-{}.mp4", std::process::id());
            let path: PathBuf = std::env::temp_dir().join(name);
            if std::fs::write(&path, CHOSEN).is_err() {
                return (Said::Wrong("there is no room for it".into()), None::<()>);
            }
            let start = Instant::now();
            let made = made(path.clone(), (0, 1200), 1 << 22, || false, place, |_| ());
            let long = start.elapsed().as_millis();
            let _ = std::fs::remove_file(path);
            let said = made.map(|made| {
                let codec = Movie::read(&made.file, made.file.len());
                let codec = codec.map(|movie| movie.video.setup.codec());
                let bytes = made.file.len();
                format!("{codec:?} {:?}, {bytes} bytes in {long} ms", made.size)
            });
            let none = || Said::Wrong(format!("nothing in {long} ms"));
            (said.map_or_else(none, Said::Well), None)
        });
    }
}

/// Coded pictures that stay.
struct Clip {
    setup: Setup,
    pictures: Vec<(u32, Vec<u8>)>,
    cut: (u32, u32),
}

impl Clip {
    const fn new(setup: Setup, pictures: Vec<(u32, Vec<u8>)>, cut: (u32, u32)) -> Self {
        Self {
            setup,
            pictures,
            cut,
        }
    }

    fn movie(&self) -> Movie<'_> {
        let pictures = self.pictures.iter();
        let pictures = pictures.map(|(ms, coded)| Picture { ms: *ms, coded });
        Movie {
            video: Video {
                setup: self.setup.clone(),
                pictures: pictures.collect(),
                cut: self.cut,
            },
            sound: None,
            ms: self.pictures.iter().map(|one| one.0).max().unwrap_or(0) + 33,
        }
    }

    fn decoded(&self, maker: Maker, due: u64) -> Said {
        match self.times(maker) {
            Ok((seen, text)) if seen == due => Said::Well(format!("exact, {text}")),
            Ok((seen, text)) => Said::Wrong(format!("other pictures ({seen:#X}), {text}")),
            Err(refused) => refused.into(),
        }
    }

    /// What its pictures come to, and how long each took.
    fn times(&self, maker: Maker) -> Result<(u64, String), Refused> {
        let movie = self.movie();
        let size = movie.size().unwrap_or_default();
        let makers = [maker];
        let mut reader = Reader::open_by(&movie, &makers)?;
        let mut out = vec![0; bytes(size)];
        let mut all = START;
        let mut count = 0;
        while reader.next(size, &mut out)?.is_some() {
            all = digest(all, &out);
            count += 1;
        }
        reader.seek(0)?;
        let start = Instant::now();
        while reader.next(size, &mut out)?.is_some() {}
        let each = start.elapsed().as_secs_f64() * 1000. / f64::from(count.max(1));
        let lacks = self.pictures.len().abs_diff(count as usize);
        let mut text = format!("{count} pictures, {each:.1} ms each");
        if lacks > 0 {
            let _ = write!(text, ", {lacks} less than went in");
        }
        Ok((all, text))
    }

    /// The same through the helper and its pipe, as large as it is.
    fn shown(&self, place: Place) -> Said {
        let movie = self.movie();
        let size = movie.size().unwrap_or_default();
        let Ok(file) = movie.write() else {
            return Said::Wrong("it is no file of ours".into());
        };
        let start = Instant::now();
        let Some(show) = Show::received(move || Some(file), size, place) else {
            return Said::Wrong("the helper does not start".into());
        };
        let (mut count, mut first) = (0, None);
        while !show.ended() && start.elapsed() < LIMIT / 2 {
            if show.broken() {
                return Said::Wrong(format!("the helper ended after {count}"));
            }
            if show.next().is_some() {
                count += 1;
                first.get_or_insert_with(Instant::now);
            } else {
                std::thread::sleep(Duration::from_micros(200));
            }
        }
        let Some(first) = first else {
            return Said::Wrong("no picture came".into());
        };
        let each = first.elapsed().as_secs_f64() * 1000. / f64::from((count - 1).max(1));
        let begin = (first - start).as_millis();
        let text = format!("{count} pictures, the first after {begin} ms, {each:.1} ms each");
        if count as usize == self.pictures.len() {
            Said::Well(text)
        } else {
            Said::Wrong(text)
        }
    }
}

/// A call as it arrived, each picture before the next one comes.
fn call(codec: Codec, mut file: &[u8], maker: Maker, due: u64) -> Result<Said, Refused> {
    let mut decoder = None;
    let (mut all, mut count, mut most) = (START, 0, Duration::ZERO);
    let mut sum = Duration::ZERO;
    let mut out = Vec::new();
    while let Some((head, rest)) = file.split_first_chunk::<8>() {
        let [at, len] = [0, 4].map(|from| {
            u32::from_be_bytes([head[from], head[from + 1], head[from + 2], head[from + 3]])
        });
        let (coded, rest) = rest.split_at(len as usize);
        file = rest;
        if decoder.is_none() {
            let damaged = |_| Refused {
                what: "the headers",
                code: 0,
            };
            let setup = Setup::find(codec, coded).map_err(damaged)?;
            let shape: Shape = setup.shape().map_err(damaged)?;
            decoder = Some((maker.open(&setup, shape, Use::Live)?, setup, shape.size));
        }
        let Some((decoder, setup, to)) = &mut decoder else {
            break;
        };
        let Ok((kept, _)) = setup.picture(coded) else {
            return Ok(Said::Wrong(format!("picture {at} cannot be read")));
        };
        out.resize(bytes(*to), 0);
        let start = Instant::now();
        decoder.push(&kept, at)?;
        let came = decoder.take(at, &mut |surface| {
            let size = (to.0 as usize, to.1 as usize);
            show(&Surface { size, ..*surface }, *to, &mut out);
        })?;
        let long = start.elapsed();
        if !came {
            return Ok(Said::Wrong(format!("picture {at} waits for the next one")));
        }
        all = digest(all, &out);
        (count, sum, most) = (count + 1, sum + long, most.max(long));
    }
    let [each, most] = [sum / count.max(1), most].map(|long| long.as_secs_f64() * 1000.);
    let text = format!("{count} pictures, {each:.1} ms each, {most:.1} at most");
    Ok(if all == due {
        Said::Well(format!("exact, {text}"))
    } else {
        Said::Wrong(format!("other pictures ({all:#X}), {text}"))
    })
}

/// Codes the pictures to and fro for a file, and looks what became of them.
fn coded(codec: Codec, size: Size, aim: Aim, scene: &[Planes]) -> Result<(String, Clip), Said> {
    let rate = 30;
    let mut encoder = encode::open(codec, Config { size, rate, aim })?;
    let mut packets = Vec::new();
    let start = Instant::now();
    for at in 0..PICTURES {
        encoder.push(&scene[place(at)], at * 1000 / rate, at == 0, &mut packets)?;
    }
    encoder.finish(&mut packets)?;
    let each = start.elapsed().as_secs_f64() * 1000. / f64::from(PICTURES);
    let all: usize = packets.iter().map(|packet| packet.coded.len()).sum();
    let bits = all as f64 * 8. * f64::from(rate) / f64::from(PICTURES) / 1e6;
    let broken = |what: &str| Said::Wrong(format!("{what}, {each:.1} ms each, {bits:.1} Mbit/s"));
    if packets.len() != PICTURES as usize {
        return Err(broken(&format!("{} packets", packets.len())));
    }
    let setup = Setup::find(codec, &packets[0].coded).map_err(|_| broken("no headers"))?;
    let kept = packets.iter().map(|packet| {
        let kept = setup.picture(&packet.coded).ok()?;
        Some((packet.ms, kept.0))
    });
    let kept: Option<Vec<_>> = kept.collect();
    let kept = kept.ok_or_else(|| broken("a picture that is none of ours"))?;
    let of = setup
        .shape()
        .map_err(|_| broken("headers that are none of ours"))?;
    let cut = (of.size.0 - size.wide, of.size.1 - size.high);
    let clip = Clip::new(setup, kept, cut);
    let near = clip.near(size, scene).map_err(|what| broken(&what))?;
    let mut text = format!("{each:.1} ms each, {bits:.1} Mbit/s, {near:.1} dB");
    let all = decode::qualities(&clip.setup, &clip.pictures);
    if let Some((least, most)) = all.iter().min().zip(all.iter().max()) {
        let _ = write!(text, ", {least} to {most} of 255");
    }
    Ok((text, clip))
}

impl Clip {
    /// How near its light is to what went in.
    fn near(&self, size: Size, scene: &[Planes]) -> Result<f64, String> {
        let movie = self.movie();
        let mut reader = Reader::open(&movie).map_err(|refused| refused.to_string())?;
        let to = (size.wide, size.high);
        let mut out = vec![0; bytes(to)];
        let mut line = vec![0; size.wide as usize];
        let (mut off, mut count) = (0, 0u64);
        for at in 0..PICTURES {
            let told = reader.next(to, &mut out).map_err(|r| r.to_string())?;
            if told != Some(at * 1000 / 30) {
                return Err(format!("picture {at} is shown at {told:?}"));
            }
            if at % 7 != 0 {
                continue;
            }
            let light = scene[place(at)].bright();
            for (from, is) in light.zip(out.chunks(line.len())) {
                shallow(from, &mut line);
                let apart = line.iter().zip(is).map(|(a, b)| u64::from(a.abs_diff(*b)));
                off += apart.map(|off| off * off).sum::<u64>();
                count += is.len() as u64;
            }
        }
        let mean = off.max(1) as f64 / count as f64;
        Ok(10. * (255. * 255. / mean).log10())
    }
}

/// Speaks to somebody: everything is coded at once and seen at once.
fn talk(codec: Codec, sizes: &'static [(u32, u32)], place: Place) -> Result<Said, Said> {
    let wrong = |what: &str| Said::Wrong(what.into());
    let mut sent = Sent::new(0);
    let mut watcher = None;
    let (mut coding, mut seeing) = (Duration::ZERO, Duration::ZERO);
    let (mut count, mut all, mut at) = (0, 0, 0);
    for size in sizes {
        let size = Size::new(size.0, size.1).map_err(|_| wrong("no size"))?;
        let pictures: Vec<Vec<u8>> = (0..DIFFERENT).map(|at| nv12(&scene(size, at))).collect();
        let (rate, bits) = (30, 6_000_000);
        let mut coder = live::open(codec, live::Aim { size, rate, bits })?;
        sent.anew(coder.keeps());
        if watcher.is_none() {
            let largest = sizes.last().copied().unwrap_or_default();
            let started = Scene::start(largest, place);
            watcher = Some(started.ok_or_else(|| wrong("the helper does not start"))?);
        }
        let Some(watcher) = &watcher else {
            break;
        };
        for picture in 0..PICTURES {
            let how = sent.next();
            let mut coded = Vec::new();
            let start = Instant::now();
            let made = coder.code(&pictures[self::place(picture)], how, &mut coded)?;
            coding += start.elapsed();
            all += 1;
            at += 3000;
            if coded.is_empty() {
                continue;
            }
            sent.made(how, made).write(codec, &mut coded);
            let start = Instant::now();
            watcher.push(codec, at, &coded);
            // So much later every picture is due.
            while watcher
                .picture(Instant::now() + Duration::from_secs(5), None)
                .is_none()
            {
                if watcher.broken() || start.elapsed() > LIMIT / 10 {
                    return Err(Said::Wrong(format!("picture {all} does not come")));
                }
                std::thread::sleep(Duration::from_micros(100));
            }
            seeing += start.elapsed();
            count += 1;
        }
    }
    let [coding, seeing] =
        [coding / all.max(1), seeing / count.max(1)].map(|long| long.as_secs_f64() * 1000.);
    Ok(Said::Well(format!(
        "{count} of {all} pictures, {coding:.1} ms to make and {seeing:.1} to see"
    )))
}

/// Which of the pictures is shown then: they run to and fro.
const fn place(at: u32) -> usize {
    let at = at % (2 * DIFFERENT - 2);
    (if at < DIFFERENT {
        at
    } else {
        2 * DIFFERENT - 2 - at
    }) as usize
}

fn nv12(planes: &Planes) -> Vec<u8> {
    let Size { wide, high } = planes.size();
    let mut out = vec![0; bytes((wide, high))];
    let lines = planes.bright().chain(planes.colour());
    for (to, from) in out.chunks_mut(wide as usize).zip(lines) {
        shallow(from, to);
    }
    out
}

/// Clouds of every size that pass by, with a little grain: about as hard for
/// an encoder as what a camera sees.
fn scene(size: Size, at: u32) -> Planes {
    /// A number for a place, always the same.
    fn noise(x: u32, y: u32, kind: u32) -> f32 {
        let mut all = x
            .wrapping_mul(0x9E37_79B1)
            .wrapping_add(y.wrapping_mul(0x85EB_CA77))
            .wrapping_add(kind.wrapping_mul(0xC2B2_AE3D));
        all = (all ^ (all >> 15)).wrapping_mul(0x2C1B_3C6D);
        all = (all ^ (all >> 12)).wrapping_mul(0x297A_2D39);
        ((all ^ (all >> 15)) & 0xFFFF) as f32 / 65_535. - 0.5
    }
    /// Numbers a power of two apart, and what lies between them.
    fn cloud(x: u32, y: u32, wide: u32, kind: u32) -> f32 {
        let (left, top) = (x >> wide, y >> wide);
        let part = |at: u32| (at & ((1 << wide) - 1)) as f32 / (1 << wide) as f32;
        let (across, down) = (part(x), part(y));
        let line = |y: u32| {
            let (a, b) = (noise(left, y, kind), noise(left + 1, y, kind));
            a + (b - a) * across
        };
        line(top) + (line(top + 1) - line(top)) * down
    }
    let mut planes = Planes::new(size);
    let wide = size.wide as usize;
    let bright = size.area() as usize;
    let samples = planes.samples_mut();
    let (light, colour) = samples.split_at_mut(bright);
    for (y, line) in (0..).zip(light.chunks_mut(wide)) {
        for (x, sample) in (0..).zip(line) {
            let (x_at, y_at) = (x + at * 5, y + at * 2);
            let all = cloud(x_at, y_at, 7, 1) * 420.
                + cloud(x_at, y_at, 4, 2) * 180.
                + cloud(x_at, y_at, 2, 3) * 60.
                + noise(x, y, 10 + at) * 32.;
            *sample = ((500. + all).clamp(64., 940.) as u16) << 6;
        }
    }
    for (y, line) in (0..).zip(colour.chunks_mut(wide)) {
        for (x, sample) in (0..).zip(line) {
            let all = cloud(x / 2 + at * 2, y + at, 6, 4 + x % 2) * 300.;
            *sample = ((512. + all) as u16) << 6;
        }
    }
    planes
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What is here on this machine does what it should, and what nobody
    /// answers is said as well.
    #[test]
    fn a_machine_is_measured_line_by_line() {
        if crate::alone("measure::tests::a_machine_is_measured_line_by_line") {
            return;
        }
        let mut lines = Vec::new();
        let well = run(&[(640, 360)], Place::Thread, &mut |line| {
            println!("{line}");
            lines.push(line.to_owned());
        });
        assert!(well);
        let has = |what: &str| lines.iter().any(|line| line.contains(what));
        assert!(has("Av1 every tool, Own") && has("a phone's file"));
    }

    #[test]
    fn a_stream_says_how_good_its_pictures_are() {
        let (setup, pictures) = decode::tools(Codec::Av1);
        let all = decode::qualities(&setup, &pictures);
        // Two of them are not shown when they are made.
        assert!(all.len() == 38 && all.iter().all(|one| *one > 0), "{all:?}");
        let (setup, pictures) = decode::tools(Codec::H265);
        assert!(decode::qualities(&setup, &pictures).is_empty());
    }

    #[test]
    fn what_breaks_off_is_a_line() {
        let mut lines = Vec::new();
        let mut told = |line: &str| lines.push(line.to_owned());
        let mut table = Table {
            told: &mut told,
            well: true,
        };
        let none = table.row("it", || -> (Said, Option<()>) {
            panic!("as a driver does")
        });
        assert!(none.is_none() && !table.well);
        assert!(lines[0].starts_with("WRONG  it") && lines[0].ends_with("broke off"));
    }
}
