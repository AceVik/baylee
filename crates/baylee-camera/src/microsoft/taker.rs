//! What the system's threads call, and how they tell ours.
#![allow(
    clippy::inline_always,
    clippy::ref_as_ptr,
    reason = "what `implement` writes"
)]

use std::{
    convert::Infallible,
    sync::mpsc::{Receiver, Sender, channel},
};

use windows::{
    Win32::Media::MediaFoundation::{
        IMFMediaEvent, IMFSample, IMFSourceReaderCallback, IMFSourceReaderCallback_Impl,
    },
    core::{HRESULT, Ref, Result, implement},
};

/// What the system's threads have to say to ours.
pub(super) enum Word {
    Woken,
    /// From which start, how it went, what there is to know, and the picture.
    Came(u32, HRESULT, u32, Option<Handed>),
    Flushed(u32),
}

/// A picture on its way from one of the system's threads to ours.
pub(super) struct Handed(pub(super) IMFSample);

// SAFETY: both threads are in COM's apartment for many threads, where a
// pointer to an object is the same everywhere, and only the one that has this
// uses it.
unsafe impl Send for Handed {}

/// What the reader calls, from whichever thread it likes.
#[implement(IMFSourceReaderCallback)]
struct Taker {
    start: u32,
    say: Sender<Word>,
    /// Gone when the reader let go of this.
    _here: Sender<Infallible>,
}

/// One that says all it hears with this number. The other thing it gives ends
/// when the system let go of it for good.
pub(super) fn taker(
    start: u32,
    say: &Sender<Word>,
) -> (IMFSourceReaderCallback, Receiver<Infallible>) {
    let (still, here) = channel();
    let taker = Taker {
        start,
        say: say.clone(),
        _here: still,
    };
    (taker.into(), here)
}

impl IMFSourceReaderCallback_Impl for Taker_Impl {
    fn OnReadSample(
        &self,
        code: HRESULT,
        _: u32,
        flags: u32,
        _: i64,
        sample: Ref<'_, IMFSample>,
    ) -> Result<()> {
        let sample = sample.cloned().map(Handed);
        // Nobody listens any more once the camera is closed.
        let _ = self.say.send(Word::Came(self.start, code, flags, sample));
        Ok(())
    }

    fn OnFlush(&self, _: u32) -> Result<()> {
        let _ = self.say.send(Word::Flushed(self.start));
        Ok(())
    }

    fn OnEvent(&self, _: u32, _: Ref<'_, IMFMediaEvent>) -> Result<()> {
        // What goes wrong is also said with the next picture.
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::RecvTimeoutError;
    use std::time::Duration;

    #[test]
    fn what_it_hears_is_said_and_its_end_is_noticed() {
        let (say, words) = channel();
        let (taker, here) = taker(7, &say);
        // SAFETY: as the system calls it, without a picture.
        unsafe {
            taker.OnReadSample(HRESULT(0), 0, 256, 0, None).unwrap();
            taker.OnFlush(0).unwrap();
        }
        let first = words.try_recv();
        assert!(matches!(first, Ok(Word::Came(7, HRESULT(0), 256, None))));
        assert!(matches!(words.try_recv(), Ok(Word::Flushed(7))));
        let end = || here.recv_timeout(Duration::ZERO);
        assert_eq!(end(), Err(RecvTimeoutError::Timeout));
        drop(taker);
        assert_eq!(end(), Err(RecvTimeoutError::Disconnected));
    }
}
