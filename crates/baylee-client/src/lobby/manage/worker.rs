//! The page's own thread: it holds the administrator's session at the
//! gateway and asks it for what the page shows, so neither a slow answer nor
//! a slow gateway holds a frame or the account's other work.
//!
//! The session lives as long as somebody can still ask for something: the
//! page while it stands, and the table followed unseen, whose every dial needs
//! a ticket of its own. When both are gone the queue closes and the thread
//! ends the session at the gateway.

use super::super::central;
use baylee_account::admin::client;
use baylee_account::wire::GatewayAct;
use baylee_account::{Administration, Error, Following, ListedGateway, Reading, Refusal, Turned};
use baylee_client_core::manage::asks::{Order, Question};
use baylee_client_core::manage::desk::orders::Deed;
use baylee_client_core::manage::desk::section::Side;
use baylee_client_core::manage::desk::wanted::{Answered, Listed, Trouble, Wanted};
use baylee_client_core::wsticket::TicketAnswer;
use std::sync::{Mutex, mpsc};
use std::time::{Duration, Instant};

/// How often the session is carried on with Central's newest word. The
/// gateway reads nothing out on a word older than fifteen minutes.
const RENEW_EVERY: Duration = Duration::from_mins(8);
/// How soon a renewal that did not come through is tried again.
const RENEW_AGAIN: Duration = Duration::from_secs(20);

/// What Central's or the gateway's refusal to open or carry on a session comes
/// to.
fn opening(error: Error) -> Trouble {
    match error {
        Error::Conflict => Trouble::WhileRanked,
        Error::Rejected | Error::TermsRequired => Trouble::RightEnded,
        Error::Busy => Trouble::Busy,
        _ => Trouble::Unreachable,
    }
}

/// What the gateway's refusal of an act comes to.
fn acting(error: Error) -> Trouble {
    match error {
        Error::Conflict => Trouble::NotNow,
        Error::TermsRequired => Trouble::Refused,
        Error::Rejected => Trouble::RightEnded,
        Error::Busy => Trouble::Busy,
        _ => Trouble::Unreachable,
    }
}

/// What a read that brought nothing comes to. Only a refused session is a right
/// that is over.
fn reading(error: Error) -> Trouble {
    match error {
        Error::Rejected => Trouble::RightEnded,
        Error::Busy => Trouble::Busy,
        _ => Trouble::Unreachable,
    }
}

/// What a gateway without an answer to a question comes to. One from before the
/// question knows no such page: there is nothing to show then, and nothing is
/// wrong.
fn asking(refusal: Refusal) -> Trouble {
    match refusal {
        Refusal::Session => Trouble::RightEnded,
        Refusal::Missing => Trouble::Missing,
        Refusal::Unfit => Trouble::Unfit,
        Refusal::Busy => Trouble::Busy,
        Refusal::Unproven | Refusal::Conflict | Refusal::Unavailable => Trouble::Unreachable,
    }
}

/// What a gateway's refusal of an order comes to.
fn ordering(refusal: Refusal) -> Trouble {
    match refusal {
        Refusal::Session => Trouble::RightEnded,
        Refusal::Unproven => Trouble::Refused,
        Refusal::Unfit => Trouble::Unfit,
        // The ban is lifted, the table is gone, the card is blocked already.
        Refusal::Missing | Refusal::Conflict => Trouble::NotNow,
        Refusal::Busy => Trouble::Busy,
        Refusal::Unavailable => Trouble::Unreachable,
    }
}

/// What Central's refusal comes to. Its right is no matter of this gateway's: an
/// account that is none of its administrators, and a Central from before the
/// question, leave the gateway's part of the page as it is.
fn at_central(error: Error) -> Trouble {
    match error {
        Error::Rejected | Error::TermsRequired => Trouble::Missing,
        Error::Conflict => Trouble::NotNow,
        Error::Busy => Trouble::Busy,
        _ => Trouble::Unreachable,
    }
}

/// What the page or a followed table asks for.
pub(super) enum Ask {
    /// An answer the page shows. `since` is where its measurements end.
    Read { wanted: Wanted, since: Option<u64> },
    /// An order that was confirmed.
    Do(Deed),
    /// The first ticket, which decides whether the table opens at all.
    Follow { game: String },
    /// Another one, for a table that dials again.
    Ticket {
        game: String,
        give: Box<dyn FnOnce(TicketAnswer) + Send>,
    },
}

