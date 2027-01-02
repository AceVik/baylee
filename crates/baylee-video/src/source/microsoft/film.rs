//! One track of a file, by Media Foundation's reader.

use std::{fs::File, sync::Arc};

use windows::{
    Win32::{
        Media::MediaFoundation::{
            IMFMediaType, IMFSample, IMFSourceReader, MF_E_INVALIDREQUEST, MF_MT_FRAME_SIZE,
            MF_PD_DURATION, MF_SOURCE_READER_ALL_STREAMS, MF_SOURCE_READER_CONSTANTS,
            MF_SOURCE_READER_FIRST_AUDIO_STREAM, MF_SOURCE_READER_FIRST_VIDEO_STREAM,
            MF_SOURCE_READER_MEDIASOURCE, MF_SOURCE_READERF_CURRENTMEDIATYPECHANGED,
            MF_SOURCE_READERF_ENDOFSTREAM, MF_SOURCE_READERF_ERROR,
        },
        System::{Com::StructuredStorage::PROPVARIANT, Variant::VT_UI8},
    },
    core::{Error, GUID, HSTRING, Result},
};

use super::{super::Kind, stream::Chosen};
use crate::microsoft::{STEPS, halves, media};

/// As often a reader may say that there is nothing yet before something comes.
const EMPTY: usize = 10_000;

/// What is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Track {
    Pictures,
    Sound,
}

/// A file, for as many readers as like.
#[derive(Clone)]
pub(super) struct Origin {
    pub file: Arc<File>,
    pub kind: Kind,
    /// How much later pictures, and sound, are than the system says.
    pub later: [i64; 2],
    /// When the first pictures are due, in the order they are decoded, if the
    /// system says of all that are not to be shown that they are due at
    /// nothing.
    pub early: Vec<i64>,
}

impl Origin {
    pub(super) fn new(file: File, kind: Kind) -> Self {
        let mut origin = Self {
            file: Arc::new(file),
            kind,
            later: [0; 2],
            early: Vec::new(),
        };
        if kind == Kind::Mp4 {
            let mut starts = super::super::edits::starts(&mut &*origin.file);
            let tracks = [Track::Pictures, Track::Sound];
            origin.later = std::array::from_fn(|at| {
                let second = || {
                    let film = Film::open(&origin, tracks[at], &[]).ok()?;
                    film.next().ok()??;
                    film.next().ok()?
                };
                let start = starts[at].as_ref().zip(second());
                start.map_or(0, |(start, second)| start.missing(second.at))
            });
            if let (Some(start), 0) = (&mut starts[0], origin.later[0]) {
                origin.early = std::mem::take(&mut start.early);
            }
        }
        origin
    }
}

impl Track {
    const fn number(self) -> u32 {
        number(match self {
            Self::Pictures => MF_SOURCE_READER_FIRST_VIDEO_STREAM,
            Self::Sound => MF_SOURCE_READER_FIRST_AUDIO_STREAM,
        })
    }
}

const fn number(of: MF_SOURCE_READER_CONSTANTS) -> u32 {
    of.0.cast_unsigned()
}

/// What comes out of it: a picture or some sound, and when.
pub(super) struct Piece {
    /// By the file's own clock, in the system's steps.
    pub at: i64,
    pub sample: IMFSample,
    /// From here on everything has the form that [`Film::now`] says.
    pub new: bool,
}

pub(super) struct Film {
    reader: IMFSourceReader,
    track: Track,
    later: i64,
}

// SAFETY: the reader may be used from any thread, one at a time, and this is
// all that reaches it. Nobody is called back by it.
unsafe impl Send for Film {}

impl Film {
    pub(super) fn open(from: &Origin, track: Track, wishes: &[GUID]) -> Result<Self> {
        // The names the system's own readers of these files go by.
        let mime = HSTRING::from(match from.kind {
            Kind::Mp4 => "video/mp4",
            Kind::Matroska => "video/x-matroska",
            Kind::Avi => "video/avi",
        });
        let media = media().map_err(|_| Error::empty())?;
        let reader = media.reader(&Chosen::stream(&from.file)?, &mime, wishes)?;
        // SAFETY: a live object and its numbers for streams. A file without
        // such a track is refused.
        unsafe {
            reader.SetStreamSelection(number(MF_SOURCE_READER_ALL_STREAMS), false)?;
            reader.SetStreamSelection(track.number(), true)?;
        }
        Ok(Self {
            reader,
            track,
            later: from.later[usize::from(track == Track::Sound)],
        })
    }

