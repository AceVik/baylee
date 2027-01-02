//! Reading and making pictures in a process of its own.
//!
//! On a desktop the client starts its own executable again as
//! `--chat-picture`. That process gets one order and one file on its standard
//! input, and answers with pixels or with a finished picture; it has no
//! arguments, no environment and nothing to open. A file that makes a decoder
//! fail, hang or ask for all the memory there is costs that process, and the
//! client shows that the picture could not be read.
//!
//! Every codec behind it is safe Rust, so on a phone, which starts no second
//! process, the same code runs on a thread and speaks the same way over a
//! pipe.
//!
//! What comes back is checked as if somebody else had written it: sizes
//! against what was asked for, a finished picture by the reader that a
//! friend's client would use.

use super::source;
use crate::social::media::{
    pictures::{Cut, within},
    worker::FLAG,
};
use baylee_avif::picture::{
    Film, MAX_MOVING_SIDE, MAX_SIDE,
    encode::{self, Work},
    file::Picture,
};
use baylee_client_core::social::media::Description;
use image::{Rgb, RgbImage, RgbaImage, codecs::jpeg::JpegEncoder, imageops::FilterType};
use serde::{Deserialize, Serialize};
use std::io::{self, Read, Write};
use std::sync::mpsc;
use std::time::{Duration, Instant};

/// The most an order has.
const MOST_ORDER: usize = 1024;
/// The most a file has, a player's own included.
const MOST_FILE: usize = 64 << 20;
/// Central's bound on a report's copy.
const MOST_EXHIBIT: usize = 4 << 20;
/// How long the next answer may take: the first look at a photograph of 64
/// megapixels on a slow device, or a second of film.
const PATIENCE: Duration = Duration::from_secs(40);
/// Samples of the tiny preview.
const PREVIEW: usize = 36;
/// The word that a finished picture follows; below it are hundredths.
const MADE: u8 = 200;

/// What is asked for.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(crate) enum Order {
    /// The frames of a received picture that is described like this, no side
    /// longer than `side`. They come over and over if it moves.
    Show {
        size: (u32, u32),
        frames: usize,
        ms: u32,
        side: u32,
    },
    /// The same of any file the player chose, as large as it may be sent.
    Open,
    /// That file as a picture to send, in at most `limit` bytes.
    Make { cut: Cut, limit: usize },
    /// A received picture as a JPEG, for somebody who decides about a report.
    Exhibit {
        size: (u32, u32),
        frames: usize,
        ms: u32,
    },
}

/// A picture to send.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Made {
    pub bytes: Vec<u8>,
    pub size: (u32, u32),
    /// One for a still.
    pub frames: usize,
    pub ms: u32,
    /// Four by three pixels of it.
    pub preview: Vec<u8>,
}

/// The bytes of a file, shared or wiped when they are dropped.
pub(crate) trait File: std::ops::Deref<Target = Vec<u8>> + Send + 'static {}
impl<T: std::ops::Deref<Target = Vec<u8>> + Send + 'static> File for T {}

impl Order {
    /// The frames of a received picture, no side longer than `side`.
    pub fn show(about: &Description, side: u32) -> Self {
        Self::Show {
            size: (about.width, about.height),
            frames: about.frames as usize,
            ms: about.ms,
            side,
        }
    }
}

/// One frame.
pub(crate) struct Shot {
    pub rgba: Vec<u8>,
    /// How long it stands.
    pub ms: u32,
}

/// Does the work if this process was started for it, and never returns then.
/// An invocation with anything beside the flag does not fall through into the
/// client.
#[must_use]
pub fn helper_if_asked() -> bool {
    let mut args = std::env::args_os().skip(1);
    if args.next().as_deref() != Some(std::ffi::OsStr::new(FLAG)) {
        return false;
    }
    // A picture is often made while its sender is still at the table, so that
    // steps aside for the game.
    let begin = |makes| {
        if makes {
            crate::portraits::helper::step_aside();
        }
        baylee_video::apart::lock_in();
    };
    let ok =
        args.next().is_none() && serve(&mut io::stdin().lock(), &mut io::stdout(), begin).is_some();
    std::process::exit(i32::from(!ok));
}

