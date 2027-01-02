//! The other side's work.

use std::{
    io::{self, Read, Write},
    path::Path,
    sync::{
        Mutex,
        mpsc::{Receiver, TryRecvError, channel},
    },
    thread,
};

use super::{
    END, FACTS, FLAG, HEARD, MADE, MOST_FILE, MOST_ORDER, Order, PICTURE, PLACED, PREVIEW, SHARE,
    TILE, Word, answer, cage, memory::Places, take,
};
use crate::{
    Movie, Planes, Size,
    decode::{Maker, Reader},
    encode::Refused,
    make,
    sound::hear,
    source::{Clip, Part, Source},
    view::{self, Colour, Plane, Samples, Surface, UPPER, within},
};

/// Does the work if this process was started for it, and never returns then.
/// An invocation with anything beside the flag does not fall through into the
/// client. Making a video steps `aside` for the game.
#[must_use]
pub fn helper_if_asked(aside: impl FnOnce()) -> bool {
    let mut args = std::env::args_os().skip(1);
    if args.next().as_deref() != Some(std::ffi::OsStr::new(FLAG)) {
        return false;
    }
    cage::leave();
    let ok = args.next().is_none()
        && plain().is_some_and(|mut out| {
            let begin = |order: &Order| begin(order, aside);
            serve(io::stdin(), &mut out, Places::given(), begin).is_some()
        });
    std::process::exit(i32::from(!ok));
}

/// What comes before the first byte of a file: it makes way for the game if
/// there is much to do, and locks itself in. Returns who may decode a received
/// one. A chosen one is read by the system alone, so it is not read at all
/// where the lock does not hold: it may have been a received one before.
fn begin(order: &Order, aside: impl FnOnce()) -> Option<&'static [Maker]> {
    if matches!(order, Order::Make { .. }) {
        aside();
    }
    if cage::close(order.path()) {
        Some(Maker::ALL)
    } else {
        order.path().is_none().then_some(Maker::SAFE)
    }
}

/// The standard output without the buffer that looks for the ends of lines.
fn plain() -> Option<std::fs::File> {
    #[cfg(unix)]
    return Some(
        std::os::fd::AsFd::as_fd(&io::stdout())
            .try_clone_to_owned()
            .ok()?
            .into(),
    );
    #[cfg(windows)]
    return Some(
        std::os::windows::io::AsHandle::as_handle(&io::stdout())
            .try_clone_to_owned()
            .ok()?
            .into(),
    );
}

pub(super) type Out<'a> = Mutex<&'a mut (dyn Write + Send)>;

pub(super) fn tell(out: &Out<'_>, kind: u8, parts: &[&[u8]]) -> Option<()> {
    answer(&mut **out.lock().ok()?, kind, parts)
}

/// One order, and its answers.
pub(super) fn serve(
    mut input: impl Read + Send + 'static,
    output: &mut (dyn Write + Send),
    places: Option<Places>,
    begin: impl FnOnce(&Order) -> Option<&'static [Maker]>,
) -> Option<()> {
    let order: Order = serde_json::from_slice(&take(&mut input, MOST_ORDER)?).ok()?;
    let makers = begin(&order)?;
    let file = if order.received() {
        take(&mut input, MOST_FILE)?
    } else {
        Vec::new()
    };
    let out = Mutex::new(output);
    let way = places.map_or_else(|| Way::Pipe(Vec::new()), Way::Memory);
    match order {
        Order::Look { path, count, high } => look(&path, count, high, &out),
        Order::Make {
            path,
            from,
            ms,
            limit,
        } => {
            let order = make::Order {
                from,
                ms,
                limit: limit as usize,
            };
            finished(&path, order, &out)
        }
        Order::Stills { count, side } => stills(&file, (count, side), makers, &out),
        Order::Live { room } => super::live::serve(input, room, makers, &out, way),
        Order::Watch {
            path,
            from,
            ms,
            room,
        } => {
            let clip = Clip::open(&path).ok()?;
            let look = clip.look();
            let ms = ms.min(look.ms.checked_sub(from)?);
            facts(&out, look.size, ms, look.rate(), look.channels)?;
            let words = listen(input)?;
            thread::scope(|scope| {
                if look.channels > 0 {
                    scope.spawn(|| heard(&clip, from, ms, look.channels, &out));
                }
                let film = Chosen::new(&clip, from, ms, room)?;
                play(film, room, &words, &out, way)
            })
        }
        Order::Play { room } => {
            let movie = Movie::read(&file, MOST_FILE).ok()?;
            let channels = movie.sound.as_ref().map_or(0, |sound| sound.channels);
            facts(&out, movie.size().ok()?, movie.ms, 0., channels)?;
            let words = listen(input)?;
            thread::scope(|scope| {
                if let Some(sound) = &movie.sound {
                    let codec = movie.video.setup.codec();
                    let out = &out;
                    scope.spawn(move || {
                        // Damaged sound is none, and the pictures play on.
                        let samples = hear::decode(codec, sound, movie.ms).unwrap_or_default();
                        tell_sound(out, sound.channels, &samples)
                    });
                }
                let film = Reader::open_by(&movie, makers).ok()?;
                play(film, room, &words, &out, way)
            })
        }
    }
}