/// What came back.
pub(super) enum Said {
    Read(Wanted, Result<Answered, Trouble>),
    /// The oldest order on its way was carried out, or was not.
    Done(Result<(), Trouble>),
    Followed(String, Result<Following, Trouble>),
}

/// The gateway and Central, as the thread needs them.
pub(super) trait Door: Send + 'static {
    /// Opens the session, or carries it on with a word of this moment.
    fn renew(&mut self) -> Result<(), Trouble>;
    /// One answer's JSON.
    fn read(&self, what: Reading<'_>) -> Result<Vec<u8>, Error>;
    /// The answer to one of the newer pages' questions, as JSON.
    fn question(&self, question: &Question) -> Result<Vec<u8>, Refusal>;
    /// Central's directory.
    fn gateways(&self) -> Result<Vec<ListedGateway>, Error>;
    /// What Central answers one of its administrators.
    fn central(&self, ask: client::Ask) -> Result<serde_json::Value, Error>;
    /// Changes something at Central. `false`: it wants the password first.
    fn change(&self, change: client::Change) -> Result<bool, Error>;
    fn end(&self, game: &str, reason: &str) -> Result<(), Trouble>;
    fn order(&self, order: &Order) -> Result<(), Trouble>;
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
            .call(async move |account| account.act_token(gateway, act, named).await)
            .map_err(opening)?;
        done(session, &token).map_err(|turned| acting(turned.error))
    }
}

impl Door for AtGateway {
    fn renew(&mut self) -> Result<(), Trouble> {
        if let Some(session) = self.session.as_mut() {
            let gateway = self.gateway.clone();
            let token = self
                .central
                .call(async move |account| account.administrator_token(gateway).await)
                .map_err(opening)?;
            match session.renew(&token) {
                Ok(()) => return Ok(()),
                // The gateway restarted and knows the session no more: a new
                // one is asked for below.
                Err(Error::Rejected) => self.session = None,
                Err(error) => return Err(opening(error)),
            }
        }
        let gateway = self.gateway.clone();
        let opened = self.central.call(async move |account| {
            account
                .administer(gateway)
                .await
                .map_err(|turned| turned.error)
        });
        self.session = Some(opened.map_err(opening)?);
        Ok(())
    }

    fn read(&self, what: Reading<'_>) -> Result<Vec<u8>, Error> {
        self.session.as_ref().ok_or(Error::Rejected)?.read(what)
    }

    fn question(&self, question: &Question) -> Result<Vec<u8>, Refusal> {
        let session = self.session.as_ref().ok_or(Refusal::Session)?;
        session.ask(&question.path())
    }

    fn gateways(&self) -> Result<Vec<ListedGateway>, Error> {
        self.central
            .call(async |account| account.listed_gateways().await)
    }

    fn central(&self, ask: client::Ask) -> Result<serde_json::Value, Error> {
        self.central
            .call(async move |account| account.administration(ask).await)
    }

    fn change(&self, change: client::Change) -> Result<bool, Error> {
        self.central
            .call(async move |account| account.change_at_central(change).await)
    }