fn send(to: &mut impl Write, bytes: &[u8]) -> Option<()> {
    to.write_all(&u32::try_from(bytes.len()).ok()?.to_be_bytes())
        .ok()?;
    to.write_all(bytes).ok()
}

fn number(from: &mut (impl Read + ?Sized)) -> Option<u32> {
    let mut word = [0; 4];
    from.read_exact(&mut word).ok()?;
    Some(u32::from_be_bytes(word))
}

/// A length, checked before anything is set aside for it, and that many bytes.
fn take(from: &mut (impl Read + ?Sized), most: usize) -> Option<Vec<u8>> {
    let len = number(from)? as usize;
    if !(1..=most).contains(&len) {
        return None;
    }
    let mut bytes = vec![0; len];
    from.read_exact(&mut bytes).ok()?;
    Some(bytes)
}

/// The other side's work: one order, and its answer. Before the file comes it
/// hears whether one is to be made.
fn serve(
    input: &mut impl Read,
    output: &mut (impl Write + Send),
    begin: impl FnOnce(bool),
) -> Option<()> {
    let order: Order = serde_json::from_slice(&take(input, MOST_ORDER)?).ok()?;
    begin(matches!(order, Order::Make { .. }));
    let bytes = take(input, MOST_FILE)?;
    match order {
        Order::Show {
            size,
            frames,
            ms,
            side,
        } => {
            let picture = Picture::ours(&bytes, size, frames, ms).ok()?;
            show(output, bytes, picture, within(size, side))
        }
        Order::Open => preview(output, &bytes),
        Order::Exhibit { size, frames, ms } => {
            let picture = Picture::ours(&bytes, size, frames, ms).ok()?;
            send(output, &exhibit(bytes, picture)?)?;
            output.flush().ok()
        }
        Order::Make { cut, limit } => {
            let made = make(&bytes, cut, limit, output)?;
            output.write_all(&[MADE]).ok()?;
            output.write_all(&made.preview).ok()?;
            send(output, &made.bytes)?;
            output.flush().ok()
        }
    }
}

/// The size of the frames that follow, and whether there is more than one.
fn head(output: &mut impl Write, size: (u32, u32), moves: bool) -> Option<()> {
    output.write_all(&size.0.to_be_bytes()).ok()?;
    output.write_all(&size.1.to_be_bytes()).ok()?;
    output.write_all(&[u8::from(moves)]).ok()
}

fn shot(output: &mut impl Write, rgba: &[u8], ms: u32) -> Option<()> {
    output.write_all(&ms.to_be_bytes()).ok()?;
    output.write_all(rgba).ok()?;
    output.flush().ok()
}

fn show(output: &mut impl Write, bytes: Vec<u8>, picture: Picture, to: (u32, u32)) -> Option<()> {
    let (size, times, plays) = {
        let plan = &picture.plan;
        (plan.size, plan.times.clone(), plan.plays)
    };
    let mut film = Film::open(bytes, picture, source::threads()).ok()?;
    head(output, to, times.len() > 1)?;
    let mut rgba = Vec::new();
    let mut round = 0u32;
    loop {
        let at = film.next(&mut rgba).ok()?;
        if to == size {
            shot(output, &rgba, times[at])?;
        } else {
            let whole = RgbaImage::from_raw(size.0, size.1, std::mem::take(&mut rgba))?;
            shot(output, &source::resized(whole, to), times[at])?;
        }
        if at + 1 == times.len() {
            round = round.saturating_add(1);
            if times.len() == 1 || round == plays {
                return Some(());
            }
        }
    }
}

fn preview(output: &mut impl Write, bytes: &[u8]) -> Option<()> {
    match source::open(bytes)? {
        source::Source::Still(image) => {
            head(output, image.dimensions(), false)?;
            shot(output, &image, 0)
        }
        source::Source::Moving(film) => {
            head(output, film.size, true)?;
            loop {
                for frame in film.frames() {
                    let (rgba, ms) = frame?;
                    shot(output, &rgba, ms)?;
                }
            }
        }
    }
}

/// The longer side of a copy for a report.
const SIDE: u32 = 2048;

/// How many of `shown` pictures stand side by side.
fn columns(shown: usize) -> Option<u32> {
    (1..=4u32).find(|n| (n * n) as usize >= shown)
}

