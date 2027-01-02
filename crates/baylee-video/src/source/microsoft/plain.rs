//! Pictures of every other codec, and what ours do not take: Media Foundation
//! decodes them. Where it has to it also makes whole pictures of half ones.

use windows::{
    Win32::Media::MediaFoundation::{
        IMFMediaType, MF_MT_DEFAULT_STRIDE, MF_MT_FRAME_RATE, MF_MT_INTERLACE_MODE,
        MF_MT_MINIMUM_DISPLAY_APERTURE, MF_SOURCE_READER_ENABLE_ADVANCED_VIDEO_PROCESSING,
        MFVideoFormat_NV12, MFVideoInterlace_FieldInterleavedLowerFirst,
        MFVideoInterlace_FieldInterleavedUpperFirst, MFVideoInterlace_Progressive,
    },
    core::{Error, Result},
};

use super::{
    Pictures,
    film::{Film, Origin, Track, said, stored},
};
use crate::{
    file::MOST_SIDE,
    microsoft::{both, card::lay_out, lines::Locked, media},
    view::Surface,
};

pub(super) struct Plain {
    film: Film,
    form: Form,
    /// The system turned the pictures already, and their range is limited.
    made: bool,
}

/// How the pictures lie in memory.
struct Form {
    /// What is shown of them.
    size: (u32, u32),
    /// Bytes from line to line where the memory does not say, and lines.
    lines: (usize, usize),
}

impl Form {
    fn of(kind: &IMFMediaType) -> Result<Self> {
        let (wide, high) = stored(kind)
            .filter(|size| size.0.max(size.1) <= 2 * MOST_SIDE)
            .ok_or_else(Error::empty)?;
        // Two places, each with a fraction and a whole number, and the size.
        let mut area = [0; 16];
        // SAFETY: a name of the system's, and a place as long as it says.
        let told = unsafe { kind.GetBlob(&MF_MT_MINIMUM_DISPLAY_APERTURE, &mut area, None) };
        let size = if told.is_ok() && area[..8] == [0; 8] {
            let [.., a, b] = *area.as_chunks::<4>().0 else {
                return Err(Error::empty());
            };
            (
                u32::from_le_bytes(a).min(wide),
                u32::from_le_bytes(b).min(high),
            )
        } else {
            (wide, high)
        };
        let pitch = said(kind, &MF_MT_DEFAULT_STRIDE).unwrap_or(wide);
        Ok(Self {
            // Half a pair of colours is none.
            size: (size.0 & !1, size.1 & !1),
            lines: (pitch as usize, high as usize),
        })
    }
}

impl Plain {
    /// As they come out of the decoder if that is good enough. `rate` is the
    /// one they have in a second.
    pub(super) fn open(from: &Origin, rate: f64, ours: bool) -> Result<Self> {
        // What ours did not take has half pictures as a rule.
        let plain = if ours {
            Err(Error::empty())
        } else {
            Self::with(from, rate, false)
        };
        plain.or_else(|_| Self::with(from, rate, true))
    }

    fn with(from: &Origin, rate: f64, made: bool) -> Result<Self> {
        let wishes = [MF_SOURCE_READER_ENABLE_ADVANCED_VIDEO_PROCESSING];
        let wishes = if made { &wishes[..] } else { &[] };
        let film = Film::open(from, Track::Pictures, wishes)?;
        let media = media().map_err(|_| Error::empty())?;
        let wanted = media.pictures(&MFVideoFormat_NV12)?;
        if made {
            // SAFETY: names of the system's for a live object.
            unsafe {
                wanted.SetUINT32(
                    &MF_MT_INTERLACE_MODE,
                    MFVideoInterlace_Progressive.0.cast_unsigned(),
                )?;
                // It would leave some out where the file's own number is
                // wrong.
                wanted.SetUINT64(&MF_MT_FRAME_RATE, both((rate * 1000.).round() as u32, 1000))?;
            }
        }
        film.want(&wanted)?;
        let now = film.now()?;
        let halves = said(&now, &MF_MT_INTERLACE_MODE).is_some_and(|mode| {
            [
                MFVideoInterlace_FieldInterleavedUpperFirst.0,
                MFVideoInterlace_FieldInterleavedLowerFirst.0,
            ]
            .contains(&mode.cast_signed())
        });
        if halves && !made {
            return Err(Error::empty());
        }
        let form = Form::of(&now)?;
        Ok(Self { film, form, made })
    }
}

impl Pictures for Plain {
    fn seek(&mut self, at: i64) -> Result<()> {
        self.film.seek(at)
    }

    fn next(
        &mut self,
        wanted: &mut dyn FnMut(i64) -> bool,
        look: &mut dyn FnMut(&Surface<'_>),
    ) -> Result<Option<i64>> {
        let Some(piece) = self.film.next()? else {
            return Ok(None);
        };
        if piece.new {
            self.form = Form::of(&self.film.now()?)?;
        }
        if wanted(piece.at) {
            let (pitch, lines) = self.form.lines;
            let memory = Locked::new(&piece.sample, pitch)?;
            let surface = lay_out(memory.bytes(), memory.pitch, lines, self.form.size, false);
            look(&surface.ok_or_else(Error::empty)?);
        }
        Ok(Some(piece.at))
    }

    fn about(&self) -> Option<IMFMediaType> {
        self.film.now().ok()
    }

    fn made(&self) -> bool {
        self.made
    }
}
