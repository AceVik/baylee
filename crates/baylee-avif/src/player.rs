//! A sequence played frame after frame: the file's bytes, its tables, and a
//! decoder for each track, starting over at the first frame (a key frame)
//! when the sequence ends.

use std::sync::Arc;

use crate::dav1d::Decoder;
use crate::{AlignedPlanes, Bounds, Error, Frame, Sequence};

enum Source {
    Static(&'static [u8]),
    Shared(Arc<[u8]>),
    Owned(Vec<u8>),
    Carrier(Vec<u8>),
}

impl Source {
    fn as_slice(&self) -> &[u8] {
        match self {
            Self::Static(bytes) => bytes,
            Self::Shared(bytes) => bytes,
            Self::Owned(bytes) => bytes,
            Self::Carrier(webp) => crate::cosmetic_loop(webp).unwrap_or_default(),
        }
    }
}

/// Plays one sequence. Owns everything it reads, so it can live on a worker
/// thread while the caller keeps the bytes for a still elsewhere.
pub struct Player {
    bytes: Source,
    sequence: Sequence,
    colour: Decoder,
    alpha: Option<Decoder>,
    /// The frame the next call decodes.
    next: usize,
    /// Decode the alpha track into the caller's recycled alpha buffer.
    alpha_frame: Frame,
}

impl Player {
    /// Decode both items of a reviewed, transparent 512-square still.
    ///
    /// # Errors
    /// A box, extent, coded dimension or output plane is invalid.
    pub fn sticker(bytes: &[u8]) -> Result<Frame, Error> {
        let (colour, alpha) = crate::sticker::still(bytes)?;
        let read = |sample: &[u8], mask: bool| {
            // The plane decoder limits the pixel count and checks the exact
            // dimensions. Alpha is monochrome, unlike the landscape profile.
            let mut frame = Frame::default();
            Decoder::open(1, 512 * 512)?.decode(sample, 512, 512, Some(&mut frame), mask)?;
            Ok::<_, Error>(frame)
        };
        let mut frame = read(colour, false)?;
        frame.alpha = Some(read(alpha, true)?.y);
        Ok(frame)
    }

    /// Decode one approved, opaque still from the landscape publisher. Its
    /// single media box holds exactly the AV1 sample. There are no auxiliary
    /// planes, tiles, or external data references to follow. As with loops,
    /// only a file matching a digest compiled into the client may use this
    /// decoder in the client process.
    ///
    /// # Errors
    /// Rejects sequences, invalid boxes, a missing sample or a coded size
    /// different from the one requested. Checks the AV1 header before
    /// opening a decoder and the decoded dimensions before copying pixels.
    pub fn poster(bytes: &[u8], bounds: &Bounds, width: u32, height: u32) -> Result<Frame, Error> {
        let sample = crate::poster_sample(bytes, bounds, width, height)?;
        crate::dav1d::check_header(sample, width, height)?;
        let mut frame = Frame::default();
        let mut decoder = Decoder::open(1, bounds.max_pixels())?;
        decoder.decode(sample, width, height, Some(&mut frame), false)?;
        Ok(frame)
    }

    pub(crate) fn open_carrier(webp: Vec<u8>) -> Result<Self, Error> {
        Self::open_source(Source::Carrier(webp), &Bounds::COSMETIC, 1)
    }

    /// Reads the sequence in `bytes` within `bounds` and opens a decoder for
    /// each of its tracks on `threads` threads.
    ///
    /// # Errors
    ///
    /// The file is refused by [`Sequence::read`] or a decoder will not open.
    pub fn open(bytes: Arc<[u8]>, bounds: &Bounds, threads: u32) -> Result<Self, Error> {
        Self::open_source(Source::Shared(bytes), bounds, threads)
    }

    /// Take ownership of a buffer read from a pipe without copying the
    /// compressed file into a second allocation.
    ///
    /// # Errors
    ///
    /// The file is refused by [`Sequence::read`] or a decoder will not open.
    pub fn open_owned(bytes: Vec<u8>, bounds: &Bounds, threads: u32) -> Result<Self, Error> {
        Self::open_source(Source::Owned(bytes), bounds, threads)
    }

    /// Opens a sequence backed by `'static` bytes (`include_bytes!`) without
    /// cloning the file onto the heap.
    ///
    /// # Errors
    ///
    /// The file is refused by [`Sequence::read`] or a decoder will not open.
    pub fn open_static(bytes: &'static [u8], bounds: &Bounds, threads: u32) -> Result<Self, Error> {
        Self::open_source(Source::Static(bytes), bounds, threads)
    }