/// All of a still, or up to sixteen frames of a film side by side, so that
/// nothing hides in the middle of it.
fn exhibit(bytes: Vec<u8>, picture: Picture) -> Option<Vec<u8>> {
    let (size, frames) = (picture.plan.size, picture.plan.times.len());
    let shown = frames.min(16);
    let cell = within(size, SIDE / columns(shown)?);
    let mut film = Film::open(bytes, picture, source::threads()).ok()?;
    let mut rgba = Vec::new();
    let mut tiles = Vec::new();
    for at in 0..frames {
        film.next(&mut rgba).ok()?;
        // From the first to the last, evenly.
        if at == tiles.len() * (frames - 1) / (shown - 1).max(1) {
            let whole = RgbaImage::from_raw(size.0, size.1, std::mem::take(&mut rgba))?;
            tiles.push(source::resized(whole, cell));
        }
    }
    sheet(&tiles)
}

/// Pictures of one size side by side as a JPEG. What can be seen through
/// stands on grey.
pub(super) fn sheet(tiles: &[RgbaImage]) -> Option<Vec<u8>> {
    let cell = tiles.first()?.dimensions();
    let wide = columns(tiles.len())?;
    let high = u32::try_from(tiles.len()).ok()?.div_ceil(wide);
    let mut sheet = RgbImage::from_pixel(cell.0 * wide, cell.1 * high, Rgb([128; 3]));
    for (place, tile) in (0..).zip(tiles) {
        if tile.dimensions() != cell {
            return None;
        }
        let (left, top) = (place % wide * cell.0, place / wide * cell.1);
        for (x, y, p) in tile.enumerate_pixels() {
            let a = u32::from(p[3]);
            let over = |c: u8| ((u32::from(c) * a + 128 * (255 - a) + 127) / 255) as u8;
            sheet.put_pixel(left + x, top + y, Rgb([over(p[0]), over(p[1]), over(p[2])]));
        }
    }
    for quality in [88, 70, 50] {
        let mut out = Vec::new();
        JpegEncoder::new_with_quality(&mut out, quality)
            .encode_image(&sheet)
            .ok()?;
        if out.len() <= MOST_EXHIBIT {
            return Some(out);
        }
    }
    None
}

/// Twelve colours that stand in for the picture until it is there.
fn sketch(image: &RgbaImage) -> Vec<u8> {
    image::imageops::resize(image, 4, 3, FilterType::Triangle)
        .pixels()
        .flat_map(|p| [p[0], p[1], p[2]])
        .collect()
}

/// Codes the file, smaller and smaller until it fits.
fn make(bytes: &[u8], cut: Cut, limit: usize, output: &mut (impl Write + Send)) -> Option<Made> {
    let (w, h) = cut.size();
    if w == 0 || h == 0 {
        return None;
    }
    let output = std::sync::Mutex::new(output);
    let last = std::sync::atomic::AtomicU8::new(0);
    // A client that has gone leaves a broken pipe, and that ends the work.
    let told = |share: u8| {
        use std::sync::atomic::Ordering::Relaxed;
        last.fetch_max(share, Relaxed) >= share
            || output.lock().is_ok_and(|mut out| {
                out.write_all(&[share.min(100)])
                    .and_then(|()| out.flush())
                    .is_ok()
            })
    };
    let work = Work {
        threads: std::thread::available_parallelism().map_or(2, |n| n.get().min(8)),
        time: Duration::from_millis(1500),
        limit,
        told: &told,
    };
    let source = source::open(bytes)?;
    let mut size = cut.size();
    loop {
        let (made, sketch) = match &source {
            source::Source::Still(image) => {
                if cut.x + cut.w > image.width() || cut.y + cut.h > image.height() {
                    return None;
                }
                let image = source::resized(cut.apply(image), size);
                let sketch = sketch(&image);
                (
                    encode::still(image.into_raw(), size.0, size.1, &work),
                    sketch,
                )
            }
            source::Source::Moving(film) => {
                if cut.x + cut.w > film.size.0 || cut.y + cut.h > film.size.1 {
                    return None;
                }
                let frames = || -> encode::Frames<'_> {
                    Box::new(film.frames().map(move |frame| {
                        let (rgba, ms) = frame?;
                        if cut.is_whole(film.size) && size == film.size {
                            return Some((rgba, ms));
                        }
                        let image = RgbaImage::from_raw(film.size.0, film.size.1, rgba)?;
                        Some((source::resized(cut.apply(&image), size).into_raw(), ms))
                    }))
                };
                let (first, _) = frames().next()??;
                let sketch = sketch(&RgbaImage::from_raw(size.0, size.1, first)?);
                (encode::moving(frames, size.0, size.1, 0, &work), sketch)
            }
        };
        if let Some(made) = made.ok()? {
            return Some(Made {
                size,
                frames: made.plan.times.len(),
                ms: if made.plan.times.len() > 1 {
                    made.plan.ms()
                } else {
                    0
                },
                bytes: made.bytes,
                preview: sketch,
            });
        }
        if size.0.max(size.1) < 64 {
            return None;
        }
        size = within(size, size.0.max(size.1) * 3 / 4);
    }
}

