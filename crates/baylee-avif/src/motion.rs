//! Selection belongs to the clip, not to an adapter name. A device may
//! accelerate AV1 at 720p but refuse this particular profile or resolution.
//! When both tracks are present, try the AV1 track first. Downloads
//! supply just the chosen codec. A failed implementation is
//! retired for the lifetime of the loop, including mid-stream failures.

mod configuration;
mod native;
#[path = "probe.rs"]
mod probe;
#[cfg(test)]
mod tests;

use crate::{
    AlignedPlanes, Backend, Bounds, CosmeticTracks, Error, Frame, Hevc, Player, Sequence, Track,
    cosmetics,
};
pub use probe::{preferred_backend, probe_backend};
use std::sync::Arc;

enum Media {
    Embedded {
        avif: &'static [u8],
        hevc: &'static [u8],
        threads: u32,
    },
    ShippedAvif {
        bytes: Arc<[u8]>,
        threads: u32,
        hardware_only: bool,
    },
    ShippedHevc(Arc<[u8]>),
    Private(Vec<u8>),
}

impl Media {
    fn bounds(&self) -> &'static Bounds {
        match self {
            Self::Embedded { .. } | Self::ShippedAvif { .. } | Self::ShippedHevc(_) => {
                &Bounds::SHIPPED_LOOP
            }
            Self::Private(_) => &Bounds::COSMETIC,
        }
    }

    fn tracks(&self) -> Result<CosmeticTracks<'_>, Error> {
        match self {
            Self::Embedded { avif, hevc, .. } => Ok(CosmeticTracks::Avif {
                avif,
                hevc: Some(hevc),
            }),
            Self::ShippedAvif { bytes, .. } => Ok(CosmeticTracks::Avif {
                avif: bytes,
                hevc: None,
            }),
            Self::ShippedHevc(bytes) => Ok(CosmeticTracks::Hevc(bytes)),
            Self::Private(bytes) => cosmetics::source(bytes),
        }
    }

    fn software(self) -> Result<Player, Error> {
        match self {
            Self::Embedded { avif, threads, .. } => {
                Player::open_static(avif, &Bounds::SHIPPED_LOOP, threads)
            }
            Self::ShippedAvif {
                hardware_only: true,
                ..
            } => Err(Error::Unsupported("hardware playback required")),
            Self::ShippedAvif { bytes, threads, .. } => {
                Player::open(bytes, &Bounds::SHIPPED_LOOP, threads)
            }
            Self::ShippedHevc(_) => Err(Error::Unsupported("no software fallback for HEVC")),
            Self::Private(bytes) if bytes.starts_with(b"RIFF") => {
                if crate::cosmetic_loop(&bytes).is_none() {
                    return Err(Error::Unsupported("no software fallback for HEVC"));
                }
                Player::open_carrier(bytes)
            }
            Self::Private(bytes) => Player::open_owned(bytes, &Bounds::COSMETIC, 1),
        }
    }
}

enum Decoder {
    Native {
        backend: Backend,
        decoder: Box<native::Decoder>,
    },
    Software(Box<Player>),
}

/// The selected movie determines the presentation clock. A paired track
/// must deliver the same number of pictures of the same size at the same times.
pub struct MotionPlayer {
    media: Option<Media>,
    decoder: Option<Decoder>,
    sequence: Sequence,
    next: usize,
}

