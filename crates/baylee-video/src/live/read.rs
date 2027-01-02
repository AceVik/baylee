//! The other side's pictures, read as they come.
//!
//! This runs in the helper process: whatever is in them, it never reaches the
//! client's. Each one says which one it needs (see [`super::mark`]), so a
//! picture that would be shown broken is not even decoded. One that stands for
//! itself may bring another size or coding, and gets another decoder then.
#![forbid(unsafe_code)]

use super::mark::{Had, Mark, Verdict};
use crate::{
    Codec, Setup,
    decode::{Decoder, Maker, Use},
    encode::Refused,
    file::{LEAST_SIDE, MOST_SIDE},
    view::Surface,
};

/// So many pictures lie between two decoders that are opened. A call changes
/// its size every few seconds at most; somebody who does it all the time keeps
/// the machine busy with nothing else.
const APART: u32 = 8;

/// What became of a picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Fate {
    /// It was read.
    Read = 0,
    /// It needs one that is missing.
    Broken = 1,
    /// It came after a later one, or twice.
    Late = 2,
    /// Nobody here can read it.
    Unread = 3,
}

impl Fate {
    pub(crate) fn of(number: u8) -> Option<Self> {
        [Self::Read, Self::Broken, Self::Late, Self::Unread]
            .into_iter()
            .find(|fate| *fate as u8 == number)
    }
}

struct Open {
    setup: Setup,
    decoder: Box<dyn Decoder>,
    /// Which of the makers it is.
    maker: usize,
}

/// Reads them one by one.
pub(crate) struct Live {
    makers: &'static [Maker],
    open: Option<Open>,
    had: Had,
    /// Pictures since a decoder was opened.
    since: u32,
    /// Late ones in a row.
    late: u32,
}

impl Live {
    pub(crate) fn new(makers: &'static [Maker]) -> Self {
        Self {
            makers,
            open: None,
            had: Had::new(true),
            since: APART,
            late: 0,
        }
    }

    /// The last picture that was read, for the sender.
    pub(crate) fn seen(&self) -> u16 {
        self.had.last()
    }

    /// Takes the next one and shows it to `look` if it can be read. `name`
    /// tells it apart from the others.
    pub(crate) fn take(
        &mut self,
        codec: Codec,
        mut coded: &[u8],
        name: u32,
        look: &mut dyn FnMut(&Surface<'_>),
    ) -> Fate {
        self.since = self.since.saturating_add(1);
        let Some(mark) = Mark::read(codec, &mut coded) else {
            return Fate::Unread;
        };
        let (mut verdict, mut number) = self.had.judge(mark);
        // The line keeps the order. So these are not late: the other side
        // has begun to count anew, with another camera for instance.
        self.late = if verdict == Verdict::Late {
            self.late + 1
        } else {
            0
        };
        if verdict == Verdict::Late && (mark.back == 0 || self.late >= APART) {
            self.late = 0;
            self.had = Had::new(self.mends());
            (verdict, number) = self.had.judge(mark);
        }
        match verdict {
            Verdict::Good => {}
            Verdict::Broken => return Fate::Broken,
            Verdict::Late => return Fate::Late,
        }
        let read = if mark.back == 0 {
            self.begin(codec, coded, name, look)
        } else {
            self.follow(codec, coded, name, look).map(|()| false)
        };
        match read {
            Ok(true) => {
                self.had = Had::new(self.mends());
                (_, number) = self.had.judge(mark);
            }
            Ok(false) => {}
            Err(_) => {
                // What is left of it in there is not to be relied on.
                self.open = None;
                self.had.forget();
                return Fate::Unread;
            }
        }
        self.had.read(number, mark);
        Fate::Read
    }

    /// Whether the decoder there is can go on from one before the last.
    fn mends(&self) -> bool {
        let open = self.open.as_ref();
        open.is_none_or(|open| self.makers[open.maker].mends(open.setup.codec()))
    }

    fn follow(
        &mut self,
        codec: Codec,
        coded: &[u8],
        name: u32,
        look: &mut dyn FnMut(&Surface<'_>),
    ) -> Result<(), Refused> {
        let open = self
            .open
            .as_mut()
            .filter(|open| open.setup.codec() == codec);
        read(open.ok_or(MISSING)?, coded, name, look)
    }

    /// One that stands for itself: the decoder there is, if it is one for it,
    /// and otherwise the first that can read it. Whether that is another one.
    fn begin(
        &mut self,
        codec: Codec,
        coded: &[u8],
        name: u32,
        look: &mut dyn FnMut(&Surface<'_>),
    ) -> Result<bool, Refused> {
        let setup = Setup::find(codec, coded).map_err(|_| MISSING)?;
        let shape = setup.shape().map_err(|_| MISSING)?;
        let fits = |side: u32| (LEAST_SIDE..=MOST_SIDE).contains(&side) && side % 2 == 0;
        if !fits(shape.size.0) || !fits(shape.size.1) {
            return Err(MISSING);
        }
        let mut first = 0;
        if let Some(open) = &mut self.open
            && open.setup.codec() == codec
        {
            first = open.maker;
            if open.setup == setup {
                if read(open, coded, name, look).is_ok() {
                    return Ok(false);
                }
                // It did not survive something. The next one may.
                first += 1;
            } else if self.since >= APART && open.decoder.turn(&setup, shape).unwrap_or(false) {
                open.setup = setup.clone();
                if read(open, coded, name, look).is_ok() {
                    self.since = 0;
                    return Ok(false);
                }
            }
        }
        self.open = None;
        if self.since < APART {
            return Err(MISSING);
        }
        self.since = 0;
        let mut last = MISSING;
        // The last one that worked, then those after it, then all others.
        for at in (first..self.makers.len()).chain(0..first) {
            let tried = self.makers[at].open(&setup, shape, Use::Live);
            let tried = tried.and_then(|decoder| {
                let mut open = Open {
                    setup: setup.clone(),
                    decoder,
                    maker: at,
                };
                read(&mut open, coded, name, look).map(|()| open)
            });
            match tried {
                Ok(open) => {
                    self.open = Some(open);
                    return Ok(true);
                }
                Err(refused) => last = refused,
            }
        }
        Err(last)
    }
}

const MISSING: Refused = Refused {
    what: "a picture that can be read",
    code: 0,
};

/// Puts one in, and has it at once.
fn read(
    open: &mut Open,
    coded: &[u8],
    name: u32,
    look: &mut dyn FnMut(&Surface<'_>),
) -> Result<(), Refused> {
    // Nothing goes in that our own encoders would not have made.
    let (kept, _) = open.setup.picture(coded).map_err(|_| MISSING)?;
    open.decoder.push(&kept, name)?;
    if open.decoder.take(name, look)? {
        Ok(())
    } else {
        Err(MISSING)
    }
}