    /// How long all of it is, in the system's steps.
    pub(super) fn long(&self) -> Result<u64> {
        // SAFETY: a question to a live object, by a name of the system's. The
        // answer says what it is before it is read as that.
        unsafe {
            let long = self
                .reader
                .GetPresentationAttribute(number(MF_SOURCE_READER_MEDIASOURCE), &MF_PD_DURATION)?;
            let long = &long.Anonymous.Anonymous;
            if long.vt == VT_UI8 {
                Ok(long.Anonymous.uhVal)
            } else {
                Err(Error::empty())
            }
        }
    }

    /// What the file says about the track.
    pub(super) fn own(&self) -> Result<IMFMediaType> {
        // SAFETY: a question to a live object.
        unsafe { self.reader.GetNativeMediaType(self.track.number(), 0) }
    }

    /// The form of what comes out.
    pub(super) fn now(&self) -> Result<IMFMediaType> {
        // SAFETY: a question to a live object.
        unsafe { self.reader.GetCurrentMediaType(self.track.number()) }
    }

    /// Asks for another one. The system looks for whoever makes it.
    pub(super) fn want(&self, form: &IMFMediaType) -> Result<()> {
        // SAFETY: two live objects.
        unsafe {
            self.reader
                .SetCurrentMediaType(self.track.number(), None, form)
        }
    }

    /// How much later everything is than the system says.
    pub(super) const fn later(&self) -> i64 {
        self.later
    }

    /// Goes on with the last picture that can stand for itself before `at`.
    pub(super) fn seek(&self, at: i64) -> Result<()> {
        // A system that counts what is not shown, and not in the length, takes
        // no later place than its end. From there on it is read.
        let end = i64::try_from(self.long()?).unwrap_or(i64::MAX);
        let at = at.saturating_sub(self.later).min(end - STEPS).max(0);
        // SAFETY: a live object, and a time in the steps that no name stands
        // for.
        unsafe {
            self.reader
                .SetCurrentPosition(&GUID::zeroed(), &PROPVARIANT::from(at))
        }
    }

    /// The next piece, or none after the last.
    pub(super) fn next(&self) -> Result<Option<Piece>> {
        let mut new = false;
        for _ in 0..EMPTY {
            let (mut told, mut at, mut sample) = (0, 0, None);
            // SAFETY: a live object, and places of ours for three answers.
            unsafe {
                self.reader.ReadSample(
                    self.track.number(),
                    0,
                    None,
                    Some(&raw mut told),
                    Some(&raw mut at),
                    Some(&raw mut sample),
                )
            }?;
            let says = |flag: i32| told & flag.cast_unsigned() != 0;
            if says(MF_SOURCE_READERF_ERROR.0) {
                return Err(MF_E_INVALIDREQUEST.into());
            }
            new |= says(MF_SOURCE_READERF_CURRENTMEDIATYPECHANGED.0);
            if let Some(sample) = sample {
                let at = at.saturating_add(self.later);
                return Ok(Some(Piece { at, sample, new }));
            }
            if says(MF_SOURCE_READERF_ENDOFSTREAM.0) {
                return Ok(None);
            }
        }
        Err(Error::empty())
    }
}

/// A number the file or the system says, if it does.
pub(super) fn said(kind: &IMFMediaType, name: &GUID) -> Option<u32> {
    // SAFETY: a question to a live object.
    unsafe { kind.GetUINT32(name) }.ok()
}

/// The same for two in one.
pub(super) fn pair(kind: &IMFMediaType, name: &GUID) -> Option<(u32, u32)> {
    // SAFETY: a question to a live object.
    unsafe { kind.GetUINT64(name) }.ok().map(halves)
}

/// How large it is stored.
pub(super) fn stored(kind: &IMFMediaType) -> Option<(u32, u32)> {
    pair(kind, &MF_MT_FRAME_SIZE).filter(|(wide, high)| *wide > 0 && *high > 0)
}
