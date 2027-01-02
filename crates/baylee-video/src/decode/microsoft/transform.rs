//! A decoder of Media Foundation's.

use std::{mem::ManuallyDrop, thread, time::Duration};

use windows::{
    Win32::{
        Graphics::Direct3D11::ID3D11Texture2D,
        Media::MediaFoundation::{
            IMFActivate, IMFDXGIBuffer, IMFMediaType, IMFSample, IMFTransform, MF_E_NOTACCEPTING,
            MF_E_TRANSFORM_NEED_MORE_INPUT, MF_E_TRANSFORM_STREAM_CHANGE, MF_LOW_LATENCY,
            MF_MT_DEFAULT_STRIDE, MF_MT_FRAME_SIZE, MF_MT_INTERLACE_MODE,
            MF_MT_MINIMUM_DISPLAY_APERTURE, MF_MT_SUBTYPE, MF_SA_D3D11_AWARE,
            MFT_CATEGORY_VIDEO_DECODER, MFT_ENUM_FLAG, MFT_ENUM_FLAG_SORTANDFILTER,
            MFT_ENUM_FLAG_SYNCMFT, MFT_MESSAGE_COMMAND_DRAIN, MFT_MESSAGE_COMMAND_FLUSH,
            MFT_MESSAGE_NOTIFY_BEGIN_STREAMING, MFT_MESSAGE_NOTIFY_END_OF_STREAM,
            MFT_MESSAGE_NOTIFY_START_OF_STREAM, MFT_MESSAGE_SET_D3D_MANAGER,
            MFT_OUTPUT_DATA_BUFFER, MFT_OUTPUT_STREAM_CAN_PROVIDE_SAMPLES,
            MFT_OUTPUT_STREAM_PROVIDES_SAMPLES, MFVideoFormat_NV12, MFVideoFormat_P010,
            MFVideoInterlace_Progressive,
        },
    },
    core::{Error, GUID, Interface, Result},
};

use super::{profile, stream};
use crate::{
    Codec, Setup,
    decode::Use,
    encode::Refused,
    microsoft::{
        STEPS, both,
        card::{Card, Fetched, decodes, lay_out},
        failed, form, halves,
        lines::Locked,
        media,
    },
    stream::Shape,
    view::Surface,
};

/// As many a card works on without waiting.
const AHEAD: usize = 4;
/// As often the system may change its mind about a stream at one picture.
const CHANGES: usize = 4;
/// More than any picture of ours takes.
const MOST: u32 = 64 << 20;
/// What may stand before a picture of H.265 (§7.3.2.5). The system's decoder
/// takes one for complete when the next one begins, and would always keep the
/// last one of a call.
const NEXT: [u8; 7] = [0, 0, 0, 1, 35 << 1, 1, 0x50];

/// How often a call's picture is asked for once more, and how long after the
/// last time. After some 50 ms it is not made.
const AGAIN: usize = 100;
const SOON: Duration = Duration::from_micros(500);

/// Where a picture is that came out.
enum Out {
    Card(Fetched),
    Memory(IMFSample),
}

pub(in crate::decode) struct Session {
    transform: IMFTransform,
    card: Option<Card>,
    setup: Setup,
    shape: Shape,
    /// Bytes a picture needs, if the room for it has to come from us.
    room: Option<u32>,
    /// Bytes from line to line, and how many lines there are, in memory that
    /// does not say.
    lines: (usize, usize),
    /// It is one of those that are looked for.
    fits: bool,
    /// What came out and was not taken yet.
    there: Vec<(u32, Out)>,
    /// Each picture has to come before the next one.
    live: bool,
}

// SAFETY: the decoder may be used from any thread, one at a time, and
// `&mut self` is all that reaches it and what came out of it.
unsafe impl Send for Session {}

impl Session {
    pub(in crate::decode) fn open(
        setup: &Setup,
        shape: Shape,
        of: Use,
    ) -> std::result::Result<Self, Refused> {
        let codec = setup.codec();
        let card = Card::find(|card| decodes(card, profile(codec, shape), shape.size, shape.deep));
        if card.is_none() && codec == Codec::Av1 {
            // On the processor ours is quicker.
            return Err(Refused {
                what: "a card for AV1",
                code: 0,
            });
        }
        let found = all(codec)?;
        let mut last = Refused {
            what: "a decoder of the system's",
            code: 0,
        };
        for one in found {
            match Self::with(&one, setup, shape, of) {
                Ok(session) => return Ok(session),
                Err(error) => last = failed("a decoder of the system's")(error),
            }
        }
        Err(last)
    }