fn facts(out: &Out<'_>, size: (u32, u32), ms: u32, rate: f32, channels: u8) -> Option<()> {
    let numbers = [size.0, size.1, ms, rate.to_bits()].map(u32::to_be_bytes);
    tell(out, FACTS, &[numbers.as_flattened(), &[channels]])
}

fn tell_sound(out: &Out<'_>, channels: u8, samples: &[i16]) -> Option<()> {
    let bytes: Vec<u8> = samples.iter().flat_map(|s| s.to_le_bytes()).collect();
    tell(out, HEARD, &[&[channels], &bytes])
}

/// The sound of a part of a chosen file.
fn heard(clip: &Clip, from: u32, ms: u32, channels: u8, out: &Out<'_>) -> Option<()> {
    let size = clip.look().fit(32)?;
    let mut samples = Vec::new();
    if let Ok(mut source) = clip.read(Part { size, from, ms }) {
        while source.sound(&mut samples).unwrap_or(false) {}
    }
    let whole = |s: f32| (s * 32_768.).round().clamp(-32_768., 32_767.) as i16;
    let samples: Vec<i16> = samples.into_iter().map(whole).collect();
    tell_sound(out, channels, &samples)
}

/// Passes on what is said, until the other side goes.
fn listen(mut input: impl Read + Send + 'static) -> Option<Receiver<Word>> {
    let (send, words) = channel();
    thread::Builder::new()
        .name("video words".into())
        .spawn(move || {
            while let Some(word) = Word::read(&mut input) {
                if send.send(word).is_err() {
                    return;
                }
            }
        })
        .ok()?;
    Some(words)
}

/// How pictures go over.
pub(super) enum Way {
    /// All of their bytes, after they were written here.
    Pipe(Vec<u8>),
    /// Through memory both sides see.
    Memory(Places),
}

impl Way {
    /// Whether the other side has every place.
    pub(super) fn full(&self) -> bool {
        matches!(self, Self::Memory(places) if places.full())
    }

    /// The other side has read what lay there.
    pub(super) fn free(&mut self, place: u32) {
        if let Self::Memory(places) = self {
            places.free(place);
        }
    }

    /// Where the next picture goes.
    pub(super) fn room(&mut self, len: usize) -> Option<&mut [u8]> {
        match self {
            Self::Pipe(bytes) => {
                bytes.resize(len, 0);
                Some(bytes)
            }
            Self::Memory(places) => places.room(len),
        }
    }

    /// Sends what was written there.
    pub(super) fn send(
        &mut self,
        play: u32,
        ms: u32,
        size: (u32, u32),
        out: &Out<'_>,
    ) -> Option<()> {
        let about = [play, ms, size.0, size.1].map(u32::to_be_bytes);
        let about = about.as_flattened();
        match self {
            Self::Pipe(bytes) => tell(out, PICTURE, &[about, bytes]),
            Self::Memory(places) => tell(out, PLACED, &[about, &places.give()?.to_be_bytes()]),
        }
    }
}

/// What can be played.
trait Film {
    fn size(&self) -> (u32, u32);
    fn seek(&mut self, ms: u32) -> Result<(), Refused>;
    fn skip(&mut self, ms: u32);
    fn next(&mut self, to: (u32, u32), out: &mut [u8]) -> Result<Option<u32>, Refused>;
}

