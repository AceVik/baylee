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
mod wall;

use crate::page::{NotOpen, Over, Page};
use crate::{Hosted, Hosting, Lan, LanTable, Press, Screen};
use baylee_party_firewall::Firewall;
use baylee_party_wire::Versions;
use baylee_party_wire::host::Reach;
use helm::Helm;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;
use tokio::sync::mpsc;
use tracing::dispatcher::{self, Dispatch};

pub(crate) use seat::{SeatCall, SeatLine};

pub(crate) const HERE: bool = true;
pub(crate) use baylee_party_firewall::ASKS;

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
    rehearse_behind(party, orders, news, told, None)
}

#[cfg(any(test, feature = "test-support"))]
fn rehearse_behind<P: Pipe>(
    party: Hosted,
    orders: P,
    news: P,
    told: std::sync::mpsc::Sender<std::net::SocketAddr>,
    firewall: Option<Firewall>,
) -> (Page, Option<Line>) {
    let mut pipes = Some((orders, news));
    begin(Page::Opening, |desk| {
        host::host(desk, party, firewall, async move |begin| {
            let (orders, news) = pipes.take().ok_or(NotOpen::Program)?;
            let begin = baylee_party_wire::host::Begin {
                reach: Reach::Computer,
                port: 0,
                ..begin.clone()
            };
            let opened = Helm::over(&begin, orders, news, None).await?;
            let _ = told.send(opened.1);
            Ok(opened)
        })
    })
}

/// Whether our rule is in this system's firewall, after taking it away if that is `forget`.
/// `None` where a party needs none.
pub(crate) fn rule(forget: bool) -> Option<JoinHandle<bool>> {
    rule_of(Firewall::of(helm::program().ok()?), forget)
}

pub(crate) fn rule_of(firewall: Firewall, forget: bool) -> Option<JoinHandle<bool>> {
    if !firewall.asks() {
        return None;
    }
    let look = move || {
        if forget {
            // Whether it is gone is looked at, not believed.
            let _ = firewall.forget();
        }
        firewall.allowed()
    };
    let thread = std::thread::Builder::new().name("lan-rule".into());
    thread.spawn(look).ok()
}

pub(crate) fn host(party: Hosted) -> (Page, Option<Line>) {
    let hosting = Lan::hosting() == Hosting::Yes;
    // `None` where there is nothing to ask and to look at. A driven client's guests are on
    // this computer, where no firewall stands. Without its program there is no party either,
    // and that is what the page says then.
    let guarded = hosting && helm::REACH == Reach::Network;
    let program = helm::program().ok().filter(|_| guarded);
    let firewall = program.map(Firewall::of).filter(Firewall::asks);
    begin(Page::Opening, move |desk| {
        host::host(desk, party, firewall, async move |begin| {
            if hosting {
                Helm::start(begin).await
            } else {
                Err(NotOpen::System)
            }
        })
    })
}
