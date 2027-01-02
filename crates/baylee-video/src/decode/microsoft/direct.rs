//! H.265 and AV1 on the card without a decoder of the system's.
//!
//! Every card that decodes them says so to Direct3D, but the system's own
//! decoders for them come from a store, and few players went there. So the
//! headers are read here ([`headers`](super::super::headers)), and the card
//! gets the rest as it is.

use std::time::{Duration, Instant};

use windows::{
    Win32::Graphics::{
        Direct3D11::{
            D3D11_BIND_DECODER, D3D11_TEX2D_VDOV, D3D11_TEXTURE2D_DESC, D3D11_USAGE_DEFAULT,
            D3D11_VDOV_DIMENSION_TEXTURE2D, D3D11_VIDEO_DECODER_BUFFER_BITSTREAM,
            D3D11_VIDEO_DECODER_BUFFER_DESC,
            D3D11_VIDEO_DECODER_BUFFER_INVERSE_QUANTIZATION_MATRIX,
            D3D11_VIDEO_DECODER_BUFFER_PICTURE_PARAMETERS,
            D3D11_VIDEO_DECODER_BUFFER_SLICE_CONTROL, D3D11_VIDEO_DECODER_BUFFER_TYPE,
            D3D11_VIDEO_DECODER_CONFIG, D3D11_VIDEO_DECODER_DESC,
            D3D11_VIDEO_DECODER_OUTPUT_VIEW_DESC, D3D11_VIDEO_DECODER_OUTPUT_VIEW_DESC_0,
            ID3D11Texture2D, ID3D11VideoContext, ID3D11VideoDecoder, ID3D11VideoDecoderOutputView,
            ID3D11VideoDevice,
        },
        Dxgi::Common::DXGI_SAMPLE_DESC,
    },
    core::{Error, GUID, HRESULT, Interface, Result},
};

use super::profile;
use crate::{
    Codec, Setup,
    decode::headers::{Job, PLACES, Stream, Work},
    encode::Refused,
    microsoft::{
        card::{Card, Fetched, decodes, layout},
        failed,
    },
    stream::Shape,
    view::Surface,
};

/// As many pictures a card works on without waiting.
const AHEAD: usize = 4;
/// The sides of a picture in the card's memory are a multiple of this, which
/// is the largest block of both codecs.
const BLOCK: u32 = 128;
/// `DXVA_NoEncrypt`: nothing is encrypted.
const OPEN: GUID = GUID::from_u128(0x1b81bed0_a0c7_11d3_b984_00c04f2e73c5);
/// `E_PENDING`, and `D3DERR_WASSTILLDRAWING`, which some drivers say instead.
const BUSY: [HRESULT; 2] = [
    HRESULT(0x8000_000A_u32.cast_signed()),
    HRESULT(0x8876_021C_u32.cast_signed()),
];
/// A card that is busy for longer does not come back.
const PATIENCE: Duration = Duration::from_secs(2);

const MISSING: Refused = Refused {
    what: "a card that decodes this",
    code: 0,
};

/// The card's decoder for one stream, and its pictures.
struct Made {
    decoder: ID3D11VideoDecoder,
    all: ID3D11Texture2D,
    views: Vec<ID3D11VideoDecoderOutputView>,
}

pub(in crate::decode) struct Session {
    card: Card,
    calls: ID3D11VideoContext,
    maker: Made,
    stream: Stream,
    codec: Codec,
    shape: Shape,
    /// What was shown and not taken yet.
    there: Vec<(u32, Fetched)>,
}

// SAFETY: every call on a card's objects is guarded by a lock of its own, see
// `Card`, and `&mut self` is all that reaches them.
unsafe impl Send for Session {}

/// Whether a card here decodes it.
pub(super) fn knows(codec: Codec) -> bool {
    let shape = Shape {
        size: (1280, 720),
        deep: false,
        profile: [0; 12],
    };
    Card::find(|card| decodes(card, profile(codec, shape), shape.size, shape.deep)).is_some()
}

