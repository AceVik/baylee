//! Work beside the frames: something worked out while the client goes on
//! drawing, on a thread where there is one and in slices between the frames
//! where there is none.

use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};
use std::time::Duration;

use bevy::platform::cell::SyncCell;
use bevy::platform::time::Instant;
use bevy::tasks::futures_lite::future::{poll_once, yield_now};

/// How much of a frame a slice may take on the one thread of a page.
const SLICE: Duration = Duration::from_millis(2);

/// How long a thread works on before it looks whether anybody still waits:
/// work that was dropped ends where it next breathes.
const STRETCH: Duration = Duration::from_millis(50);

/// A result that is on its way. Ask it once a frame ([`Self::arrived`]);
/// dropping it stops the work.
pub struct Beside<T>(SyncCell<Pin<Box<dyn Future<Output = T> + Send>>>);

impl<T: Send + 'static> Beside<T> {
    /// Starts `work`, which calls [`Breath::take`] often enough that a slice
    /// between two calls is not felt.
    #[must_use]
    pub fn start<F>(work: impl FnOnce(Breath) -> F) -> Self
    where
        F: Future<Output = T> + Send + 'static,
    {
        Self::run(work(Breath::new()))
    }

    // PLATFORM(browser): the other half of the one below.
    #[cfg(not(target_arch = "wasm32"))]
    fn run(work: impl Future<Output = T> + Send + 'static) -> Self {
        // An app's TaskPoolPlugin has made the pool already. A system run
        // alone in a test may need to initialise it here.
        let pool = bevy::tasks::AsyncComputeTaskPool::get_or_init(bevy::tasks::TaskPool::new);
        Self(SyncCell::new(Box::pin(pool.spawn(work))))
    }

    // PLATFORM(browser): one thread, and bevy's pool there would run the work
    // to its end between two frames. So each frame runs one slice of it.
    #[cfg(target_arch = "wasm32")]
    fn run(work: impl Future<Output = T> + Send + 'static) -> Self {
        Self(SyncCell::new(Box::pin(work)))
    }

    /// The result, once, when it is there.
    pub fn arrived(&mut self) -> Option<T> {
        bevy::tasks::block_on(poll_once(self.0.get()))
    }
}

/// Where the work lets the client draw.
pub struct Breath {
    since: Instant,
    slice: Duration,
}

impl Breath {
    fn new() -> Self {
        Self {
            since: Instant::now(),
            // PLATFORM(browser): only there does the work stand in the frames' way.
            slice: if cfg!(target_arch = "wasm32") {
                SLICE
            } else {
                STRETCH
            },
        }
    }

    /// Goes on in the next frame when this one's slice is used up.
    pub async fn take(&mut self) {
        if self.since.elapsed() >= self.slice {
            yield_now().await;
            self.since = Instant::now();
        }
    }
}

/// Comes back after `time`, when the browser has had its turn: with no time
/// at all, once a frame that was due is drawn.
// PLATFORM(browser): a thread sleeps.
#[cfg(target_arch = "wasm32")]
pub async fn after(time: Duration) {
    let time = i32::try_from(time.as_millis()).unwrap_or(i32::MAX);
    let passed = web_sys::js_sys::Promise::new(&mut |done, _| {
        if let Some(window) = web_sys::window() {
            let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(&done, time);
        }
    });
    let _ = wasm_bindgen_futures::JsFuture::from(passed).await;
}

/// Runs `work` to its end beside the frames, on a thread called `name` where
/// there are threads: it may wait there, for the network or a disk. In a page
/// it may only `await`. `false` when nothing takes it up.
// PLATFORM(browser): one thread, and the browser runs the work between frames.
pub fn run<F: Future<Output = ()> + 'static>(
    name: &str,
    work: impl FnOnce() -> F + Send + 'static,
) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        let _ = name;
        wasm_bindgen_futures::spawn_local(work());
        true
    }
    #[cfg(not(target_arch = "wasm32"))]
    std::thread::Builder::new()
        .name(name.to_owned())
        .spawn(move || bevy::tasks::block_on(work()))
        .is_ok()
}

/// One word from whoever works something out to whoever awaits it.
pub fn word<T>() -> (Tell<T>, Word<T>) {
    let held = Arc::new(Mutex::new(Held {
        said: None,
        over: false,
        waker: None,
    }));
    (Tell(Arc::clone(&held)), Word(held))
}

struct Held<T> {
    said: Option<T>,
    over: bool,
    waker: Option<Waker>,
}

/// The end that says it. Dropping it says that nothing comes.
pub struct Tell<T>(Arc<Mutex<Held<T>>>);

impl<T> Tell<T> {
    /// Says it.
    pub fn say(self, word: T) {
        if let Ok(mut held) = self.0.lock() {
            held.said = Some(word);
        }
    }
}

impl<T> Drop for Tell<T> {
    fn drop(&mut self) {
        let waker = self.0.lock().ok().and_then(|mut held| {
            held.over = true;
            held.waker.take()
        });
        if let Some(waker) = waker {
            waker.wake();
        }
    }
}

/// The end that awaits it: `None` when nobody is left to say it.
pub struct Word<T>(Arc<Mutex<Held<T>>>);

impl<T> Future for Word<T> {
    type Output = Option<T>;

    fn poll(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Option<T>> {
        let Ok(mut held) = self.0.lock() else {
            return Poll::Ready(None);
        };
        if held.over {
            return Poll::Ready(held.said.take());
        }
        held.waker = Some(context.waker().clone());
        Poll::Pending
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_word_arrives_once_and_its_absence_too() {
        let (tell, word) = word();
        let said = std::thread::spawn(move || tell.say(7));
        assert_eq!(bevy::tasks::block_on(word), Some(7));
        said.join().expect("the thread that says it ends");
        let (tell, word) = super::word::<u8>();
        drop(tell);
        assert_eq!(bevy::tasks::block_on(word), None);
    }

    #[test]
    fn a_result_arrives_once_it_is_worked_out() {
        let mut beside = Beside::start(|mut breath| async move {
            let mut sum = 0;
            for i in 0..100 {
                sum += i;
                breath.take().await;
            }
            sum
        });
        let sum = std::iter::repeat_with(|| {
            std::thread::sleep(Duration::from_millis(1));
            beside.arrived()
        })
        .take(5_000)
        .flatten()
        .next();
        assert_eq!(sum, Some(4950));
    }

    /// Without a thread the work stops where its slice ends, and the next
    /// question carries it on from there.
    #[test]
    fn a_slice_ends_where_the_work_breathes() {
        let steps = std::sync::Arc::new(std::sync::atomic::AtomicU8::new(0));
        let count = std::sync::Arc::clone(&steps);
        let work = async move {
            let mut breath = Breath::new();
            breath.slice = Duration::ZERO;
            for _ in 0..3 {
                count.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                breath.take().await;
            }
        };
        let mut beside = Beside(SyncCell::new(Box::pin(work)));
        for frame in 1..=3 {
            assert!(beside.arrived().is_none());
            assert_eq!(steps.load(std::sync::atomic::Ordering::Relaxed), frame);
        }
        assert!(beside.arrived().is_some());
    }
}
