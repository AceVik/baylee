//! Media Foundation takes the files apart. Pictures of the three codecs that
//! messages have are decoded as those of a message are, so that the graphics
//! card does it also where the system has no decoder for them. For all others
//! the system's own are asked.

#![allow(unsafe_code)]
// Times and sizes of a file, far below where a number of this kind rounds.
#![allow(clippy::cast_precision_loss)]

mod coded;
mod film;
mod plain;
mod stream;

use std::{collections::VecDeque, path::Path};

use windows::{
    Win32::Media::MediaFoundation::{
        IMFMediaType, MF_MT_AUDIO_BITS_PER_SAMPLE, MF_MT_AUDIO_BLOCK_ALIGNMENT,
        MF_MT_AUDIO_NUM_CHANNELS, MF_MT_AUDIO_SAMPLES_PER_SECOND, MF_MT_FRAME_RATE,
        MF_MT_PIXEL_ASPECT_RATIO, MF_MT_SUBTYPE, MF_MT_TRANSFER_FUNCTION,
        MF_MT_VIDEO_NOMINAL_RANGE, MF_MT_VIDEO_ROTATION, MF_MT_YUV_MATRIX, MFAudioFormat_Float,
        MFNominalRange_0_255, MFVideoTransFunc_2084, MFVideoTransFunc_HLG,
        MFVideoTransferMatrix_BT601, MFVideoTransferMatrix_BT709, MFVideoTransferMatrix_BT2020_10,
        MFVideoTransferMatrix_BT2020_12,
    },
    core::{Error, Result},
};

use self::{
    coded::Coded,
    film::{Film, Origin, Track, pair, said},
    plain::Plain,
};
use super::{
    Kind, Look, Part, Source, samples,
    upright::{Matrix, Paint, Turn},
};
use crate::{
    Codec, Planes, Size,
    decode::Maker,
    encode::Refused,
    file::RATE,
    microsoft::{STEPS, failed, form, lines::Locked, media},
    stream::Told,
    tone::Light,
    view::{Surface, deep},
};

/// So much earlier sound is read and thrown away: the first packet after a
/// jump does not sound right.
const BEFORE: i64 = 100 * STEPS;
/// As many pictures say how many there are in a second.
const COUNTED: usize = 120;
/// Sound that is no further off than this, in samples, goes on without a gap:
/// the times in a file are never exact.
const NEAR: usize = 960;

/// Pictures one after the other.
trait Pictures: Send {
    /// Goes on with a picture that `at` needs, at or before it.
    fn seek(&mut self, at: i64) -> Result<()>;

    /// The next picture in the order they are shown, and its time. It is only
    /// handed to `look` if `wanted` says so.
    fn next(
        &mut self,
        wanted: &mut dyn FnMut(i64) -> bool,
        look: &mut dyn FnMut(&Surface<'_>),
    ) -> Result<Option<i64>>;

    /// What the decoder says about the pictures, if it knows more than the
    /// file.
    fn about(&self) -> Option<IMFMediaType> {
        None
    }

    /// What the stream itself says about its colours.
    fn told(&self) -> Option<Told> {
        None
    }

    /// Whether the system has turned them already, and made their range the
    /// usual one.
    fn made(&self) -> bool {
        false
    }
}

/// Who decodes.
#[derive(Clone, Copy, Debug, PartialEq)]
enum By {
    Us(Codec, Maker),
    /// So many pictures a second, and whether they are of a codec that ours
    /// know.
    System(f64, bool),
}

/// An open file and what it says about itself.
pub(super) struct Opened {
    origin: Origin,
    pub look: Look,
    /// When it begins by its own clock.
    start: i64,
    by: By,
    turn: Turn,
    paint: Option<Paint>,
    light: Option<Light>,
}

impl Opened {
    pub(super) fn new(path: &Path, kind: Kind) -> std::result::Result<Self, Refused> {
        let file = super::open(path).map_err(|error| Refused {
            what: "the file",
            code: error.raw_os_error().unwrap_or(0),
        })?;
        Self::read_in(Origin::new(file, kind)).map_err(failed("this file"))
    }

