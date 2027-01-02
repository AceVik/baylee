//! Received videos, picture after picture.
//!
//! The hardware is asked first, then what the system brings, and AV1 is read
//! by a decoder of our own where neither knows it. Whichever it is, it gets
//! nothing but the pictures of a [`Movie`] that [`Movie::read`] has found to be
//! one of ours, and it runs in the helper process.

#[cfg(target_vendor = "apple")]
mod apple;
mod av1;
#[cfg(any(target_os = "windows", test, feature = "measure"))]
#[cfg_attr(
    not(any(target_os = "windows", test)),
    allow(dead_code, unused_imports)
)]
mod headers;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "windows")]
mod microsoft;
#[cfg(test)]
pub(crate) mod tests;

#[cfg(any(test, feature = "measure"))]
pub(crate) use headers::samples::{CALLS, digest, qualities, tools};
#[cfg(any(target_os = "windows", test))]
pub(crate) use headers::told;

use crate::{
    Codec, Movie, Setup,
    encode::Refused,
    stream::Shape,
    view::{Surface, bytes, show},
};

/// What a decoder holds back at most before a picture comes out.
pub(crate) const MOST_HELD: usize = 32;

/// What is decoded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Use {
    /// A file, as quickly as it goes: several pictures at a time.
    File,
    /// A call, each picture before the next one comes.
    Live,
}

/// A decoder of the system's or our own.
pub(crate) trait Decoder: Send {
    /// Takes a coded picture that is shown at `ms`.
    fn push(&mut self, coded: &[u8], ms: u32) -> Result<(), Refused>;

    /// How many it works on at the same time, if it gets them.
    fn ahead(&self) -> usize {
        1
    }

    /// Nothing more comes: what was held back may come out.
    fn end(&mut self) -> Result<(), Refused>;

    /// Hands the picture for `ms` to `look` and forgets it, or says that it is
    /// not there yet.
    fn take(&mut self, ms: u32, look: &mut dyn FnMut(&Surface<'_>)) -> Result<bool, Refused>;

    /// Forgets everything. The next picture is one to start with.
    fn reset(&mut self) -> Result<(), Refused>;

    /// Goes on with another stream of the same codec, if it can: that is
    /// quicker than to open another one. For a call alone.
    fn turn(&mut self, _: &Setup, _: Shape) -> Result<bool, Refused> {
        Ok(false)
    }
}

/// Who may decode, the best first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Maker {
    /// Apple's `VideoToolbox`, which takes the media engine if it can.
    #[cfg(target_vendor = "apple")]
    Apple,
    /// NVIDIA's decoder.
    #[cfg(target_os = "linux")]
    Nvidia,
    /// AMD's and Intel's.
    #[cfg(target_os = "linux")]
    Vaapi,
    /// The distribution's `libavcodec` on the processor.
    #[cfg(target_os = "linux")]
    System,
    /// What Windows decodes with, on the card if that can.
    #[cfg(target_os = "windows")]
    Media,
    /// The card alone, for H.265 and AV1.
    #[cfg(target_os = "windows")]
    Card,
    /// AV1 on the processor, with what is in this crate.
    Own,
}

impl Maker {
    /// Those that no file can take over, since they are safe Rust: on a Mac
    /// and a phone even the one of this crate is not.
    pub const SAFE: &[Self] = &[
        #[cfg(not(target_arch = "aarch64"))]
        Self::Own,
    ];

    /// Those of this system, the best first.
    pub const ALL: &[Self] = &[
        #[cfg(target_vendor = "apple")]
        Self::Apple,
        #[cfg(target_os = "linux")]
        Self::Nvidia,
        #[cfg(target_os = "linux")]
        Self::Vaapi,
        #[cfg(target_os = "linux")]
        Self::System,
        #[cfg(target_os = "windows")]
        Self::Media,
        #[cfg(target_os = "windows")]
        Self::Card,
        Self::Own,
    ];

    /// Whether it can go on from an earlier picture when those in between were
    /// lost. AMD's decoder of H.264 then takes a wrong one, whoever made the
    /// stream, and says nothing (Mesa 26.2).
    #[must_use]
    pub fn mends(self, codec: Codec) -> bool {
        #[cfg(target_os = "linux")]
        if self == Self::Vaapi {
            return codec != Codec::H264;
        }
        let _ = codec;
        true
    }

