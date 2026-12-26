//! The page's own thread: it holds the administrator's session at the
//! gateway and asks it for what the page shows, so neither a slow answer nor
//! a slow gateway holds a frame or the account's other work.
//!
//! The session lives as long as somebody can still ask for something: the
//! page while it stands, and the table followed unseen, whose every dial needs
//! a ticket of its own. When both are gone the queue closes and the thread
//! ends the session at the gateway.

use super::super::central;
use baylee_account::wire::GatewayAct;
use baylee_account::{Administration, Error, Following, ListedGateway, Reading, Turned};
use baylee_client_core::i18n::Phrase;
use baylee_client_core::manage::{Live, Metrics, Overview};
use baylee_client_core::wsticket::TicketAnswer;
use std::sync::{Mutex, mpsc};
use std::time::{Duration, Instant};

/// How often the session is carried on with Central's newest word. The
/// gateway reads nothing out on a word older than fifteen minutes.
const RENEW_EVERY: Duration = Duration::from_mins(8);
/// How soon a renewal that did not come through is tried again.
const RENEW_AGAIN: Duration = Duration::from_secs(20);

/// Why something was not done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Trouble {
    /// Central or the gateway says the right is over.
    RightEnded,
    /// Central gives nobody administration who plays a ranked match.
    WhileRanked,
    /// The gateway's or Central's budget is spent.
    Busy,
    /// Central did not vouch for this act.
    Refused,
    /// The game is over, or its row says why it is left alone.
    NotNow,
    /// No place left to follow a game.
    Full,
    /// No answer.
    Unreachable,
}

impl Trouble {
    /// Whether nothing the right let one read may be shown any longer.
    pub(super) fn ends(self) -> bool {
        matches!(self, Self::RightEnded | Self::WhileRanked)
    }

    pub(super) const fn phrase(self) -> Phrase {
        match self {
            Self::RightEnded => Phrase::ManageRightEnded,
            Self::WhileRanked => Phrase::ManageWhileRanked,
            Self::Busy => Phrase::ManageBusy,
            Self::Refused => Phrase::ManageRefused,
            Self::NotNow => Phrase::ManageBarNotPlaying,
            Self::Full => Phrase::ManageFull,
            Self::Unreachable => Phrase::GatewayUnreachable,
        }
    }

    /// What Central's or the gateway's refusal to open or carry on a session
    /// comes to.
    fn opening(error: Error) -> Self {
        match error {
            Error::Conflict => Self::WhileRanked,
            Error::Rejected | Error::TermsRequired => Self::RightEnded,
            Error::Busy => Self::Busy,
            _ => Self::Unreachable,
        }
    }

    /// What the gateway's refusal of an act comes to.
    fn acting(error: Error) -> Self {
        match error {
            Error::Conflict => Self::NotNow,
            Error::TermsRequired => Self::Refused,
            Error::Rejected => Self::RightEnded,
            Error::Busy => Self::Busy,
            _ => Self::Unreachable,
        }
    }

    /// What a read that brought nothing comes to. Only the gateway says that
    /// the right is over: Central's directory is anybody's to read.
    fn reading(what: What, error: Error) -> Self {
        match error {
            Error::Rejected if what != What::Gateways => Self::RightEnded,
            Error::Busy => Self::Busy,
            _ => Self::Unreachable,
        }
    }
}

/// What the page reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum What {
    Overview,
    Live,
    Metrics { since: Option<u64> },
    Gateways,
}

/// What the page or a followed table asks for.
pub(super) enum Ask {
    Read(What),
    End {
        game: String,
        reason: String,
    },
    /// The first ticket, which decides whether the table opens at all.
    Follow {
        game: String,
    },
    /// Another one, for a table that dials again.
    Ticket {
        game: String,
        give: Box<dyn FnOnce(TicketAnswer) + Send>,
    },
}

/// What came back.
pub(super) enum Said {
    Overview(Box<Overview>),
    Live(Box<Live>),
    Metrics(Box<Metrics>),
    Gateways(Vec<ListedGateway>),
    Failed(What, Trouble),
    Ended(String, Result<(), Trouble>),
    Followed(String, Result<Following, Trouble>),
}