    fn read_in(origin: Origin) -> Result<Self> {
        let film = Film::open(&origin, Track::Pictures, &[])?;
        let (own, long) = (film.own()?, film.long()?);
        // SAFETY: a question to a live object.
        let stored = unsafe { own.GetGUID(&MF_MT_SUBTYPE) }?;
        let codec = [Codec::Av1, Codec::H265, Codec::H264]
            .into_iter()
            .find(|codec| form(*codec) == stored);
        let rate = match origin.kind {
            // What the system says about these is half of it.
            Kind::Matroska => counted(&film),
            Kind::Mp4 | Kind::Avi => pair(&own, &MF_MT_FRAME_RATE)
                .filter(|(_, of)| *of > 0)
                .map(|(pictures, of)| f64::from(pictures) / f64::from(of)),
        };
        let rate = rate.filter(|rate| (0.1..1000.).contains(rate));
        let rate = rate.unwrap_or(30.);
        drop(film);
        let ours = codec.into_iter().flat_map(|codec| {
            let all = Maker::ALL.iter();
            all.map(move |maker| By::Us(codec, *maker))
        });
        let mut last = Error::empty();
        for by in ours.chain([By::System(rate, codec.is_some())]) {
            match First::of(&origin, by) {
                Ok(first) => return Ok(Self::with(origin, by, &own, long, rate, &first)),
                Err(error) => last = error,
            }
        }
        Err(last)
    }

    fn with(
        origin: Origin,
        by: By,
        own: &IMFMediaType,
        long: u64,
        rate: f64,
        first: &First,
    ) -> Self {
        let ask = |name| {
            let decoder = first.about.as_ref().and_then(|about| said(about, name));
            decoder.or_else(|| said(own, name)).filter(|is| *is != 0)
        };
        let (wide, high) = first.size;
        let aspect = pair(own, &MF_MT_PIXEL_ASPECT_RATIO)
            .filter(|(wide, high)| *wide > 0 && *high > 0)
            .map_or(1., |(wide, high)| f64::from(wide) / f64::from(high));
        let turned = said(own, &MF_MT_VIDEO_ROTATION);
        // Where the system turned it, its wide side may be its high one now.
        let (turn, across) = match turned {
            Some(90 | 270) if first.made => (Turn::Stay, false),
            Some(90) => (Turn::Right, true),
            Some(180) if !first.made => (Turn::Half, true),
            Some(270) => (Turn::Left, true),
            _ => (Turn::Stay, true),
        };
        let long_side = |side: u32| (f64::from(side) * aspect).round() as u32;
        let (wide, high) = if across {
            (long_side(wide), high)
        } else {
            (wide, long_side(high))
        };
        let light = match first.told.map(|told| told.light) {
            Some(16) => Some(Light::Pq),
            Some(18) => Some(Light::Hlg),
            _ => match ask(&MF_MT_TRANSFER_FUNCTION).map(u32::cast_signed) {
                Some(is) if is == MFVideoTransFunc_2084.0 => Some(Light::Pq),
                Some(is) if is == MFVideoTransFunc_HLG.0 => Some(Light::Hlg),
                _ => None,
            },
        };
        let matrix = match first.told.map(|told| told.matrix) {
            Some(1) => Some(Matrix::Bt709),
            Some(5 | 6) => Some(Matrix::Bt601),
            Some(9) => Some(Matrix::Bt2020),
            // The system is silent about it if the stream leaves out anything
            // else about its colours.
            _ => match ask(&MF_MT_YUV_MATRIX).map(u32::cast_signed) {
                Some(is) if is == MFVideoTransferMatrix_BT709.0 => Some(Matrix::Bt709),
                Some(is) if is == MFVideoTransferMatrix_BT601.0 => Some(Matrix::Bt601),
                Some(is)
                    if is == MFVideoTransferMatrix_BT2020_10.0
                        || is == MFVideoTransferMatrix_BT2020_12.0 =>
                {
                    Some(Matrix::Bt2020)
                }
                _ => None,
            },
        };
        // Who says nothing means what televisions of that size meant.
        let matrix = matrix.unwrap_or(match first.size.1.min(first.size.0) {
            _ if light.is_some() => Matrix::Bt2020,
            577.. => Matrix::Bt709,
            _ => Matrix::Bt601,
        });
        let range = ask(&MF_MT_VIDEO_NOMINAL_RANGE).map(u32::cast_signed);
        let full = first.told.map_or_else(
            || !first.made && range == Some(MFNominalRange_0_255.0),
            |told| told.full,
        );
        // The light is changed by who knows its own colours.
        let to = if light.is_some() {
            Matrix::Bt2020
        } else {
            Matrix::Bt709
        };
        let mut opened = Self {
            look: Look {
                size: if turn.lies() {
                    (high, wide)
                } else {
                    (wide, high)
                },
                ms: u32::try_from(long / STEPS as u64).unwrap_or(u32::MAX),
                rate: rate as f32,
                channels: 0,
            },
            origin,
            start: first.at,
            by,
            turn,
            paint: Paint::new(matrix, full, to),
            light,
        };
        // Pictures alone are better than nothing.
        if let Ok((film, channels)) = opened.sound()
            && let Ok(Some(piece)) = film.next()
        {
            opened.look.channels = channels;
            opened.start = opened.start.min(piece.at);
        }
        // What comes before is not meant to be seen or heard.
        opened.start = opened.start.max(0);
        opened
    }