impl Film for Reader<'_> {
    fn size(&self) -> (u32, u32) {
        Self::size(self)
    }
    fn seek(&mut self, ms: u32) -> Result<(), Refused> {
        Self::seek(self, ms)
    }
    fn skip(&mut self, ms: u32) {
        Self::skip(self, ms);
    }
    fn next(&mut self, to: (u32, u32), out: &mut [u8]) -> Result<Option<u32>, Refused> {
        Self::next(self, to, out)
    }
}

/// A part of a chosen file.
struct Chosen<'a> {
    clip: &'a Clip,
    /// Where the part starts, and how long it is.
    part: (u32, u32),
    /// The size its pictures are read at, and where the reader started.
    size: Size,
    start: u32,
    source: Box<dyn Source + 'a>,
    planes: Planes,
    /// Pictures before this one are not shown.
    due: u32,
}

impl<'a> Chosen<'a> {
    fn new(clip: &'a Clip, from: u32, ms: u32, room: (u32, u32)) -> Option<Self> {
        let look = clip.look();
        let small = within(look.size, room);
        let size = look.fit(small.0.min(small.1).max(32))?;
        Some(Self {
            clip,
            part: (from, ms),
            size,
            start: 0,
            source: clip.read(Part { size, from, ms }).ok()?,
            planes: Planes::new(size),
            due: 0,
        })
    }
}

impl Film for Chosen<'_> {
    fn size(&self) -> (u32, u32) {
        (self.size.wide, self.size.high)
    }

    fn seek(&mut self, ms: u32) -> Result<(), Refused> {
        let (from, long) = self.part;
        self.start = ms.min(long.saturating_sub(1));
        self.due = 0;
        self.source = self.clip.read(Part {
            size: self.size,
            from: from + self.start,
            ms: long - self.start,
        })?;
        Ok(())
    }

    fn skip(&mut self, ms: u32) {
        self.due = self.due.max(ms);
    }

    fn next(&mut self, to: (u32, u32), out: &mut [u8]) -> Result<Option<u32>, Refused> {
        loop {
            let Some(ms) = self.source.picture(&mut self.planes)? else {
                return Ok(None);
            };
            let ms = self.start + ms;
            if ms < self.due {
                continue;
            }
            view::show(&surface(&mut self.planes), to, out);
            return Ok(Some(ms));
        }
    }
}

fn surface(planes: &mut Planes) -> Surface<'_> {
    let size = planes.size();
    let (wide, bright) = (size.wide as usize, size.area() as usize);
    let (bright, colour) = planes.samples_mut().split_at(bright);
    let plane = |samples| Plane {
        samples: Samples::Ten(samples, UPPER),
        pitch: wide,
    };
    Surface {
        size: (wide, size.high as usize),
        bright: plane(bright),
        colour: Colour::Pairs(plane(colour)),
    }
}

/// Plays until the other side goes. What is not taken yet holds it back.
fn play(
    mut film: impl Film,
    room: (u32, u32),
    words: &Receiver<Word>,
    out: &Out<'_>,
    mut way: Way,
) -> Option<()> {
    let mut to = within(film.size(), room);
    let mut number = 0u32;
    // Only the last place somebody wanted to go to is gone to.
    let mut place = None;
    let mut ended = false;
    loop {
        let word = if ended || way.full() {
            words.recv().map_err(|_| TryRecvError::Disconnected)
        } else {
            words.try_recv()
        };
        match word {
            Ok(Word::Seek(play, ms)) => {
                place = Some((play, ms));
                ended = false;
            }
            Ok(Word::Skip(ms)) => film.skip(ms),
            Ok(Word::Room(wide, high)) => to = within(film.size(), (wide, high)),
            Ok(Word::Free(place)) => way.free(place),
            Err(TryRecvError::Disconnected) => return Some(()),
            Err(TryRecvError::Empty) => {
                if let Some((play, ms)) = place.take() {
                    number = play;
                    film.seek(ms).ok()?;
                }
                if let Some(ms) = film.next(to, way.room(view::bytes(to))?).ok()? {
                    way.send(number, ms, to, out)?;
                } else {
                    tell(out, END, &[&number.to_be_bytes()])?;
                    ended = true;
                }
            }
        }
    }
}

