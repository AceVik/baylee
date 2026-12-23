//! The thread behind a party's page. Everything that waits happens here: the
//! network, the party's program, Windows' question. The page's side only takes what
//! is ready.

mod guest;
mod helm;
mod host;
mod inside;
mod seat;
#[cfg(test)]
mod tests;

use crate::page::{NotOpen, Over, Page};
use crate::{Hosted, LanTable, Press, Screen};
use baylee_party_wire::Versions;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;
use tokio::sync::mpsc;
use tracing::dispatcher::{self, Dispatch};

pub(crate) use seat::{SeatCall, SeatLine};

pub(crate) const HERE: bool = true;

/// How many presses may wait. Nobody presses that much while a host is called.
const PRESSES: usize = 64;

fn versions() -> Versions {
    Versions::new(baylee_build::VERSION, baylee_view::VIEW_VERSION)
}

/// The page's end.
#[derive(Debug)]
pub(crate) struct Line {
    screen: Arc<Mutex<Screen>>,
    presses: mpsc::Sender<Press>,
    /// `None` once its end has been told.
    thread: Option<JoinHandle<()>>,
}

impl Line {
    /// What changed since the last call.
    pub fn news(&mut self) -> Option<Screen> {
        // First whether it has ended, then what it left: the other way round its last
        // page could be missed.
        let ended = self.thread.as_ref().is_some_and(JoinHandle::is_finished);
        let mut news = std::mem::take(&mut *lock(&self.screen));
        if ended && let Some(thread) = self.thread.take() {
            // It ends with a last page. Without one it broke.
            if thread.join().is_err() {
                news.page = Some(Page::Over(Over::Program));
            }
        }
        (news.page.is_some() || news.table.is_some()).then_some(news)
    }

    pub fn press(&self, press: Press) {
        let _ = self.presses.try_send(press);
    }
}

/// The worker's end.
pub(super) struct Desk {
    screen: Arc<Mutex<Screen>>,
    presses: mpsc::Receiver<Press>,
}

/// The player dropped the party.
#[derive(Debug)]
pub(super) struct Left;

impl Desk {
    fn show(&self, page: Page) {
        lock(&self.screen).page = Some(page);
    }

    fn begins(&self, table: LanTable) {
        lock(&self.screen).table = Some(table);
    }

    async fn press(&mut self) -> Result<Press, Left> {
        self.presses.recv().await.ok_or(Left)
    }

    /// Waits for this and for nothing the player presses, but for their leaving.
    async fn during<T>(&mut self, work: impl Future<Output = T>) -> Result<T, Left> {
        let mut work = std::pin::pin!(work);
        loop {
            tokio::select! {
                done = &mut work => return Ok(done),
                press = self.press() => { press?; }
            }
        }
    }

    /// Waits until the player presses it.
    async fn until(&mut self, wanted: fn(&Press) -> bool) -> Result<(), Left> {
        while !wanted(&self.press().await?) {}
        Ok(())
    }
}

fn lock(screen: &Mutex<Screen>) -> MutexGuard<'_, Screen> {
    screen.lock().unwrap_or_else(PoisonError::into_inner)
}

fn begin<W>(first: Page, work: impl FnOnce(Desk) -> W + Send + 'static) -> (Page, Option<Line>)
where
    W: Future<Output = Result<(), Left>>,
{
    let screen = Arc::<Mutex<Screen>>::default();
    let (presses, heard) = mpsc::channel(PRESSES);
    let desk = Desk {
        screen: screen.clone(),
        presses: heard,
    };
    let thread = std::thread::Builder::new()
        .name("lan-party".into())
        .spawn(move || {
            // The socket library writes whole frames to the log, and they are what this
            // player alone may see.
            let _quiet = dispatcher::set_default(&Dispatch::none());
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .expect("the system gives no more");
            // Whether they left or it ended: nobody looks at it afterwards.
            let _ = runtime.block_on(work(desk));
            // The code being proved is a blocking second that nobody waits for.
            runtime.shutdown_background();
        });
    match thread {
        Ok(thread) => {
            let line = Line {
                screen,
                presses,
                thread: Some(thread),
            };
            (first, Some(line))
        }
        Err(_) => (Page::NotOpen(NotOpen::Program), None),
    }
}

pub(crate) fn knock(address: String) -> (Page, Option<Line>) {
    begin(Page::Knocking, |desk| guest::knock(desk, address))
}

#[cfg(any(test, feature = "test-support"))]
pub trait Pipe: tokio::io::AsyncRead + tokio::io::AsyncWrite + Send + Unpin + 'static {}
#[cfg(any(test, feature = "test-support"))]
impl<P: tokio::io::AsyncRead + tokio::io::AsyncWrite + Send + Unpin + 'static> Pipe for P {}

#[cfg(any(test, feature = "test-support"))]
pub(crate) fn rehearse<P: Pipe>(
    party: Hosted,
    orders: P,
    news: P,
    told: std::sync::mpsc::Sender<std::net::SocketAddr>,
) -> (Page, Option<Line>) {
    begin(Page::Opening, |desk| async move {
        let begin = baylee_party_wire::host::Begin {
            reach: baylee_party_wire::host::Reach::Computer,
            port: 0,
            ..helm::begin(&party.party, &party.host)
        };
        match helm::Helm::over(&begin, orders, news, None).await {
            Ok((helm, address, me)) => {
                let _ = told.send(address);
                let host = inside::Host::new(helm, party.records);
                inside::stay(desk, address, me, Some(host)).await
            }
            Err(why) => {
                desk.show(Page::NotOpen(why));
                Ok(())
            }
        }
    })
}

pub(crate) fn host(party: Hosted) -> (Page, Option<Line>) {
    begin(Page::Opening, |desk| host::host(desk, party))
}