/// Where the reader is, for whoever watches over it.
enum Phase {
    /// It waits for the other side.
    Reading,
    /// It has what it waited for.
    Idle,
}

/// Work that is going on apart. Dropping it ends the process.
pub(crate) struct Apart {
    from: Box<dyn Read + Send>,
    watch: mpsc::Sender<Phase>,
}

impl Apart {
    /// Starts `order` on `file`. `stop` is asked now and then while an answer
    /// is waited for.
    pub fn start(
        order: Order,
        file: impl File,
        stop: impl Fn() -> bool + Send + 'static,
    ) -> Option<Self> {
        let (watch, phases) = mpsc::channel();
        let (mut to, from, end) = other_side()?;
        std::thread::Builder::new()
            .name("chat picture watch".into())
            .spawn(move || {
                watch_over(&phases, &stop);
                end();
            })
            .ok()?;
        std::thread::Builder::new()
            .name("chat picture feed".into())
            .spawn(move || {
                let order = serde_json::to_vec(&order).ok()?;
                send(&mut to, &order)?;
                send(&mut to, &file)?;
                to.flush().ok()
            })
            .ok()?;
        Some(Self { from, watch })
    }

    fn read<T>(&mut self, read: impl FnOnce(&mut dyn Read) -> Option<T>) -> Option<T> {
        self.watch.send(Phase::Reading).ok()?;
        let answer = read(&mut self.from);
        self.watch.send(Phase::Idle).ok()?;
        answer
    }

    /// The size of the frames and whether there is more than one. The size
    /// must be `wanted`, or one that may be sent at all.
    pub fn head(&mut self, wanted: Option<(u32, u32)>) -> Option<((u32, u32), bool)> {
        let (size, moves) = self.read(|from| {
            let size = (number(from)?, number(from)?);
            let mut moves = [0];
            from.read_exact(&mut moves).ok()?;
            Some((size, moves[0] != 0))
        })?;
        let most = if moves { MAX_MOVING_SIDE } else { MAX_SIDE };
        let fits = |side: u32| (1..=most).contains(&side);
        (wanted.is_none_or(|wanted| wanted == size) && fits(size.0) && fits(size.1))
            .then_some((size, moves))
    }

    /// The next frame of `size`, as the head said. None after the last.
    pub fn shot(&mut self, size: (u32, u32)) -> Option<Shot> {
        self.read(|from| {
            let ms = number(from)?;
            let mut rgba = vec![0; size.0 as usize * size.1 as usize * 4];
            from.read_exact(&mut rgba).ok()?;
            // Nothing stands for less than a screen takes to show it.
            Some(Shot {
                rgba,
                ms: ms.clamp(10, 60_000),
            })
        })
    }