impl Session {
    pub(in crate::decode) fn open(
        setup: &Setup,
        shape: Shape,
    ) -> std::result::Result<Self, Refused> {
        let (codec, stream) = (setup.codec(), Stream::new(setup).map_err(|_| MISSING)?);
        let fits = |card: &ID3D11VideoDevice| {
            decodes(card, profile(codec, shape), stream.size(), shape.deep)
        };
        let card = Card::find(fits).ok_or(MISSING)?;
        let maker = Made::new(&card, codec, shape, stream.size());
        let maker = maker.map_err(failed("a decoder of the card"))?;
        let calls = card.context.cast();
        Ok(Self {
            calls: calls.map_err(failed("a decoder of the card"))?,
            card,
            maker,
            stream,
            codec,
            shape,
            there: Vec::new(),
        })
    }

    /// Hands one picture to the card.
    fn make(&self, work: &Work) -> Result<()> {
        let view = self.maker.views.get(usize::from(work.place));
        let view = view.ok_or_else(Error::empty)?;
        let begun = Instant::now();
        loop {
            // SAFETY: live objects of one card, and no key.
            let told = unsafe {
                self.calls
                    .DecoderBeginFrame(&self.maker.decoder, view, 0, None)
            };
            match told {
                Err(error) if BUSY.contains(&error.code()) && begun.elapsed() < PATIENCE => {
                    std::thread::sleep(Duration::from_micros(200));
                }
                told => break told?,
            }
        }
        let told = self.tell(work);
        // SAFETY: begun above. That has to end, whatever came between.
        let ended = unsafe { self.calls.DecoderEndFrame(&self.maker.decoder) };
        told.and(ended)
    }

    fn tell(&self, work: &Work) -> Result<()> {
        let mut all = Vec::with_capacity(4);
        all.push(self.hand(D3D11_VIDEO_DECODER_BUFFER_PICTURE_PARAMETERS, &work.about)?);
        if let Some(weights) = &work.weights {
            all.push(self.hand(
                D3D11_VIDEO_DECODER_BUFFER_INVERSE_QUANTIZATION_MATRIX,
                weights,
            )?);
        }
        all.push(self.hand(D3D11_VIDEO_DECODER_BUFFER_SLICE_CONTROL, &work.pieces)?);
        all.push(self.hand(D3D11_VIDEO_DECODER_BUFFER_BITSTREAM, &work.coded)?);
        // SAFETY: live objects, and descriptions of what was filled just now.
        unsafe { self.calls.SubmitDecoderBuffers(&self.maker.decoder, &all) }
    }

    /// Copies `data` to where the driver wants it, if it has room for it.
    fn hand(
        &self,
        kind: D3D11_VIDEO_DECODER_BUFFER_TYPE,
        data: &[u8],
    ) -> Result<D3D11_VIDEO_DECODER_BUFFER_DESC> {
        let (mut room, mut to) = (0, std::ptr::null_mut());
        let decoder = &self.maker.decoder;
        // SAFETY: live objects, and places of ours for an address and how many
        // bytes may be written there until it is given back. No more are.
        let fits = unsafe {
            self.calls
                .GetDecoderBuffer(decoder, kind, &raw mut room, &raw mut to)?;
            let fits = !to.is_null() && data.len() <= room as usize;
            if fits {
                std::ptr::copy_nonoverlapping(data.as_ptr(), to.cast::<u8>(), data.len());
            }
            self.calls.ReleaseDecoderBuffer(decoder, kind)?;
            fits
        };
        if !fits {
            return Err(Error::empty());
        }
        Ok(D3D11_VIDEO_DECODER_BUFFER_DESC {
            BufferType: kind,
            DataSize: data.len() as u32,
            ..Default::default()
        })
    }
}