    fn open_source(bytes: Source, bounds: &Bounds, threads: u32) -> Result<Self, Error> {
        let sequence = Sequence::read(bytes.as_slice(), bounds)?;
        let colour = Decoder::open(threads, bounds.max_pixels())?;
        let alpha = match sequence.alpha {
            Some(_) => Some(Decoder::open(1, bounds.max_pixels())?),
            None => None,
        };
        Ok(Self {
            bytes,
            sequence,
            colour,
            alpha,
            next: 0,
            alpha_frame: Frame::default(),
        })
    }

    /// The tables this player reads.
    #[must_use]
    pub fn sequence(&self) -> &Sequence {
        &self.sequence
    }

    /// How many frames one pass has.
    #[must_use]
    pub fn frames(&self) -> usize {
        self.sequence.colour.samples.len()
    }

    /// The frame the next [`Self::advance`] decodes.
    #[must_use]
    pub fn next_index(&self) -> usize {
        self.next
    }

    /// Decodes the next frame into `frame` (its buffers reused) and returns
    /// its index and how long it is shown in whole milliseconds. After the
    /// last frame the decoder forgets its references and the next call decodes
    /// the first again, so a caller that holds a sequence which does not
    /// repeat stops calling.
    ///
    /// # Errors
    ///
    /// The decoder refused a sample or made a frame its track did not
    /// declare. The player is then left at the frame that failed.
    pub fn advance(&mut self, frame: &mut Frame) -> Result<(usize, u32), Error> {
        self.decode(Some(frame))
    }

    /// Decode a late sample to advance AV1 references, without copying its
    /// output planes. The next frame is identical to sequential playback.
    ///
    /// # Errors
    ///
    /// Invalid samples are refused just as in [`Self::advance`].
    pub fn discard(&mut self) -> Result<(), Error> {
        self.decode(None).map(|_| ())
    }

    fn decode(&mut self, mut frame: Option<&mut Frame>) -> Result<(usize, u32), Error> {
        let index = self.next;
        let raw = self.bytes.as_slice();
        let track = &self.sequence.colour;
        let sample = track.samples[index];
        let bytes = &raw[sample.offset..sample.offset + sample.len];
        self.colour.decode(
            bytes,
            track.width,
            track.height,
            frame.as_deref_mut(),
            false,
        )?;
        match (&mut self.alpha, &self.sequence.alpha) {
            (Some(decoder), Some(alpha)) => {
                let a = alpha.samples[index];
                let bytes = &raw[a.offset..a.offset + a.len];
                if let Some(output) = frame.as_deref_mut() {
                    self.alpha_frame.y = output.alpha.take().unwrap_or_default();
                }
                decoder.decode(
                    bytes,
                    alpha.width,
                    alpha.height,
                    frame.as_ref().map(|_| &mut self.alpha_frame),
                    true,
                )?;
                if let Some(output) = frame {
                    output.alpha = Some(std::mem::take(&mut self.alpha_frame.y));
                }
            }
            _ => {
                if let Some(output) = frame {
                    output.alpha = None;
                }
            }
        }
        let ms = sample.duration_ms(track.timescale).min(u64::from(u32::MAX)) as u32;
        self.step_index();
        Ok((index, ms))
    }

    /// Decodes the next 8-bit 4:2:0 colour frame directly into 256-byte
    /// row-aligned `planes` (zero heap allocations after first call) and
    /// returns the decoded sample index within the pass.
    ///
    /// # Errors
    ///
    /// The decoder refused a sample or made a frame its track did not declare.
    pub fn advance_aligned(&mut self, planes: &mut AlignedPlanes) -> Result<usize, Error> {
        let index = self.next;
        let raw = self.bytes.as_slice();
        let track = &self.sequence.colour;
        let sample = track.samples[index];
        let bytes = &raw[sample.offset..sample.offset + sample.len];
        self.colour
            .decode_aligned(bytes, track.width, track.height, planes)?;
        self.step_index();
        Ok(index)
    }

    fn step_index(&mut self) {
        self.next += 1;
        if self.next == self.sequence.colour.samples.len() {
            self.next = 0;
            self.colour.flush();
            if let Some(decoder) = &mut self.alpha {
                decoder.flush();
            }
        }
    }
}