    pub(crate) fn open(
        self,
        setup: &Setup,
        shape: Shape,
        of: Use,
    ) -> Result<Box<dyn Decoder>, Refused> {
        match self {
            #[cfg(target_vendor = "apple")]
            Self::Apple => Ok(Box::new(apple::Session::open(setup, shape, of)?)),
            #[cfg(target_os = "linux")]
            Self::Nvidia | Self::Vaapi | Self::System => {
                Ok(Box::new(linux::Session::open(self, setup, shape, of)?))
            }
            #[cfg(target_os = "windows")]
            Self::Media => Ok(Box::new(microsoft::Session::open(setup, shape, of)?)),
            #[cfg(target_os = "windows")]
            Self::Card => Ok(Box::new(microsoft::Direct::open(setup, shape)?)),
            Self::Own => match setup.codec() {
                Codec::Av1 => Ok(Box::new(av1::Session::open(shape, of)?)),
                _ => Err(Refused {
                    what: "this codec",
                    code: 0,
                }),
            },
        }
    }
}

/// Whether this system has something in the locked process that reads such
/// pictures. Costs little, and opens no decoder.
#[must_use]
pub fn reads(codec: Codec) -> bool {
    // Ours reads AV1 everywhere.
    if codec == Codec::Av1 {
        return true;
    }
    #[cfg(target_os = "linux")]
    return linux::knows(codec);
    #[cfg(target_os = "windows")]
    return microsoft::knows(codec);
    // VideoToolbox has both since macOS 10.13, in the processor if it must.
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    return cfg!(target_vendor = "apple");
}

/// The pictures of a movie, in the order they are shown.
pub struct Reader<'a> {
    movie: &'a Movie<'a>,
    shape: Shape,
    size: (u32, u32),
    /// When each picture is shown, in that order.
    due: Vec<u32>,
    /// Where reading can start, in the order of the file.
    starts: Vec<usize>,
    decoder: Box<dyn Decoder>,
    maker: Maker,
    /// The decoders not tried yet.
    left: &'a [Maker],
    /// The next one to go in, in the order of the file.
    next: usize,
    /// How many went in and did not come out.
    inside: usize,
    /// The next one to come out, in the order they are shown.
    at: usize,
    /// What comes out before that is not shown.
    from: usize,
    /// What is earlier than this cannot be read from where reading started.
    begin: u32,
    ended: bool,
}

impl<'a> Reader<'a> {
    /// Opens the first decoder that gives the first picture.
    ///
    /// # Errors
    /// Nobody here can read it, or its headers are damaged.
    pub fn open(movie: &'a Movie<'a>) -> Result<Self, Refused> {
        Self::open_by(movie, Maker::ALL)
    }

    /// The same with only these decoders, the best first.
    ///
    /// # Errors
    /// As for [`Self::open`].
    pub fn open_by(movie: &'a Movie<'a>, makers: &'a [Maker]) -> Result<Self, Refused> {
        let broken = Refused {
            what: "the headers",
            code: 0,
        };
        let setup = &movie.video.setup;
        let shape = setup.shape().map_err(|_| broken)?;
        let size = movie.size().map_err(|_| broken)?;
        let mut due: Vec<u32> = movie.video.pictures.iter().map(|p| p.ms).collect();
        due.sort_unstable();
        let starts = movie
            .video
            .pictures
            .iter()
            .enumerate()
            .filter(|(_, picture)| setup.starts(picture.coded))
            .map(|(at, _)| at)
            .collect();
        let (decoder, maker, left) = find(movie, shape, makers)?;
        Ok(Self {
            movie,
            shape,
            size,
            due,
            starts,
            decoder,
            maker,
            left,
            next: 0,
            inside: 0,
            at: 0,
            from: 0,
            begin: 0,
            ended: false,
        })
    }

    /// Who decodes.
    pub fn maker(&self) -> Maker {
        self.maker
    }

    /// The size of every picture as it is shown.
    pub fn size(&self) -> (u32, u32) {
        self.size
    }

    /// Goes on with the picture that is on the glass at `ms`.
    ///
    /// # Errors
    /// The decoder did not survive it, and there is no other.
    pub fn seek(&mut self, ms: u32) -> Result<(), Refused> {
        let to = self.due.partition_point(|due| *due <= ms).max(1) - 1;
        let pictures = &self.movie.video.pictures;
        let start = self
            .starts
            .iter()
            .rfind(|at| pictures[**at].ms <= self.due[to])
            .copied()
            .unwrap_or_default();
        // Reading on is quicker than starting over, if that lies ahead.
        if to < self.at || start >= self.next {
            if self.decoder.reset().is_err() {
                self.replace()?;
            }
            (self.next, self.inside) = (start, 0);
            self.begin = pictures[start].ms;
            self.at = self.due.partition_point(|due| *due < self.begin);
            self.ended = false;
        }
        self.from = to;
        Ok(())
    }