    fn with(one: &IMFActivate, setup: &Setup, shape: Shape, of: Use) -> Result<Self> {
        let codec = setup.codec();
        let media = media().map_err(|_| Error::empty())?;
        // One of its own for each, since a decoder that fails may take it along.
        let card = Card::find(|card| decodes(card, profile(codec, shape), shape.size, shape.deep));
        // SAFETY: a live object that makes decoders.
        let transform: IMFTransform = unsafe { one.ActivateObject() }?;
        // SAFETY: a live object, names of the system's and values of the types
        // they ask for. The manager holds on to the card, and the decoder to
        // the manager.
        let card = unsafe {
            let about = transform.GetAttributes()?;
            if of == Use::Live {
                // A wish: one that does not know it decodes as well.
                let _ = about.SetUINT32(&MF_LOW_LATENCY, 1);
            }
            let takes = about.GetUINT32(&MF_SA_D3D11_AWARE).unwrap_or(0) != 0;
            match card.filter(|_| takes) {
                Some(card) => {
                    let manager = media.manager(&card)?;
                    transform.ProcessMessage(
                        MFT_MESSAGE_SET_D3D_MANAGER,
                        manager.as_raw().expose_provenance(),
                    )?;
                    Some(card)
                }
                None if codec == Codec::Av1 => return Err(Error::empty()),
                None => None,
            }
        };
        let kind = media.pictures(&form(codec))?;
        // SAFETY: the same.
        unsafe {
            kind.SetUINT64(&MF_MT_FRAME_SIZE, both(shape.size.0, shape.size.1))?;
            kind.SetUINT32(
                &MF_MT_INTERLACE_MODE,
                MFVideoInterlace_Progressive.0.cast_unsigned(),
            )?;
            transform.SetInputType(0, &kind, 0)?;
        }
        let mut session = Self {
            transform,
            card,
            setup: setup.clone(),
            shape,
            room: None,
            lines: (0, 0),
            fits: false,
            there: Vec::new(),
            live: of == Use::Live,
        };
        session.agree()?;
        session.say(MFT_MESSAGE_NOTIFY_BEGIN_STREAMING)?;
        session.say(MFT_MESSAGE_NOTIFY_START_OF_STREAM)?;
        Ok(session)
    }

    fn say(&self, what: windows::Win32::Media::MediaFoundation::MFT_MESSAGE_TYPE) -> Result<()> {
        // SAFETY: a live object, and a message without anything beside it.
        unsafe { self.transform.ProcessMessage(what, 0) }
    }

    /// What its pictures are to be: of what it offers, the one with as many
    /// bits as the stream has. Before it has seen the stream it may not offer
    /// that one yet.
    fn agree(&mut self) -> Result<()> {
        let wanted = wanted(self.shape.deep);
        let offer = |at: u32| -> Option<(bool, IMFMediaType)> {
            // SAFETY: questions to live objects, by a number and a name.
            unsafe {
                let kind = self.transform.GetOutputAvailableType(0, at).ok()?;
                let fits = kind.GetGUID(&MF_MT_SUBTYPE).ok()? == wanted;
                Some((fits, kind))
            }
        };
        let mut all = (0..32).map_while(offer).collect::<Vec<_>>();
        if all.is_empty() {
            return Err(Error::empty());
        }
        let at = all.iter().position(|(fits, _)| *fits).unwrap_or(0);
        let (fits, kind) = all.swap_remove(at);
        // SAFETY: live objects.
        let about = unsafe {
            self.transform.SetOutputType(0, &kind, 0)?;
            self.transform.GetOutputStreamInfo(0)?
        };
        let gives = MFT_OUTPUT_STREAM_PROVIDES_SAMPLES.0 | MFT_OUTPUT_STREAM_CAN_PROVIDE_SAMPLES.0;
        let gives = about.dwFlags & gives.cast_unsigned() != 0;
        self.room = (!gives).then_some(about.cbSize.min(MOST));
        self.fits = fits && starts_at_its_corner(&kind);
        // SAFETY: questions to a live object.
        let (size, pitch) = unsafe {
            (
                halves(kind.GetUINT64(&MF_MT_FRAME_SIZE).unwrap_or(0)),
                kind.GetUINT32(&MF_MT_DEFAULT_STRIDE),
            )
        };
        let each = if self.shape.deep { 2 } else { 1 };
        self.lines = (
            pitch.map_or(size.0 as usize * each, |pitch| pitch as usize),
            size.1 as usize,
        );
        Ok(())
    }