/// The gateway and Central, as the thread needs them.
pub(super) trait Door: Send + 'static {
    /// Opens the session, or carries it on with a word of this moment.
    fn renew(&mut self) -> Result<(), Trouble>;
    /// One answer's JSON.
    fn read(&self, what: Reading<'_>) -> Result<Vec<u8>, Error>;
    /// Central's directory.
    fn gateways(&self) -> Result<Vec<ListedGateway>, Error>;
    fn end(&self, game: &str, reason: &str) -> Result<(), Trouble>;
    fn follow(&self, game: &str) -> Result<Following, Trouble>;
    fn leave(&mut self);
}

/// The real one.
pub(super) struct AtGateway {
    pub(super) central: central::Handle,
    pub(super) gateway: String,
    pub(super) session: Option<Administration>,
}

impl AtGateway {
    /// Does `act` to `game` with Central's word of this moment for just that.
    fn proven<T>(
        &self,
        act: GatewayAct,
        game: &str,
        done: impl FnOnce(&Administration, &baylee_account::SignedToken) -> Result<T, Turned>,
    ) -> Result<T, Trouble> {
        let session = self.session.as_ref().ok_or(Trouble::Unreachable)?;
        let (gateway, named) = (self.gateway.clone(), game.to_owned());
        let token = self
            .central
            .call(move |account| account.act_token(&gateway, act, &named))
            .map_err(Trouble::opening)?;
        done(session, &token).map_err(|turned| Trouble::acting(turned.error))
    }
}

impl Door for AtGateway {
    fn renew(&mut self) -> Result<(), Trouble> {
        if let Some(session) = self.session.as_mut() {
            let gateway = self.gateway.clone();
            let token = self
                .central
                .call(move |account| account.administrator_token(&gateway))
                .map_err(Trouble::opening)?;
            match session.renew(&token) {
                Ok(()) => return Ok(()),
                // The gateway restarted and knows the session no more: a new
                // one is asked for below.
                Err(Error::Rejected) => self.session = None,
                Err(error) => return Err(Trouble::opening(error)),
            }
        }
        let gateway = self.gateway.clone();
        let opened = self
            .central
            .call(move |account| account.administer(&gateway).map_err(|turned| turned.error));
        self.session = Some(opened.map_err(Trouble::opening)?);
        Ok(())
    }

    fn read(&self, what: Reading<'_>) -> Result<Vec<u8>, Error> {
        self.session.as_ref().ok_or(Error::Rejected)?.read(what)
    }

    fn gateways(&self) -> Result<Vec<ListedGateway>, Error> {
        self.central.call(|account| account.listed_gateways())
    }

    fn end(&self, game: &str, reason: &str) -> Result<(), Trouble> {
        self.proven(GatewayAct::Close, game, |session, token| {
            session.end_game(game, reason, token)
        })
    }

    fn follow(&self, game: &str) -> Result<Following, Trouble> {
        self.proven(GatewayAct::Watch, game, |session, token| {
            session.follow(game, token)
        })
        .map_err(|trouble| match trouble {
            Trouble::Busy => Trouble::Full,
            other => other,
        })
    }

    fn leave(&mut self) {
        if let Some(session) = self.session.take() {
            session.leave();
        }
    }
}

/// The page's end of the thread.
pub(super) struct Worker {
    asks: mpsc::SyncSender<Ask>,
    // The receiver has just one owner; the lock is only for `Sync`.
    said: Mutex<mpsc::Receiver<Said>>,
}

impl Worker {
    pub(super) fn start(door: impl Door) -> Option<Self> {
        let (asks, asked) = mpsc::sync_channel(16);
        let (say, said) = mpsc::channel();
        std::thread::Builder::new()
            .name("gateway-administration".into())
            .spawn(move || work(door, &asked, &say))
            .ok()?;
        Some(Self {
            asks,
            said: Mutex::new(said),
        })
    }

    /// Asks for something; `false` when the queue is full or the thread gone.
    pub(super) fn ask(&self, ask: Ask) -> bool {
        self.asks.try_send(ask).is_ok()
    }