    /// The sound's track as it is wanted, and how many channels it has.
    fn sound(&self) -> Result<(Film, u8)> {
        let film = Film::open(&self.origin, Track::Sound, &[])?;
        let channels = said(&film.own()?, &MF_MT_AUDIO_NUM_CHANNELS).unwrap_or(0);
        let channels = if channels == 1 { 1 } else { 2 };
        let media = media().map_err(|_| Error::empty())?;
        let wanted = media.sound(&MFAudioFormat_Float)?;
        // SAFETY: names of the system's for a live object.
        unsafe {
            wanted.SetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND, RATE)?;
            wanted.SetUINT32(&MF_MT_AUDIO_NUM_CHANNELS, channels)?;
            wanted.SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, 32)?;
            wanted.SetUINT32(&MF_MT_AUDIO_BLOCK_ALIGNMENT, 4 * channels)?;
        }
        film.want(&wanted)?;
        Ok((film, channels as u8))
    }

    #[allow(clippy::unnecessary_wraps)] // As the others' are.
    pub(super) fn read(&self, part: Part) -> std::result::Result<Box<dyn Source + '_>, Refused> {
        Ok(Box::new(Reader {
            file: self,
            part,
            pictures: None,
            sound: None,
            last: None,
            heard: 0,
        }))
    }

    /// Where a part begins by the file's clock.
    fn from(&self, part: Part) -> i64 {
        self.start + i64::from(part.from) * STEPS
    }
}

/// The first sound that is meant to be heard. A system that follows a file's
/// own list gives what is not as well, and says of all of it that it begins
/// together with that. Of the last such piece a part may be meant.
fn begin(film: &Film, channels: usize) -> Result<VecDeque<Heard>> {
    let mut first = VecDeque::from_iter(heard(film)?);
    while first.len() == 1
        && let Some(next) = heard(film)?
    {
        if next.0 <= first[0].0 {
            first.clear();
        }
        first.push_back(next);
    }
    if let [(at, samples), (next, _)] = first.make_contiguous() {
        let count = (samples.len() / channels) as i64;
        *at = (*at).min(*next - count * 1000 * STEPS / i64::from(RATE));
    }
    Ok(first)
}

/// When a piece of sound begins, and its samples.
type Heard = (i64, Vec<f32>);

fn heard(film: &Film) -> Result<Option<Heard>> {
    let Some(piece) = film.next()? else {
        return Ok(None);
    };
    let memory = Locked::new(&piece.sample, 0)?;
    let samples = memory.bytes().as_chunks::<4>().0.iter().map(|bytes| {
        let sample = f32::from_le_bytes(*bytes);
        // A file may say anything, and an encoder wants sound.
        if sample.is_finite() { sample } else { 0. }
    });
    Ok(Some((piece.at, samples.collect())))
}

/// Pictures in a second, by when the first ones are shown.
fn counted(film: &Film) -> Option<f64> {
    let times: Vec<i64> = (0..COUNTED)
        .map_while(|_| film.next().ok().flatten())
        .map(|piece| piece.at)
        .collect();
    let long = times.iter().max()? - times.iter().min()?;
    (long > 0).then(|| (times.len() - 1) as f64 * (1000 * STEPS) as f64 / long as f64)
}

/// The first picture's time and size, and what its decoder says.
struct First {
    at: i64,
    size: (u32, u32),
    about: Option<IMFMediaType>,
    told: Option<Told>,
    made: bool,
}

impl First {
    fn of(origin: &Origin, by: By) -> Result<Self> {
        let mut pictures = by.open(origin)?;
        let mut size = None;
        let at = pictures.next(&mut |_| true, &mut |surface| size = Some(surface.size))?;
        let (at, size) = at.zip(size).ok_or_else(Error::empty)?;
        Ok(Self {
            at,
            size: (size.0 as u32, size.1 as u32),
            about: pictures.about(),
            told: pictures.told(),
            made: pictures.made(),
        })
    }
}

impl By {
    fn open(self, origin: &Origin) -> Result<Box<dyn Pictures>> {
        Ok(match self {
            Self::Us(codec, maker) => Box::new(Coded::open(origin, codec, maker)?),
            Self::System(rate, ours) => Box::new(Plain::open(origin, rate, ours)?),
        })
    }
}

struct Reader<'a> {
    file: &'a Opened,
    part: Part,
    pictures: Option<Running>,
    /// And what was read of it already.
    sound: Option<(Film, VecDeque<Heard>)>,
    /// When the last picture was shown, by the part's clock.
    last: Option<u32>,
    /// Samples of each channel so far.
    heard: usize,
}