impl Made {
    fn new(card: &Card, codec: Codec, shape: Shape, size: (u32, u32)) -> Result<Self> {
        let device: ID3D11VideoDevice = card.device.cast()?;
        let about = D3D11_VIDEO_DECODER_DESC {
            Guid: profile(codec, shape),
            SampleWidth: size.0,
            SampleHeight: size.1,
            OutputFormat: layout(shape.deep),
        };
        // SAFETY: questions to a live object, by a description and a number,
        // with a place of ours for each answer.
        let fits = |at| unsafe {
            let mut one = D3D11_VIDEO_DECODER_CONFIG::default();
            device
                .GetVideoDecoderConfig(&raw const about, at, &raw mut one)
                .ok()?;
            // The card reads the coded data itself.
            (one.ConfigBitstreamRaw == 1 && one.guidConfigBitstreamEncryption == OPEN)
                .then_some(one)
        };
        // SAFETY: the same.
        let count = unsafe { device.GetVideoDecoderConfigCount(&raw const about) }?;
        let how = (0..count).find_map(fits).ok_or_else(Error::empty)?;
        let room = D3D11_TEXTURE2D_DESC {
            Width: size.0.next_multiple_of(BLOCK),
            Height: size.1.next_multiple_of(BLOCK),
            MipLevels: 1,
            ArraySize: u32::from(PLACES),
            Format: layout(shape.deep),
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: D3D11_BIND_DECODER.0.cast_unsigned(),
            CPUAccessFlags: 0,
            MiscFlags: 0,
        };
        let mut all = None;
        // SAFETY: descriptions, no first content, and a place of ours for an
        // object that is then ours.
        let decoder = unsafe {
            card.device
                .CreateTexture2D(&raw const room, None, Some(&raw mut all))?;
            device.CreateVideoDecoder(&raw const about, &raw const how)?
        };
        let all: ID3D11Texture2D = all.ok_or_else(Error::empty)?;
        let view = |at: u8| {
            let about = D3D11_VIDEO_DECODER_OUTPUT_VIEW_DESC {
                DecodeProfile: profile(codec, shape),
                ViewDimension: D3D11_VDOV_DIMENSION_TEXTURE2D,
                Anonymous: D3D11_VIDEO_DECODER_OUTPUT_VIEW_DESC_0 {
                    Texture2D: D3D11_TEX2D_VDOV {
                        ArraySlice: u32::from(at),
                    },
                },
            };
            let mut view = None;
            // SAFETY: a live texture, one of its pictures, and a place of ours
            // for an object that is then ours.
            unsafe {
                device.CreateVideoDecoderOutputView(&all, &raw const about, Some(&raw mut view))
            }?;
            view.ok_or_else(Error::empty)
        };
        Ok(Self {
            decoder,
            views: (0..PLACES).map(view).collect::<Result<_>>()?,
            all,
        })
    }
}

impl super::super::Decoder for Session {
    fn push(&mut self, coded: &[u8], ms: u32) -> std::result::Result<(), Refused> {
        let damaged = |_| Refused {
            what: "a picture",
            code: 0,
        };
        for job in self.stream.next(coded).map_err(damaged)? {
            match job {
                Job::Make(work) => self.make(&work).map_err(failed("a picture"))?,
                // Its place may hold another one after the next picture.
                Job::Show(place) => {
                    let (size, deep) = (self.shape.size, self.shape.deep);
                    let (all, at) = (&self.maker.all, u32::from(place));
                    let picture = self.card.fetch(all, at, size, deep);
                    self.there.push((ms, picture.map_err(failed("a picture"))?));
                }
            }
        }
        Ok(())
    }

    fn ahead(&self) -> usize {
        AHEAD
    }

    fn end(&mut self) -> std::result::Result<(), Refused> {
        Ok(())
    }

    fn take(
        &mut self,
        ms: u32,
        look: &mut dyn FnMut(&Surface<'_>),
    ) -> std::result::Result<bool, Refused> {
        let Some(at) = self.there.iter().position(|(at, _)| *at == ms) else {
            return Ok(false);
        };
        let (_, picture) = self.there.swap_remove(at);
        self.card.read(picture, look).map_err(failed("a picture"))?;
        Ok(true)
    }

    fn reset(&mut self) -> std::result::Result<(), Refused> {
        self.stream.reset();
        for (_, picture) in self.there.drain(..) {
            self.card.keep(picture);
        }
        Ok(())
    }

    fn turn(&mut self, setup: &Setup, shape: Shape) -> std::result::Result<bool, Refused> {
        let stream = Stream::new(setup).map_err(|_| MISSING)?;
        if setup.codec() != self.codec {
            return Ok(false);
        }
        let maker = Made::new(&self.card, self.codec, shape, stream.size());
        let maker = maker.map_err(failed("a decoder of the card"))?;
        self.there.clear();
        (self.maker, self.stream, self.shape) = (maker, stream, shape);
        Ok(true)
    }
}