    /// The queue itself, for a followed table.
    pub(super) fn asks(&self) -> mpsc::SyncSender<Ask> {
        self.asks.clone()
    }

    /// The next answer that has come.
    pub(super) fn said(&mut self) -> Option<Said> {
        self.said
            .get_mut()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .try_recv()
            .ok()
    }
}

fn work(mut door: impl Door, asked: &mpsc::Receiver<Ask>, say: &mpsc::Sender<Said>) {
    let mut open: Result<(), Trouble> = Err(Trouble::Unreachable);
    let mut renew_at = Instant::now();
    loop {
        let wait = renew_at.saturating_duration_since(Instant::now());
        let ask = match asked.recv_timeout(wait) {
            Ok(ask) => Some(ask),
            Err(mpsc::RecvTimeoutError::Timeout) => None,
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        };
        if Instant::now() >= renew_at {
            open = renewed(&mut door, open);
            renew_at = Instant::now() + pause(open);
        }
        let Some(ask) = ask else { continue };
        let stood = open;
        // Nobody may be left to hear it: a followed table outlives the page.
        let _ = match ask {
            Ask::Read(what) => {
                let read = asked_of(&mut door, &mut open, |door| read(door, what));
                say.send(read.unwrap_or_else(|trouble| Said::Failed(what, trouble)))
            }
            Ask::End { game, reason } => {
                let ended = asked_of(&mut door, &mut open, |door| door.end(&game, &reason));
                say.send(Said::Ended(game, ended))
            }
            Ask::Follow { game } => {
                let ticket = asked_of(&mut door, &mut open, |door| door.follow(&game));
                say.send(Said::Followed(game, ticket))
            }
            Ask::Ticket { game, give } => {
                give(
                    match asked_of(&mut door, &mut open, |door| door.follow(&game)) {
                        Ok(following) => TicketAnswer::Ticket(following.ticket.as_str().to_owned()),
                        Err(Trouble::RightEnded) => TicketAnswer::Unauthorized,
                        Err(trouble) => TicketAnswer::Failed(format!("{trouble:?}")),
                    },
                );
                Ok(())
            }
        };
        if open != stood {
            renew_at = Instant::now() + pause(open);
        }
    }
    door.leave();
}

/// How long until the session is carried on or asked for again. A right that is
/// over is not asked for every few seconds: nothing but a new page or a new
/// appointment brings it back.
const fn pause(open: Result<(), Trouble>) -> Duration {
    match open {
        Ok(()) | Err(Trouble::RightEnded) => RENEW_EVERY,
        Err(_) => RENEW_AGAIN,
    }
}

/// A renewal that got no answer leaves a session that still stands; the
/// gateway itself says when Central's word on it is too old.
fn renewed(door: &mut impl Door, open: Result<(), Trouble>) -> Result<(), Trouble> {
    match door.renew() {
        Err(Trouble::Unreachable | Trouble::Busy) if open.is_ok() => open,
        other => other,
    }
}

/// Asks the gateway for something, and once more after a word of this moment
/// where it takes the session no more: it ended there, or Central's word on it
/// grew old while the machine slept. A session refused with a new word too is
/// over: `open` says so, and what is asked for next is answered here instead
/// of there.
fn asked_of<D: Door, T>(
    door: &mut D,
    open: &mut Result<(), Trouble>,
    ask: impl Fn(&D) -> Result<T, Trouble>,
) -> Result<T, Trouble> {
    (*open)?;
    let answer = ask(door);
    if !matches!(answer, Err(Trouble::RightEnded)) {
        return answer;
    }
    *open = door.renew();
    (*open)?;
    let answer = ask(door);
    if matches!(answer, Err(Trouble::RightEnded)) {
        *open = Err(Trouble::RightEnded);
    }
    answer
}