struct Running {
    pictures: Box<dyn Pictures>,
    /// The last one that was not left out, by the file's clock.
    kept: Option<i64>,
    /// One before it is turned.
    lying: Option<Planes>,
}

impl Reader<'_> {
    fn start(&mut self) -> Result<&mut Running> {
        if self.pictures.is_none() {
            let mut pictures = self.file.by.open(&self.file.origin)?;
            if self.part.from > 0 {
                pictures.seek(self.file.from(self.part))?;
            }
            let before = self.file.turn.before(self.part.size);
            self.pictures = Some(Running {
                pictures,
                kept: None,
                lying: (self.file.turn != Turn::Stay).then(|| Planes::new(before)),
            });
        }
        self.pictures.as_mut().ok_or_else(Error::empty)
    }

    fn next(&mut self, into: &mut Planes) -> Result<Option<u32>> {
        let (file, part, last) = (self.file, self.part, self.last);
        let (rate, own) = (file.look.rate(), file.look.rate);
        // Of two or three that are too many the first stays. What the others
        // would cost to scale is saved.
        let apart = if rate < own {
            (0.9 / f64::from(rate) * 1000. * STEPS as f64) as i64
        } else {
            0
        };
        let start = file.from(part);
        let after = |at: i64| (at - start + STEPS / 2).div_euclid(STEPS);
        let running = self.start()?;
        loop {
            let (mut taken, kept) = (false, running.kept);
            let lying = &mut running.lying;
            let mut wanted = |at: i64| {
                let ms = after(at);
                taken = ms >= 0
                    && ms < i64::from(part.ms)
                    // Two pictures in one millisecond.
                    && last.is_none_or(|last| ms > i64::from(last))
                    && kept.is_none_or(|kept| at - kept >= apart);
                taken
            };
            let mut look = |surface: &Surface<'_>| {
                let to = lying.as_mut().unwrap_or(&mut *into);
                let Size { wide, high } = to.size();
                deep(surface, (wide, high), to.samples_mut());
            };
            let Some(at) = running.pictures.next(&mut wanted, &mut look)? else {
                return Ok(None);
            };
            if taken {
                running.kept = Some(at);
                if let Some(lying) = &mut running.lying {
                    file.turn.turn(lying, into);
                }
                if let Some(paint) = file.paint {
                    paint.lay(into);
                }
                if let Some(light) = file.light {
                    light.map(into);
                }
                let ms = u32::try_from(after(at)).unwrap_or(u32::MAX);
                self.last = Some(ms);
                return Ok(Some(ms));
            }
            if after(at) >= i64::from(part.ms) {
                return Ok(None);
            }
        }
    }

    fn hear(&mut self, into: &mut Vec<f32>) -> Result<bool> {
        let channels = usize::from(self.file.look.channels);
        let (start, most) = (self.file.from(self.part), samples(self.part.ms));
        if self.sound.is_none() {
            let (film, _) = self.file.sound()?;
            if start > BEFORE {
                film.seek(start - BEFORE)?;
            }
            let first = begin(&film, channels)?;
            self.sound = Some((film, first));
        }
        let Some((film, ahead)) = &mut self.sound else {
            return Ok(false);
        };
        let piece = match ahead.pop_front() {
            Some(piece) => Some(piece),
            None => heard(film)?,
        };
        let Some((at, all)) = piece else {
            return Ok(false);
        };
        let count = all.len() / channels;
        // Where it belongs, in samples from the part's start.
        let place = (at - start) * i64::from(RATE) / (1000 * STEPS);
        let heard = self.heard as i64;
        let off = place - heard;
        let (gap, skip) = if heard > 0 && off.unsigned_abs() <= NEAR as u64 {
            (0, 0)
        } else {
            (off.max(0) as usize, (-off).max(0) as usize)
        };
        let gap = gap.min(most - self.heard);
        into.resize(into.len() + gap * channels, 0.);
        self.heard += gap;
        let fresh = count.saturating_sub(skip).min(most - self.heard);
        into.extend(&all[skip.min(count) * channels..][..fresh * channels]);
        self.heard += fresh;
        Ok(self.heard < most)
    }
}

impl Source for Reader<'_> {
    fn picture(&mut self, into: &mut Planes) -> std::result::Result<Option<u32>, Refused> {
        if into.size() != self.part.size {
            return Err(Refused {
                what: "a picture of this size",
                code: 0,
            });
        }
        self.next(into).map_err(failed("the next picture"))
    }

    fn sound(&mut self, into: &mut Vec<f32>) -> std::result::Result<bool, Refused> {
        if self.file.look.channels == 0 || self.heard >= samples(self.part.ms) {
            return Ok(false);
        }
        self.hear(into).map_err(failed("the sound"))
    }
}