fn tile(out: &Out<'_>, at: u32, size: (u32, u32), nv12: &[u8]) -> Option<()> {
    let about = [at, size.0, size.1].map(u32::to_be_bytes);
    tell(out, TILE, &[about.as_flattened(), &view::rgba(nv12, size)])
}

/// What a file is, and pictures from the middles of as many equal parts.
fn look(path: &Path, count: u32, high: u32, out: &Out<'_>) -> Option<()> {
    let clip = Clip::open(path).ok()?;
    let look = clip.look();
    facts(out, look.size, look.ms, look.rate(), look.channels)?;
    let to = within(look.size, (u32::MAX, high.max(2)));
    let size = look.fit(to.0.min(to.1).max(32))?;
    let (mut planes, mut nv12) = (Planes::new(size), vec![0; view::bytes(to)]);
    for at in 0..count {
        let middle = u64::from(look.ms) * u64::from(2 * at + 1) / u64::from(2 * count);
        let from = u32::try_from(middle).ok()?;
        let part = Part {
            size,
            from,
            ms: look.ms.saturating_sub(from).min(1000),
        };
        // A hole in the middle of a file costs one of them.
        let Ok(mut source) = clip.read(part) else {
            continue;
        };
        if let Ok(Some(_)) = source.picture(&mut planes) {
            view::show(&surface(&mut planes), to, &mut nv12);
            tile(out, at, to, &nv12)?;
        }
    }
    Some(())
}

/// Pictures from all along a received file.
fn stills(file: &[u8], (count, side): (u32, u32), makers: &[Maker], out: &Out<'_>) -> Option<()> {
    let movie = Movie::read(file, MOST_FILE).ok()?;
    let mut reader = Reader::open_by(&movie, makers).ok()?;
    let to = within(reader.size(), (side, side));
    let mut nv12 = vec![0; view::bytes(to)];
    for at in 0..count {
        if at > 0 {
            let ms = u64::from(movie.ms) * u64::from(at) / u64::from(count);
            reader.seek(u32::try_from(ms).ok()?).ok()?;
        }
        if reader.next(to, &mut nv12).ok()?.is_none() {
            break;
        }
        tile(out, at, to, &nv12)?;
    }
    Some(())
}

fn first(movie: &Movie<'_>, side: u32, makers: &[Maker]) -> Option<((u32, u32), Vec<u8>)> {
    let mut reader = Reader::open_by(movie, makers).ok()?;
    let to = within(reader.size(), (side, side));
    let mut nv12 = vec![0; view::bytes(to)];
    reader.next(to, &mut nv12).ok()??;
    Some((to, nv12))
}

fn finished(path: &Path, order: make::Order, out: &Out<'_>) -> Option<()> {
    let mut last = 0;
    let mut told = |share: f32| {
        let share = (share * 100.).clamp(0., 100.) as u8;
        if share <= last {
            return true;
        }
        last = share;
        // A client that has gone leaves a broken pipe, and that ends the work.
        tell(out, SHARE, &[&[share]]).is_some()
    };
    let made = make::make(path, order, &mut told).ok()?;
    let movie = Movie::read(&made.file, MOST_FILE).ok()?;
    let (size, nv12) = first(&movie, 64, Maker::ALL)?;
    tell(
        out,
        MADE,
        &[&sketch(&view::rgba(&nv12, size), size), &made.file],
    )
}

/// Twelve colours that stand in for the video until it is there.
fn sketch(rgba: &[u8], (wide, high): (u32, u32)) -> [u8; PREVIEW] {
    let mut sums = [[0u32; 4]; 12];
    for (at, pixel) in rgba.as_chunks::<4>().0.iter().enumerate() {
        let (x, y) = (at as u32 % wide, at as u32 / wide);
        let sum = &mut sums[(y * 3 / high * 4 + x * 4 / wide) as usize];
        for (sum, value) in sum.iter_mut().zip([pixel[0], pixel[1], pixel[2], 1]) {
            *sum += u32::from(value);
        }
    }
    let mut out = [0; PREVIEW];
    for (out, sum) in out.as_chunks_mut::<3>().0.iter_mut().zip(sums) {
        *out = [sum[0], sum[1], sum[2]].map(|colour| (colour / sum[3].max(1)) as u8);
    }
    out
}