fn read(door: &impl Door, what: What) -> Result<Said, Trouble> {
    fn from<T: serde::de::DeserializeOwned>(
        answer: Result<Vec<u8>, Error>,
    ) -> Result<Box<T>, Error> {
        serde_json::from_slice(&answer?).map_err(|_| Error::Unavailable)
    }
    match what {
        What::Overview => from(door.read(Reading::Overview)).map(Said::Overview),
        What::Live => from(door.read(Reading::Live)).map(Said::Live),
        What::Metrics { since } => {
            from(door.read(Reading::Metrics { since, game: None })).map(Said::Metrics)
        }
        What::Gateways => door.gateways().map(Said::Gateways),
    }
    .map_err(|error| Trouble::reading(what, error))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU32, Ordering};

    /// A gateway that forgets a session whenever `forgets` says so.
    #[derive(Clone, Default)]
    struct Pretend {
        renewed: Arc<AtomicU32>,
        left: Arc<AtomicU32>,
        read: Arc<AtomicU32>,
        /// Which reads are answered with a `401`.
        forgets: Vec<u32>,
        /// The renewal from which on Central refuses.
        over: Option<u32>,
        /// What every other read, the directory and an order come to.
        fails: Option<Error>,
        ends: Option<Trouble>,
        ordered: Arc<AtomicU32>,
    }

    impl Door for Pretend {
        fn renew(&mut self) -> Result<(), Trouble> {
            let nth = self.renewed.fetch_add(1, Ordering::SeqCst);
            match self.over {
                Some(over) if nth >= over => Err(Trouble::RightEnded),
                _ => Ok(()),
            }
        }
        fn read(&self, _: Reading<'_>) -> Result<Vec<u8>, Error> {
            let nth = self.read.fetch_add(1, Ordering::SeqCst);
            if self.forgets.contains(&nth) {
                return Err(Error::Rejected);
            }
            self.fails.map_or_else(|| Ok(b"{}".to_vec()), Err)
        }
        fn gateways(&self) -> Result<Vec<ListedGateway>, Error> {
            Err(self.fails.unwrap_or(Error::Rejected))
        }
        fn end(&self, _: &str, _: &str) -> Result<(), Trouble> {
            self.ordered.fetch_add(1, Ordering::SeqCst);
            self.ends.map_or(Ok(()), Err)
        }
        fn follow(&self, game: &str) -> Result<Following, Trouble> {
            Ok(Following {
                ticket: zeroize::Zeroizing::new(format!("ticket for {game}")),
                everything: true,
                withheld: None,
            })
        }
        fn leave(&mut self) {
            self.left.fetch_add(1, Ordering::SeqCst);
        }
    }

    fn next(worker: &mut Worker) -> Said {
        let until = Instant::now() + Duration::from_secs(10);
        while Instant::now() < until {
            if let Some(said) = worker.said() {
                return said;
            }
            std::thread::sleep(Duration::from_millis(2));
        }
        panic!("the worker said nothing");
    }

    fn settles(count: &AtomicU32, at: u32) -> bool {
        let until = Instant::now() + Duration::from_secs(10);
        while count.load(Ordering::SeqCst) != at && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(2));
        }
        count.load(Ordering::SeqCst) == at
    }

    #[test]
    fn a_session_the_gateway_forgot_is_opened_again_once() {
        let door = Pretend {
            forgets: vec![0],
            ..Pretend::default()
        };
        let mut worker = Worker::start(door.clone()).expect("a thread");
        assert!(worker.ask(Ask::Read(What::Live)));
        assert!(matches!(next(&mut worker), Said::Live(_)));
        assert_eq!(door.renewed.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn a_right_that_ended_is_said_and_nothing_more_is_read() {
        let door = Pretend {
            forgets: vec![0],
            over: Some(1),
            ..Pretend::default()
        };
        let mut worker = Worker::start(door.clone()).expect("a thread");
        for _ in 0..2 {
            assert!(worker.ask(Ask::Read(What::Live)));
            assert!(matches!(
                next(&mut worker),
                Said::Failed(What::Live, Trouble::RightEnded)
            ));
        }
        assert_eq!(door.read.load(Ordering::SeqCst), 1);
        assert!(worker.ask(Ask::Follow { game: "g".into() }));
        assert!(matches!(
            next(&mut worker),
            Said::Followed(_, Err(Trouble::RightEnded))
        ));
    }

    /// A gateway that goes on refusing is not asked again and again by a page
    /// that stays open: its polling would be a stream of refused requests.
    #[test]
    fn a_page_without_a_right_stops_asking_the_gateway() {
        let door = Pretend {
            forgets: (0..100).collect(),
            ..Pretend::default()
        };
        let mut worker = Worker::start(door.clone()).expect("a thread");
        for what in [What::Live, What::Overview, What::Live, What::Live] {
            assert!(worker.ask(Ask::Read(what)));
            assert!(matches!(
                next(&mut worker),
                Said::Failed(_, Trouble::RightEnded)
            ));
        }
        assert_eq!(door.read.load(Ordering::SeqCst), 2, "once, and once more");
        assert_eq!(door.renewed.load(Ordering::SeqCst), 2);
        assert!(worker.ask(Ask::End {
            game: "g".into(),
            reason: "over".into(),
        }));
        assert!(matches!(
            next(&mut worker),
            Said::Ended(_, Err(Trouble::RightEnded))
        ));
    }

    /// Only a refused session is a right that is over. Whatever else goes wrong
    /// is said, and the next question goes to the gateway again.
    #[test]
    fn an_ordinary_refusal_leaves_the_page_reading() {
        for (fails, says) in [
            (Error::Conflict, Trouble::Unreachable),
            (Error::Unavailable, Trouble::Unreachable),
            (Error::TermsRequired, Trouble::Unreachable),
            (Error::Busy, Trouble::Busy),
        ] {
            let door = Pretend {
                fails: Some(fails),
                ..Pretend::default()
            };
            let mut worker = Worker::start(door.clone()).expect("a thread");
            for nth in 1..=2 {
                assert!(worker.ask(Ask::Read(What::Live)));
                let Said::Failed(What::Live, trouble) = next(&mut worker) else {
                    panic!("{fails:?} is no answer");
                };
                assert_eq!(trouble, says, "{fails:?}");
                assert_eq!(door.read.load(Ordering::SeqCst), nth);
            }
        }
        // Central's directory is not this gateway's right.
        let mut worker = Worker::start(Pretend::default()).expect("a thread");
        assert!(worker.ask(Ask::Read(What::Gateways)));
        assert!(matches!(
            next(&mut worker),
            Said::Failed(What::Gateways, Trouble::Unreachable)
        ));
        assert!(worker.ask(Ask::Read(What::Live)));
        assert!(matches!(next(&mut worker), Said::Live(_)));
    }

    /// An order the gateway took no session for is given once more with a new
    /// one; every other answer to it stands.
    #[test]
    fn an_order_is_given_again_only_for_a_session_that_was_gone() {
        for (ends, orders) in [
            (Trouble::NotNow, 1),
            (Trouble::Refused, 1),
            (Trouble::Unreachable, 1),
            (Trouble::RightEnded, 2),
        ] {
            let door = Pretend {
                ends: Some(ends),
                ..Pretend::default()
            };
            let mut worker = Worker::start(door.clone()).expect("a thread");
            assert!(worker.ask(Ask::End {
                game: "g".into(),
                reason: "stuck".into(),
            }));
            let Said::Ended(_, Err(trouble)) = next(&mut worker) else {
                panic!("{ends:?} ends nothing");
            };
            assert_eq!(trouble, ends);
            assert_eq!(door.ordered.load(Ordering::SeqCst), orders, "{ends:?}");
        }
    }

    #[test]
    fn a_followed_table_keeps_the_session_after_the_page_closed() {
        let door = Pretend::default();
        let worker = Worker::start(door.clone()).expect("a thread");
        let table = worker.asks();
        drop(worker);
        let (heard, hear) = mpsc::channel();
        table
            .send(Ask::Ticket {
                game: "g".into(),
                give: Box::new(move |answer| {
                    let _ = heard.send(answer);
                }),
            })
            .expect("the thread still listens");
        assert_eq!(
            hear.recv_timeout(Duration::from_secs(10)),
            Ok(TicketAnswer::Ticket("ticket for g".into()))
        );
        assert_eq!(door.left.load(Ordering::SeqCst), 0);
        drop(table);
        assert!(settles(&door.left, 1), "then it signs out at the gateway");
    }
}