    /// Takes the next picture out of it, or says that it wants more first.
    fn pull(&mut self) -> Result<bool> {
        for _ in 0..CHANGES {
            let mine = self
                .room
                .map(|room| media().map_err(|_| Error::empty())?.room(room))
                .transpose()?;
            let mut out = [MFT_OUTPUT_DATA_BUFFER {
                dwStreamID: 0,
                pSample: ManuallyDrop::new(mine),
                dwStatus: 0,
                pEvents: ManuallyDrop::new(None),
            }];
            let mut status = 0;
            // SAFETY: one place, with room for a picture if it asked for that.
            let told = unsafe { self.transform.ProcessOutput(0, &mut out, &raw mut status) };
            let [out] = out;
            let sample = ManuallyDrop::into_inner(out.pSample);
            drop(ManuallyDrop::into_inner(out.pEvents));
            match told {
                Ok(()) => {
                    let Some(sample) = sample else {
                        continue;
                    };
                    self.keep(sample)?;
                    return Ok(true);
                }
                Err(error) if error.code() == MF_E_TRANSFORM_NEED_MORE_INPUT => return Ok(false),
                Err(error) if error.code() == MF_E_TRANSFORM_STREAM_CHANGE => self.agree()?,
                Err(error) => return Err(error),
            }
        }
        Err(Error::empty())
    }

    /// Puts one aside until it is asked for. Its place in the card is free
    /// again at once: a decoder has few of them.
    fn keep(&mut self, sample: IMFSample) -> Result<()> {
        if !self.fits {
            return Err(Error::empty());
        }
        // SAFETY: a question to a live object.
        let at = unsafe { sample.GetSampleTime() }?;
        let ms = u32::try_from((at + STEPS / 2) / STEPS).unwrap_or(u32::MAX);
        let out = match &mut self.card {
            // SAFETY: questions to live objects, and a place of ours for one
            // that is then ours.
            Some(card) => unsafe {
                let buffer: IMFDXGIBuffer = sample.GetBufferByIndex(0)?.cast()?;
                let mut texture: Option<ID3D11Texture2D> = None;
                buffer.GetResource(&ID3D11Texture2D::IID, (&raw mut texture).cast())?;
                let texture = texture.ok_or_else(Error::empty)?;
                let at = buffer.GetSubresourceIndex()?;
                Out::Card(card.fetch(&texture, at, self.shape.size, self.shape.deep)?)
            },
            None => Out::Memory(sample),
        };
        self.there.push((ms, out));
        Ok(())
    }
}

/// Those the system has for this codec, the best first.
pub(super) fn all(codec: Codec) -> std::result::Result<Vec<IMFActivate>, Refused> {
    let how = MFT_ENUM_FLAG(MFT_ENUM_FLAG_SYNCMFT.0 | MFT_ENUM_FLAG_SORTANDFILTER.0);
    media()?
        .transforms(MFT_CATEGORY_VIDEO_DECODER, how, Some(form(codec)), None)
        .map_err(failed("the system's decoders"))
}

/// How the system calls pictures of eight or ten bits.
fn wanted(deep: bool) -> GUID {
    if deep {
        MFVideoFormat_P010
    } else {
        MFVideoFormat_NV12
    }
}

/// Whether nothing is cut off on the left and above. No encoder does that.
fn starts_at_its_corner(kind: &IMFMediaType) -> bool {
    // Two places, each with a fraction and a whole number, and then the size.
    let mut area = [0; 16];
    // SAFETY: a name of the system's, and a place as long as it says.
    let told = unsafe { kind.GetBlob(&MF_MT_MINIMUM_DISPLAY_APERTURE, &mut area, None) };
    told.is_err() || area[..8] == [0; 8]
}