    /// Leaves out what would be shown before `ms`, for somebody who is late.
    pub fn skip(&mut self, ms: u32) {
        let to = self.due.partition_point(|due| *due <= ms).max(1) - 1;
        self.from = self.from.max(to);
    }

    /// Puts the next picture into `out`, in `to` pixels, and says when it is
    /// shown. None after the last. `to` is even and not larger than the
    /// picture, as [`crate::view::within`] gives it, and `out` as long as
    /// [`bytes`] says.
    ///
    /// # Errors
    /// No decoder here can go on.
    pub fn next(&mut self, to: (u32, u32), out: &mut [u8]) -> Result<Option<u32>, Refused> {
        if out.len() != bytes(to) {
            return Err(Refused {
                what: "room for a picture",
                code: 0,
            });
        }
        loop {
            let Some(&ms) = self.due.get(self.at) else {
                return Ok(None);
            };
            let shown = self.at >= self.from;
            let size = self.size;
            let mut look = |surface: &Surface<'_>| {
                if shown {
                    let size = (size.0 as usize, size.1 as usize);
                    // What a chip filled its blocks with is not looked at.
                    show(&Surface { size, ..*surface }, to, out);
                }
            };
            match self.feed(ms, &mut look) {
                Ok(()) => {
                    self.at += 1;
                    if shown {
                        return Ok(Some(ms));
                    }
                }
                Err(refused) => {
                    if self.left.is_empty() {
                        return Err(refused);
                    }
                    self.replace()?;
                    let (at, from) = (self.at, self.from);
                    self.next = usize::MAX;
                    self.at = usize::MAX;
                    self.seek(self.due[at])?;
                    self.from = from.max(at);
                }
            }
        }
    }

    /// Feeds the decoder until it gives the picture for `ms`.
    fn feed(&mut self, ms: u32, look: &mut dyn FnMut(&Surface<'_>)) -> Result<(), Refused> {
        let pictures = &self.movie.video.pictures;
        let mut held = 0;
        loop {
            // Two go in for one that comes out until it has enough to do, so
            // that the first one does not wait for that.
            let full = self.inside >= self.decoder.ahead() || self.next >= pictures.len();
            if (full || held > 1) && self.decoder.take(ms, look)? {
                self.inside = self.inside.saturating_sub(1);
                return Ok(());
            }
            if let Some(picture) = pictures.get(self.next) {
                self.next += 1;
                // It refers to pictures from before the start.
                if picture.ms < self.begin {
                    continue;
                }
                self.decoder.push(picture.coded, picture.ms)?;
                self.inside += 1;
                held += 1;
            } else if !self.ended {
                self.decoder.end()?;
                self.ended = true;
            } else {
                return Err(Refused {
                    what: "a picture that is missing",
                    code: 0,
                });
            }
            if held > MOST_HELD {
                return Err(Refused {
                    what: "a picture in time",
                    code: 0,
                });
            }
        }
    }

    /// Takes the next decoder there is.
    fn replace(&mut self) -> Result<(), Refused> {
        (self.decoder, self.maker, self.left) = find(self.movie, self.shape, self.left)?;
        Ok(())
    }
}

type Found<'a> = (Box<dyn Decoder>, Maker, &'a [Maker]);

/// The first decoder that gives the first picture. That one opens says
/// nothing: many a driver refuses a size or a depth only when it sees it.
fn find<'a>(movie: &Movie<'_>, shape: Shape, makers: &'a [Maker]) -> Result<Found<'a>, Refused> {
    let mut last = Refused {
        what: "a decoder",
        code: 0,
    };
    let pictures = &movie.video.pictures;
    for (at, maker) in makers.iter().enumerate() {
        let tried = maker
            .open(&movie.video.setup, shape, Use::File)
            .and_then(|mut decoder| {
                let first = pictures.first().map_or(0, |picture| picture.ms);
                let mut given = false;
                for picture in pictures.iter().take(MOST_HELD) {
                    decoder.push(picture.coded, picture.ms)?;
                    if decoder.take(first, &mut |_| ())? {
                        given = true;
                        break;
                    }
                }
                if !given {
                    decoder.end()?;
                    given = decoder.take(first, &mut |_| ())?;
                }
                decoder.reset()?;
                if given {
                    Ok(decoder)
                } else {
                    Err(Refused {
                        what: "a first picture",
                        code: 0,
                    })
                }
            });
        match tried {
            Ok(decoder) => return Ok((decoder, *maker, &makers[at + 1..])),
            Err(refused) => last = refused,
        }
    }
    Err(last)
}