    /// A finished picture, with `told` hearing hundredths on the way.
    fn made(&mut self, cut: Cut, limit: usize, told: &dyn Fn(u8)) -> Option<Made> {
        loop {
            let word = self.read(|from| {
                let mut word = [0];
                from.read_exact(&mut word).ok()?;
                Some(word[0])
            })?;
            match word {
                0..=100 => told(word),
                MADE => break,
                _ => return None,
            }
        }
        let (preview, bytes) = self.read(|from| {
            let mut preview = vec![0; PREVIEW];
            from.read_exact(&mut preview).ok()?;
            Some((preview, take(from, limit)?))
        })?;
        let plan = Picture::read(&bytes).ok()?.plan;
        let frames = plan.times.len();
        let ms = if frames > 1 { plan.ms() } else { 0 };
        // No friend's client would open anything else, so nor is it sent.
        Picture::ours(&bytes, plan.size, frames, ms).ok()?;
        let whole = cut.size();
        (plan.size.0 <= whole.0 && plan.size.1 <= whole.1).then_some(Made {
            bytes,
            size: plan.size,
            frames,
            ms,
            preview,
        })
    }
}

/// Returns once nobody wants the work any more, or it takes too long.
fn watch_over(phases: &mpsc::Receiver<Phase>, stop: &dyn Fn() -> bool) {
    while let Ok(phase) = phases.recv() {
        if matches!(phase, Phase::Idle) {
            continue;
        }
        let since = Instant::now();
        loop {
            match phases.recv_timeout(Duration::from_millis(100)) {
                Ok(Phase::Idle) => break,
                Ok(Phase::Reading) => {}
                Err(mpsc::RecvTimeoutError::Timeout) if since.elapsed() < PATIENCE && !stop() => {}
                Err(_) => return,
            }
        }
    }
}

type Side = (
    Box<dyn Write + Send>,
    Box<dyn Read + Send>,
    Box<dyn FnOnce() + Send>,
);

/// The same work on a thread. A phone starts no second process, and a test is
/// another program.
fn beside() -> Option<Side> {
    let (mut input, to) = io::pipe().ok()?;
    let (from, mut output) = io::pipe().ok()?;
    std::thread::Builder::new()
        .name("chat picture".into())
        .spawn(move || serve(&mut input, &mut output, |_| ()))
        .ok()?;
    // Its pipes close with the reader, and that ends it.
    Some((Box::new(to), Box::new(from), Box::new(|| ())))
}

fn other_side() -> Option<Side> {
    use std::process::{Command, Stdio};
    if cfg!(test) || !crate::portraits::helper::PLAYS {
        return beside();
    }
    let mut command = Command::new(std::env::current_exe().ok()?);
    command
        .arg(FLAG)
        .env_clear()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    #[cfg(windows)]
    if let Some(root) = std::env::var_os("SystemRoot") {
        command.env("SystemRoot", root);
    }
    let mut child = command.spawn().ok()?;
    let pipes = child.stdin.take().zip(child.stdout.take());
    let mut end = move || {
        let _ = child.kill();
        let _ = child.wait();
    };
    let Some((to, from)) = pipes else {
        end();
        return None;
    };
    Some((Box::new(to), Box::new(from), Box::new(end)))
}

/// One frame of a picture: the whole of a still, the first of a film.
pub(crate) fn first(
    order: Order,
    file: impl File,
    stop: impl Fn() -> bool + Send + 'static,
) -> Option<(RgbaImage, bool)> {
    let wanted = match order {
        Order::Show { size, side, .. } => Some(within(size, side)),
        _ => None,
    };
    let mut apart = Apart::start(order, file, stop)?;
    let (size, moves) = apart.head(wanted)?;
    let shot = apart.shot(size)?;
    Some((RgbaImage::from_raw(size.0, size.1, shot.rgba)?, moves))
}

/// Makes a picture to send out of any file.
pub(crate) fn made(
    file: impl File,
    cut: Cut,
    limit: usize,
    told: &dyn Fn(u8),
    stop: impl Fn() -> bool + Send + 'static,
) -> Option<Made> {
    Apart::start(Order::Make { cut, limit }, file, stop)?.made(cut, limit, told)
}

/// A received picture for an administrator to look at, as Central takes it.
pub(crate) fn shown(
    about: &Description,
    file: impl File,
    stop: impl Fn() -> bool + Send + 'static,
) -> Option<Vec<u8>> {
    let order = Order::Exhibit {
        size: (about.width, about.height),
        frames: about.frames as usize,
        ms: about.ms,
    };
    let jpeg = Apart::start(order, file, stop)?.read(|from| take(from, MOST_EXHIBIT))?;
    jpeg.starts_with(&[0xff, 0xd8, 0xff]).then_some(jpeg)
}
