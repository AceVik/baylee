//! The file as it would go out now, made while its words are written or the
//! recording is heard once more, so that "send" has nothing left to wait for.
use super::{
    Account, Files, Page, Sealed, Transfer,
    pictures::Cut,
    worker::{Done, Flight, Work},
};
use std::{path::PathBuf, sync::Arc, time::Duration};
use web_time::Instant;

/// How long a picture stands as it is before it is made. Turning it twice is
/// not two pictures.
const SETTLED: Duration = Duration::from_millis(400);
/// The same for a video, which takes longer and is looked at first.
const FILMED: Duration = Duration::from_millis(1200);

/// What would go out.
#[derive(Clone)]
pub(super) enum What {
    Picture(Arc<Vec<u8>>, Cut),
    Voice(Arc<Vec<i16>>),
    /// A part of a video.
    Video(Arc<PathBuf>, (u32, u32)),
}

impl What {
    /// The chosen file or the recording of this page.
    pub fn of(page: &Page) -> Option<Self> {
        if let Some(samples) = &page.samples {
            return Some(Self::Voice(samples.clone()));
        }
        if let Some(clip) = &page.clip {
            return Some(Self::Video(clip.path.clone(), clip.part()?));
        }
        let file = page.file.clone()?;
        Some(Self::Picture(file, page.edit.cut()))
    }

    fn is(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Picture(file, cut), Self::Picture(other, as_well)) => {
                Arc::ptr_eq(file, other) && cut == as_well
            }
            (Self::Voice(samples), Self::Voice(other)) => Arc::ptr_eq(samples, other),
            (Self::Video(file, part), Self::Video(other, as_well)) => {
                Arc::ptr_eq(file, other) && part == as_well
            }
            _ => false,
        }
    }

    pub fn work(self) -> Work {
        match self {
            Self::Picture(file, cut) => Work::Seal(file, cut),
            Self::Voice(samples) => Work::Voice(samples),
            Self::Video(file, part) => Work::Film(file, part),
        }
    }
}

/// One file made before it was asked for.
pub(super) struct Ahead {
    what: What,
    since: Instant,
    state: State,
}

enum State {
    Standing,
    Making(Flight),
    Made(Arc<Sealed>),
    /// "Send" tries again and says what is wrong.
    Failed,
}

/// What "send" finds.
pub(super) enum Found {
    Made(Arc<Sealed>),
    Making(Flight),
}

impl Ahead {
    fn new(what: What, now: Instant) -> Self {
        Self {
            what,
            since: now,
            state: State::Standing,
        }
    }

    pub fn works(&self) -> bool {
        matches!(self.state, State::Making(_))
    }

    /// The file, if it is the one that is asked for.
    pub fn take(self, what: &What) -> Option<Found> {
        if !self.what.is(what) {
            return None;
        }
        match self.state {
            State::Made(file) => Some(Found::Made(file)),
            State::Making(flight) => Some(Found::Making(flight)),
            State::Standing | State::Failed => None,
        }
    }

    /// One look at it: `start` begins with it once it has stood long enough,
    /// and what was begun is taken in.
    fn step(&mut self, now: Instant, start: impl FnOnce(Work) -> Option<Flight>) {
        let settled = match self.what {
            What::Video(..) => FILMED,
            _ => SETTLED,
        };
        match &self.state {
            State::Standing if now.duration_since(self.since) >= settled => {
                if let Some(flight) = start(self.what.clone().work()) {
                    self.state = State::Making(flight);
                }
            }
            State::Making(flight) => match flight.poll() {
                Some(Ok(Done::Sealed(file))) => self.state = State::Made(file),
                Some(_) => self.state = State::Failed,
                None => (),
            },
            _ => (),
        }
    }
}

/// What is looked at or heard before it is sent.
fn wanted(page: &Page) -> Option<What> {
    let reviewing = page.target.is_some() && !page.crop && page.transfer == Transfer::Prepared;
    reviewing.then(|| What::of(page)).flatten()
}

impl Files {
    pub(super) fn look_ahead(&mut self, account: &Account) {
        let Some(what) = wanted(&self.page) else {
            // A file on its way out has taken its flight along.
            self.page.ahead = None;
            return;
        };
        let now = Instant::now();
        let free = self.busy() < super::WORKERS;
        let ahead = self.page.ahead.take().filter(|ahead| ahead.what.is(&what));
        let ahead = self
            .page
            .ahead
            .insert(ahead.unwrap_or_else(|| Ahead::new(what, now)));
        ahead.step(now, |work| {
            free.then(|| Flight::start(account, work)).flatten()
        });
    }
}

#[cfg(test)]
mod tests {
    use super::super::edit::{Change, Edit};
    use super::*;

    fn page() -> Page {
        let dims = (400, 300);
        Page {
            target: baylee_client_core::social::ConvId::dm("0001", "0002"),
            file: Some(Arc::new(vec![1, 2, 3])),
            dims,
            edit: Edit::all(dims),
            transfer: Transfer::Prepared,
            ..Page::default()
        }
    }

    #[test]
    fn only_a_picture_under_review_is_made_ahead() {
        assert!(wanted(&page()).is_some());
        for change in [
            (|page| page.target = None) as fn(&mut Page),
            |page| page.file = None,
            |page| page.crop = true,
            |page| page.transfer = Transfer::Sealing(0),
        ] {
            let mut page = page();
            change(&mut page);
            assert!(wanted(&page).is_none());
        }
    }

    #[test]
    fn it_starts_once_the_picture_stands_and_a_turn_makes_it_another() {
        let mut page = page();
        let what = wanted(&page).unwrap();
        let now = Instant::now();
        let mut ahead = Ahead::new(what.clone(), now);
        ahead.step(now + SETTLED / 2, |_| panic!("too early"));
        let mut asked = false;
        ahead.step(now + SETTLED, |work| {
            asked = matches!(work, Work::Seal(..));
            None
        });
        // No worker was free, so it is asked again the next time.
        assert!(asked && !ahead.works());

        page.edit.change(page.dims, Change::Turn);
        assert!(!wanted(&page).unwrap().is(&what));
        // The same bytes chosen once more are another choice.
        page = self::page();
        assert!(!wanted(&page).unwrap().is(&what));
    }
}