    fn order(&self, order: &Order) -> Result<(), Trouble> {
        let session = self.session.as_ref().ok_or(Trouble::Unreachable)?;
        if !order.signed() {
            return session
                .order(&order.path(), &order.body(""))
                .map_err(ordering);
        }
        // Central signs this very order, for this moment and once.
        let asked = order.token().ok_or(Trouble::NotNow)?;
        let gateway = self.gateway.clone();
        let token = self
            .central
            .call(async move |account| account.order_token(gateway, asked).await)
            .map_err(|error| match error {
                // A Central from before orders says no more than this, and the
                // right to read stands as it did.
                Error::Rejected | Error::TermsRequired => Trouble::Refused,
                error => opening(error),
            })?;
        session
            .order(&order.path(), &order.body(token.expose()))
            .map_err(ordering)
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
            Ask::Read { wanted, since } => {
                let read = match wanted.side() {
                    Side::Gateway => {
                        asked_of(&mut door, &mut open, |door| read(door, &wanted, since))
                    }
                    // Central needs no session here, and says nothing about it.
                    Side::Central => of_central(&door, &wanted),
                };
                say.send(Said::Read(wanted, read))
            }
            Ask::Do(deed) => {
                let done = match &deed {
                    Deed::Close { game, reason } => {
                        asked_of(&mut door, &mut open, |door| door.end(game, reason))
                    }
                    Deed::Gateway(order) => {
                        asked_of(&mut door, &mut open, |door| door.order(order))
                    }
                    Deed::Central(change) => changed(&door, change.clone()),
                };
                say.send(Said::Done(done))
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

/// What the gateway says.
fn read(door: &impl Door, wanted: &Wanted, since: Option<u64>) -> Result<Answered, Trouble> {
    fn from<T: serde::de::DeserializeOwned>(
        answer: Result<Vec<u8>, Error>,
    ) -> Result<Box<T>, Trouble> {
        serde_json::from_slice(&answer.map_err(reading)?).map_err(|_| Trouble::Unfit)
    }
    Ok(match wanted {
        Wanted::Overview => Answered::Overview(from(door.read(Reading::Overview))?),
        Wanted::Live => Answered::Live(from(door.read(Reading::Live))?),
        Wanted::Metrics => {
            Answered::Metrics(from(door.read(Reading::Metrics { since, game: None }))?)
        }
        Wanted::Gateway(question) => question
            .answered(&door.question(question).map_err(asking)?)
            .ok_or(Trouble::Unfit)?,
        Wanted::Directory | Wanted::Central(_) => return Err(Trouble::Missing),
    })
}

/// What Central says.
fn of_central(door: &impl Door, wanted: &Wanted) -> Result<Answered, Trouble> {
    match wanted {
        Wanted::Directory => {
            let gateways = door.gateways().map_err(at_central)?;
            Ok(Answered::Directory(
                gateways.into_iter().map(listed).collect(),
            ))
        }
        Wanted::Central(asked) => {
            // A question this client's Central does not know has no answer.
            let ask = asked
                .ask(crate::wallclock::unix())
                .ok_or(Trouble::Missing)?;
            let answer = door.central(ask).map_err(at_central)?;
            serde_json::from_value(answer)
                .map(|answer| Answered::Central(Box::new(answer)))
                .map_err(|_| Trouble::Unfit)
        }
        _ => Err(Trouble::Missing),
    }
}

fn changed(door: &impl Door, change: client::Change) -> Result<(), Trouble> {
    match door.change(change) {
        Ok(true) => Ok(()),
        Ok(false) => Err(Trouble::Password),
        // Whoever may not do it may not see it either: said, not hidden.
        Err(Error::Rejected | Error::TermsRequired) => Err(Trouble::Refused),
        Err(error) => Err(at_central(error)),
    }
}

fn listed(gateway: ListedGateway) -> Listed {
    Listed {
        name: gateway.name,
        origin: gateway.origin,
        version: gateway.version,
        online: gateway.online,
        counts: gateway
            .activity
            .map(|counts| (counts.players, counts.tables, counts.games)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_client_core::manage::desk::wanted::AtCentral;
    use baylee_client_core::manage::made_up;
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
        /// What a question of the newer pages comes to.
        lacks: Option<Refusal>,
        /// What Central says.
        central: Option<Error>,
        /// It wants the password before a change.
        password: bool,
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
        fn question(&self, _: &Question) -> Result<Vec<u8>, Refusal> {
            let answer = made_up::STATISTICS.as_bytes().to_vec();
            self.lacks.map_or(Ok(answer), Err)
        }
        fn gateways(&self) -> Result<Vec<ListedGateway>, Error> {
            Err(self.fails.unwrap_or(Error::Rejected))
        }
        fn central(&self, _: client::Ask) -> Result<serde_json::Value, Error> {
            let answer = serde_json::from_str(made_up::central::OVERVIEW).expect("JSON");
            self.central.map_or(Ok(answer), Err)
        }
        fn change(&self, _: client::Change) -> Result<bool, Error> {
            self.central.map_or(Ok(!self.password), Err)
        }
        fn order(&self, _: &Order) -> Result<(), Trouble> {
            self.ordered.fetch_add(1, Ordering::SeqCst);
            self.ends.map_or(Ok(()), Err)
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

    fn of(wanted: Wanted) -> Ask {
        Ask::Read {
            wanted,
            since: None,
        }
    }

    fn close() -> Ask {
        Ask::Do(Deed::Close {
            game: "g".into(),
            reason: "stuck".into(),
        })
    }

    const COUNTS: Wanted = Wanted::Gateway(Question::Statistics { days: 30 });
    const CENTRAL: Wanted = Wanted::Central(AtCentral::Overview);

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
        assert!(worker.ask(of(Wanted::Live)));
        assert!(matches!(next(&mut worker), Said::Read(Wanted::Live, Ok(_))));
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
            assert!(worker.ask(of(Wanted::Live)));
            assert!(matches!(
                next(&mut worker),
                Said::Read(Wanted::Live, Err(Trouble::RightEnded))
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
        for wanted in [Wanted::Live, Wanted::Overview, COUNTS, Wanted::Live] {
            assert!(worker.ask(of(wanted)));
            assert!(matches!(
                next(&mut worker),
                Said::Read(_, Err(Trouble::RightEnded))
            ));
        }
        assert_eq!(door.read.load(Ordering::SeqCst), 2, "once, and once more");
        assert_eq!(door.renewed.load(Ordering::SeqCst), 2);
        assert!(worker.ask(close()));
        assert!(matches!(
            next(&mut worker),
            Said::Done(Err(Trouble::RightEnded))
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
                assert!(worker.ask(of(Wanted::Live)));
                let Said::Read(Wanted::Live, Err(trouble)) = next(&mut worker) else {
                    panic!("{fails:?} is no answer");
                };
                assert_eq!(trouble, says, "{fails:?}");
                assert_eq!(door.read.load(Ordering::SeqCst), nth);
            }
        }
        // Central's directory is not this gateway's right.
        let mut worker = Worker::start(Pretend::default()).expect("a thread");
        assert!(worker.ask(of(Wanted::Directory)));
        assert!(matches!(
            next(&mut worker),
            Said::Read(Wanted::Directory, Err(Trouble::Missing))
        ));
        assert!(worker.ask(of(Wanted::Live)));
        assert!(matches!(next(&mut worker), Said::Read(Wanted::Live, Ok(_))));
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
            assert!(worker.ask(close()));
            let Said::Done(Err(trouble)) = next(&mut worker) else {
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

    /// A gateway from before a question, and a Central that knows nothing of
    /// this account: their part of the page goes, and the right stays.
    #[test]
    fn what_a_server_does_not_have_ends_no_right() {
        let door = Pretend {
            lacks: Some(Refusal::Missing),
            central: Some(Error::Rejected),
            ..Pretend::default()
        };
        let mut worker = Worker::start(door.clone()).expect("a thread");
        for wanted in [COUNTS, CENTRAL] {
            assert!(worker.ask(of(wanted.clone())));
            let Said::Read(said, Err(Trouble::Missing)) = next(&mut worker) else {
                panic!("{wanted:?} is not there");
            };
            assert_eq!(said, wanted);
        }
        assert!(worker.ask(of(Wanted::Live)));
        assert!(matches!(next(&mut worker), Said::Read(Wanted::Live, Ok(_))));
        assert_eq!(door.renewed.load(Ordering::SeqCst), 1, "no new session");
    }

    #[test]
    fn central_answers_without_a_session_at_the_gateway() {
        let door = Pretend {
            over: Some(0),
            ..Pretend::default()
        };
        let mut worker = Worker::start(door).expect("a thread");
        assert!(worker.ask(of(CENTRAL)));
        assert!(matches!(
            next(&mut worker),
            Said::Read(_, Ok(Answered::Central(_)))
        ));
        assert!(worker.ask(of(COUNTS)));
        assert!(matches!(
            next(&mut worker),
            Said::Read(_, Err(Trouble::RightEnded))
        ));
    }

    #[test]
    fn a_question_brings_its_own_answer() {
        let mut worker = Worker::start(Pretend::default()).expect("a thread");
        assert!(worker.ask(of(COUNTS)));
        assert!(matches!(
            next(&mut worker),
            Said::Read(_, Ok(Answered::Statistics(_)))
        ));
    }

    #[test]
    fn a_change_at_central_says_what_became_of_it() {
        for (password, central, says) in [
            (false, None, Ok(())),
            (true, None, Err(Trouble::Password)),
            (false, Some(Error::Rejected), Err(Trouble::Refused)),
            (false, Some(Error::Conflict), Err(Trouble::NotNow)),
            (false, Some(Error::Busy), Err(Trouble::Busy)),
            (false, Some(Error::Unavailable), Err(Trouble::Unreachable)),
        ] {
            let door = Pretend {
                central,
                password,
                ..Pretend::default()
            };
            let mut worker = Worker::start(door).expect("a thread");
            let change = client::Change::SetAiEnabled {
                account: [1; 16],
                enabled: false,
            };
            assert!(worker.ask(Ask::Do(Deed::Central(change))));
            let Said::Done(done) = next(&mut worker) else {
                panic!("nothing came of it");
            };
            assert_eq!(done, says);
        }
    }
}