enum Output<'a> {
    Tight(&'a mut Frame),
    Aligned(&'a mut AlignedPlanes),
    Discard,
}

fn equivalent(a: &Track, b: &Track) -> bool {
    a.width == b.width
        && a.height == b.height
        && a.samples.len() == b.samples.len()
        && a.samples.iter().zip(&b.samples).all(|(x, y)| {
            u128::from(x.duration_ticks) * u128::from(b.timescale.get())
                == u128::from(y.duration_ticks) * u128::from(a.timescale.get())
        })
}

fn choose<T>(
    after: Option<Backend>,
    mut open: impl FnMut(Backend) -> Option<T>,
) -> Option<(Backend, T)> {
    let choices = [Backend::HardwareAv1, Backend::HardwareHevc];
    let start = match after {
        None => 0,
        Some(Backend::HardwareAv1) => 1,
        Some(Backend::HardwareHevc | Backend::SoftwareAv1) => 2,
    };
    choices[start..]
        .iter()
        .find_map(|&backend| open(backend).map(|d| (backend, d)))
}

fn accelerated(media: &Media, sequence: &Sequence, after: Option<Backend>) -> Option<Decoder> {
    // Alpha is an independent AV1 stream. No HEVC colour-only alternative
    // can replace it. The software decoder preserves both streams.
    if sequence.alpha.is_some() {
        return None;
    }
    let CosmeticTracks::Avif {
        avif: primary,
        hevc: alternate,
    } = media.tracks().ok()?
    else {
        return None;
    };
    let track = &sequence.colour;
    let (backend, decoder) = choose(after, |candidate| match candidate {
        Backend::HardwareAv1 => {
            let config = configuration::av1(primary, track).ok()?;
            native::Decoder::av1(primary, track, config).ok()
        }
        Backend::HardwareHevc => {
            let bytes = alternate?;
            let hevc = Hevc::read(bytes, media.bounds()).ok()?;
            if !equivalent(track, &hevc.track) {
                return None;
            }
            native::Decoder::hevc(bytes, &hevc).ok()
        }
        Backend::SoftwareAv1 => None,
    })?;
    Some(Decoder::Native {
        backend,
        decoder: Box::new(decoder),
    })
}

impl MotionPlayer {
    /// Open a trusted pair of embedded clips for hardware probing and tests.
    ///
    /// # Errors
    ///
    /// The primary AVIF must have a valid timing table and a decoder.
    pub fn open_static(
        avif: &'static [u8],
        hevc: &'static [u8],
        threads: u32,
    ) -> Result<Self, Error> {
        Self::open(Media::Embedded {
            avif,
            hevc,
            threads,
        })
    }

    /// Open the one background selected by [`preferred_backend`]. The caller
    /// must first verify the complete file against a digest compiled into the
    /// client. Never use this for files whose digest comes from a server.
    ///
    /// Both AV1 choices try the AVIF on hardware first. If that fails, the
    /// software decoder takes over the same allocation. HEVC requires a
    /// working device throughout and never requests a second rendition.
    ///
    /// # Errors
    ///
    /// The chosen file must fit [`Bounds::SHIPPED_LOOP`], have the selected
    /// codec and a valid clock, and support at least one decoder.
    pub fn open_shipped(bytes: Arc<[u8]>, backend: Backend, threads: u32) -> Result<Self, Error> {
        Self::open_shipped_with_policy(bytes, backend, threads, false)
    }

    /// As [`Self::open_shipped`], optionally keeping software AV1 out of
    /// both the initial choice and recovery after a hardware failure.
    ///
    /// # Errors
    /// Refuses a movie without an allowed decoder.
    pub fn open_shipped_with_policy(
        bytes: Arc<[u8]>,
        backend: Backend,
        threads: u32,
        hardware_only: bool,
    ) -> Result<Self, Error> {
        Self::open(match backend {
            Backend::HardwareHevc => Media::ShippedHevc(bytes),
            Backend::HardwareAv1 | Backend::SoftwareAv1 => Media::ShippedAvif {
                bytes,
                threads,
                hardware_only,
            },
        })
    }

    /// Open a bounded WebP envelope or standalone AVIF in the isolated
    /// cosmetic child. The parent checks [`crate::cosmetic_sequence`].
    /// A single HEVC rendition requires hardware. If the device refuses
    /// the video, the caller keeps the poster without fetching another file.
    ///
    /// # Errors
    ///
    /// Refuses oversized, malformed or undecodable input.
    pub fn open_cosmetic(bytes: Vec<u8>) -> Result<Self, Error> {
        Self::open(Media::Private(bytes))
    }

    fn open(media: Media) -> Result<Self, Error> {
        let sequence = match media.tracks()? {
            CosmeticTracks::Avif { avif, .. } => Sequence::read(avif, media.bounds())?,
            CosmeticTracks::Hevc(bytes) => {
                let hevc = Hevc::read(bytes, media.bounds())?;
                let decoder = native::Decoder::hevc(bytes, &hevc)?;
                return Ok(Self {
                    media: Some(media),
                    decoder: Some(Decoder::Native {
                        backend: Backend::HardwareHevc,
                        decoder: Box::new(decoder),
                    }),
                    sequence: hevc.into_sequence(),
                    next: 0,
                });
            }
        };
        let mut player = Self {
            media: Some(media),
            decoder: None,
            sequence,
            next: 0,
        };
        player.select(None)?;
        Ok(player)
    }

    fn select(&mut self, after: Option<Backend>) -> Result<(), Error> {
        // Release a failed hardware session before reserving another.
        self.decoder = None;
        let media = self
            .media
            .take()
            .ok_or(Error::Decode("exhausted playback choices"))?;
        self.decoder = Some(
            if let Some(hardware) = accelerated(&media, &self.sequence, after) {
                self.media = Some(media);
                hardware
            } else {
                Decoder::Software(Box::new(media.software()?))
            },
        );
        Ok(())
    }

    /// Only a successful decode proves the advertised backend works.
    #[must_use]
    pub fn backend(&self) -> Backend {
        match self.decoder {
            Some(Decoder::Native { backend, .. }) => backend,
            _ => Backend::SoftwareAv1,
        }
    }

    /// Primary dimensions and rational clock.
    #[must_use]
    pub fn sequence(&self) -> &Sequence {
        &self.sequence
    }

    /// Write one display-order picture into reusable 4:2:0 planes.
    ///
    /// # Errors
    ///
    /// All available decoders failed.
    pub fn advance(&mut self, frame: &mut Frame) -> Result<usize, Error> {
        self.step(Output::Tight(frame))
    }

    /// Write a display-order picture directly into the renderer's ring.
    ///
    /// # Errors
    ///
    /// All available decoders failed.
    pub fn advance_aligned(&mut self, frame: &mut AlignedPlanes) -> Result<usize, Error> {
        self.step(Output::Aligned(frame))
    }

    /// Skip a late picture while preserving future prediction references.
    ///
    /// # Errors
    ///
    /// All available decoders failed.
    pub fn discard(&mut self) -> Result<(), Error> {
        self.step(Output::Discard).map(|_| ())
    }

    fn step(&mut self, mut output: Output<'_>) -> Result<usize, Error> {
        let index = self.next;
        let mut skip = 0;
        loop {
            let backend = self.backend();
            let result = (0..skip)
                .try_for_each(|_| self.decode(&mut Output::Discard))
                .and_then(|()| self.decode(&mut output));
            match result {
                Ok(()) => {
                    self.next = (index + 1) % self.sequence.colour.samples.len();
                    return Ok(index);
                }
                Err(error) if backend == Backend::SoftwareAv1 => return Err(error),
                Err(_) => {
                    self.select(Some(backend))?;
                    // Each rendition begins at a keyframe. Rebuild references
                    // only on a device failure and at most once per backend.
                    skip = index;
                }
            }
        }
    }

    fn decode(&mut self, output: &mut Output<'_>) -> Result<(), Error> {
        match self
            .decoder
            .as_mut()
            .ok_or(Error::Decode("closed decoder"))?
        {
            Decoder::Software(player) => match output {
                Output::Tight(out) => player.advance(out).map(|_| ()),
                Output::Aligned(out) => player.advance_aligned(out).map(|_| ()),
                Output::Discard => player.discard(),
            },
            Decoder::Native { backend, decoder } => {
                let media = self.media.as_ref().ok_or(Error::Decode("missing source"))?;
                let bytes = match (*backend, media.tracks()?) {
                    (Backend::HardwareAv1, CosmeticTracks::Avif { avif, .. }) => avif,
                    (
                        Backend::HardwareHevc,
                        CosmeticTracks::Hevc(bytes)
                        | CosmeticTracks::Avif {
                            hevc: Some(bytes), ..
                        },
                    ) => bytes,
                    _ => return Err(Error::Decode("missing hardware track")),
                };
                decoder.render(bytes, output)
            }
        }
    }
}
