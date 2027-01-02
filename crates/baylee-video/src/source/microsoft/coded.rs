//! Pictures of the codecs messages have: the file's pieces go to the decoders
//! that received videos go to.

use std::collections::{BTreeMap, VecDeque};

use windows::{
    Win32::Media::MediaFoundation::{IMFMediaType, MF_MT_MPEG_SEQUENCE_HEADER},
    core::{Error, Result},
};

use super::{
    Pictures,
    film::{Film, Origin, Track},
};
use crate::{
    Codec, Setup,
    decode::{Decoder, MOST_HELD, Maker, Use},
    microsoft::{STEPS, lines::Locked},
    stream::{SEQUENCE, Told, obu},
    view::Surface,
};

/// Pictures that are read before the first of them is shown. A codec lets at
/// most sixteen come before one that is shown earlier.
const AHEAD: usize = 18;
/// The largest headers a file may bring.
const MOST_HEADER: u32 = 4096;

pub(super) struct Coded {
    film: Film,
    /// When the first pictures are due, where the system does not say it, and
    /// how many of them were read.
    early: Vec<i64>,
    passed: usize,
    setup: Setup,
    decoder: Box<dyn Decoder>,
    /// Read and not with the decoder yet, in the order of the file.
    ahead: VecDeque<(u32, Vec<u8>)>,
    /// What was read and not shown yet: when by the decoder's clock, whose
    /// times are all different, and when by the file's.
    due: BTreeMap<u32, i64>,
    /// How many are with the decoder.
    inside: usize,
    /// The picture that reading began with. What is shown before it needs
    /// some that were not read.
    begin: Option<u32>,
    /// The file has no more.
    read: bool,
    /// The decoder knows that.
    ended: bool,
}

impl Coded {
    pub(super) fn open(from: &Origin, codec: Codec, maker: Maker) -> Result<Self> {
        let film = Film::open(from, Track::Pictures, &[])?;
        // The headers stand before the first picture, or only in the file's
        // own record.
        let piece = film.next()?.ok_or_else(Error::empty)?;
        let first = Locked::new(&piece.sample, 0)?.bytes().to_vec();
        let setup = Setup::find(codec, last_headers(codec, &first));
        let setup = setup.or_else(|_| {
            let all = [headers(&film.own()?), first].concat();
            Setup::find(codec, &all).map_err(|_| Error::empty())
        })?;
        let shape = setup.shape().map_err(|_| Error::empty())?;
        let decoder = maker.open(&setup, shape, Use::File);
        let mut coded = Self {
            film,
            early: from.early.clone(),
            passed: 0,
            setup,
            decoder: decoder.map_err(|_| Error::empty())?,
            ahead: VecDeque::new(),
            due: BTreeMap::new(),
            inside: 0,
            begin: None,
            read: false,
            ended: false,
        };
        coded.keep(piece.at, &Locked::new(&piece.sample, 0)?)?;
        Ok(coded)
    }

    fn keep(&mut self, at: i64, piece: &Locked) -> Result<()> {
        let coded = last_headers(self.setup.codec(), piece.bytes());
        let picture = self.setup.picture(coded);
        let (picture, _) = picture.map_err(|_| Error::empty())?;
        let at = match self.early.get(self.passed) {
            Some(early) if at <= 0 => *early,
            _ => at,
        };
        self.passed += 1;
        // The decoder's clock begins with the first of them all.
        let begin = self.early.iter().min().map_or(0, |early| (*early).min(0));
        let told = (at - self.film.later() - begin).max(0);
        let mut ms = u32::try_from(told / STEPS).map_err(|_| Error::empty())?;
        // Of a thousand in a second none may take another one's place.
        while self.due.contains_key(&ms) {
            ms += 1;
        }
        if ms >= *self.begin.get_or_insert(ms) {
            self.due.insert(ms, at);
        }
        self.ahead.push_back((ms, picture));
        Ok(())
    }

    /// Reads on until the next picture to be shown is certainly among those
    /// that were read.
    fn fill(&mut self) -> Result<()> {
        while !self.read && self.ahead.len() < AHEAD {
            match self.film.next()? {
                Some(piece) => self.keep(piece.at, &Locked::new(&piece.sample, 0)?)?,
                None => self.read = true,
            }
        }
        Ok(())
    }

    /// Gives the decoder its next picture, or says that there is none.
    fn push(&mut self) -> Result<bool> {
        let Some((ms, picture)) = self.ahead.pop_front() else {
            return Ok(false);
        };
        if self.due.contains_key(&ms) {
            self.inside += 1;
        }
        let pushed = self.decoder.push(&picture, ms);
        pushed.map_err(|_| Error::empty())?;
        self.fill()?;
        Ok(true)
    }
}

impl Pictures for Coded {
    fn told(&self) -> Option<Told> {
        self.setup.told()
    }

    fn seek(&mut self, at: i64) -> Result<()> {
        self.film.seek(at)?;
        self.decoder.reset().map_err(|_| Error::empty())?;
        self.ahead.clear();
        self.due.clear();
        (self.passed, self.inside, self.begin) = (0, 0, None);
        (self.read, self.ended) = (false, false);
        Ok(())
    }

    fn next(
        &mut self,
        wanted: &mut dyn FnMut(i64) -> bool,
        look: &mut dyn FnMut(&Surface<'_>),
    ) -> Result<Option<i64>> {
        self.fill()?;
        let Some((&ms, &at)) = self.due.first_key_value() else {
            return Ok(None);
        };
        let wanted = wanted(at);
        let mut look = |surface: &Surface<'_>| {
            if wanted {
                look(surface);
            }
        };
        while self.inside < self.decoder.ahead() && self.push()? {}
        loop {
            let taken = self.decoder.take(ms, &mut look);
            if taken.map_err(|_| Error::empty())? {
                break;
            }
            if self.inside > MOST_HELD {
                return Err(Error::empty());
            }
            if !self.push()? {
                if self.ended {
                    return Err(Error::empty());
                }
                self.decoder.end().map_err(|_| Error::empty())?;
                self.ended = true;
            }
        }
        self.due.remove(&ms);
        self.inside -= 1;
        Ok(Some(at))
    }
}

/// A piece of AV1 from its last headers on, if it has any. Matroska puts those
/// of its own record before the first picture, which may bring others.
fn last_headers(codec: Codec, piece: &[u8]) -> &[u8] {
    let (mut rest, mut last) = (piece, piece);
    if codec != Codec::Av1 {
        return piece;
    }
    loop {
        let here = rest;
        match obu(&mut rest) {
            Ok(Some((SEQUENCE, _))) => last = here,
            Ok(Some(_)) => {}
            _ => return last,
        }
    }
}

/// What the file keeps apart from the pictures.
fn headers(own: &IMFMediaType) -> Vec<u8> {
    // SAFETY: a question to a live object, and then a place as long as the
    // answer.
    unsafe {
        let len = own.GetBlobSize(&MF_MT_MPEG_SEQUENCE_HEADER).unwrap_or(0);
        let mut headers = vec![0; len.min(MOST_HEADER) as usize];
        let told = own.GetBlob(&MF_MT_MPEG_SEQUENCE_HEADER, &mut headers, None);
        if told.is_ok() { headers } else { Vec::new() }
    }
}