/// What `ask` has for a call, which cannot go on without it. On a machine that
/// has much to do the system's decoder says now and then that it wants more,
/// and has the picture a millisecond later.
fn in_time<T>(
    live: bool,
    mut ask: impl FnMut() -> Result<Option<T>>,
    mut wait: impl FnMut(),
) -> Result<Option<T>> {
    for _ in 0..if live { AGAIN } else { 0 } {
        if let Some(there) = ask()? {
            return Ok(Some(there));
        }
        wait();
    }
    ask()
}

impl super::super::Decoder for Session {
    fn push(&mut self, coded: &[u8], ms: u32) -> std::result::Result<(), Refused> {
        let failed = || failed("a picture");
        let mut data = stream(&self.setup, coded);
        if self.live && self.setup.codec() == Codec::H265 {
            data.extend(NEXT);
        }
        let sample = media()?.sample(&[&data], ms).map_err(failed())?;
        loop {
            // SAFETY: live objects.
            match unsafe { self.transform.ProcessInput(0, &sample, 0) } {
                Ok(()) => return Ok(()),
                // It is full of pictures that are done.
                Err(error) if error.code() == MF_E_NOTACCEPTING => {
                    if !self.pull().map_err(failed())? {
                        return Err(failed()(error));
                    }
                }
                Err(error) => return Err(failed()(error)),
            }
        }
    }

    fn ahead(&self) -> usize {
        if self.card.is_some() { AHEAD } else { 1 }
    }

    fn end(&mut self) -> std::result::Result<(), Refused> {
        self.say(MFT_MESSAGE_NOTIFY_END_OF_STREAM)
            .and_then(|()| self.say(MFT_MESSAGE_COMMAND_DRAIN))
            .map_err(failed("the end"))
    }

    fn take(
        &mut self,
        ms: u32,
        look: &mut dyn FnMut(&Surface<'_>),
    ) -> std::result::Result<bool, Refused> {
        let failed = || failed("a picture");
        let found = in_time(
            self.live,
            || loop {
                if let Some(at) = self.there.iter().position(|(at, _)| *at == ms) {
                    return Ok(Some(at));
                }
                if !self.pull()? {
                    return Ok(None);
                }
            },
            || thread::sleep(SOON),
        );
        let Some(at) = found.map_err(failed())? else {
            return Ok(false);
        };
        match (self.there.swap_remove(at).1, &mut self.card) {
            (Out::Card(picture), Some(card)) => card.read(picture, look).map_err(failed())?,
            (Out::Card(_), None) => return Ok(false),
            (Out::Memory(sample), _) => {
                let memory = Locked::new(&sample, self.lines.0).map_err(failed())?;
                let shape = self.shape;
                let (lines, size) = (self.lines.1, shape.size);
                let surface = lay_out(memory.bytes(), memory.pitch, lines, size, shape.deep);
                look(&surface.ok_or(Refused {
                    what: "a picture's memory",
                    code: 0,
                })?);
            }
        }
        Ok(true)
    }

    fn reset(&mut self) -> std::result::Result<(), Refused> {
        self.there.clear();
        self.say(MFT_MESSAGE_COMMAND_FLUSH)
            .and_then(|()| self.say(MFT_MESSAGE_NOTIFY_START_OF_STREAM))
            .map_err(failed("a new start"))
    }
}

#[cfg(test)]
mod tests {
    use super::{AGAIN, in_time};

    #[test]
    fn a_call_waits_a_moment_for_its_picture_and_a_file_does_not() {
        let asked = |live: bool, there: usize| {
            let (mut asked, mut waited) = (0, 0);
            let found = in_time(
                live,
                || {
                    asked += 1;
                    Ok((asked > there).then_some(asked))
                },
                || waited += 1,
            );
            (found.unwrap(), waited)
        };
        assert_eq!(asked(true, 0), (Some(1), 0));
        assert_eq!(asked(true, 2), (Some(3), 2));
        assert_eq!(asked(true, usize::MAX), (None, AGAIN));
        assert_eq!(asked(false, 2), (None, 0));
    }
}
