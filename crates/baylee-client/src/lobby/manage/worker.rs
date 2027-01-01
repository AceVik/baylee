//! The page's own threads: they hold the administrator's session at the gateway
//! and ask it for what the page shows, so neither a slow answer nor a slow
//! gateway holds a frame or the account's other work.
//!
//! What is asked for waits in one of five queues ([`Lane`]), each with threads of
//! its own: a sum over a year may take the gateway ten seconds, and an order, the
//! tables and what Central knows are not to wait for it. What the page shows of
//! this moment has a thread to itself.
//!
//! The session is shared by all of them ([`Session`]) and lives as long as
//! somebody can still ask for something: the page while it stands, and the table
//! followed unseen, whose every dial needs a ticket of its own. When both are
//! gone the queue of the orders closes, and its thread ends the session at the
//! gateway.

use super::super::central;
use super::Administrators;
use baylee_account::admin::client;
use baylee_account::wire::GatewayAct;
use baylee_account::{Administration, Error, Following, ListedGateway, Reading, Refusal, Turned};
use baylee_client_core::manage::asks::{Order, Question};
use baylee_client_core::manage::desk::orders::Deed;
use baylee_client_core::manage::desk::section::Side;
use baylee_client_core::manage::desk::wanted::{Answered, Listed, Trouble, Wanted};
use baylee_client_core::wsticket::TicketAnswer;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, mpsc};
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

/// What a read of one of the first pages that brought nothing comes to. Every
/// gateway with an administration has them, so none of them is ever missing.
fn reading(refusal: Refusal) -> Trouble {
    match asking(refusal) {
        Trouble::Missing | Trouble::Unfit | Trouble::StillPlayed => Trouble::Unreachable,
        trouble => trouble,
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
        Refusal::Working => Trouble::Counting,
        Refusal::Failed => Trouble::Failed,
        // Of what is read only a game's decks wait for something: its end.
        Refusal::Conflict => Trouble::StillPlayed,
        Refusal::Unproven | Refusal::Unavailable => Trouble::Unreachable,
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
        Refusal::Failed => Trouble::Failed,
        Refusal::Working | Refusal::Unavailable => Trouble::Unreachable,
    }
}

/// What Central's refusal comes to. Its right is no matter of this gateway's: an
/// account that is none of its administrators, and a Central from before the
/// question, leave the gateway's part of the page as it is.
fn at_central(error: Error) -> Trouble {
    match error {
        // One from before the question, whichever way it says so.
        Error::Rejected | Error::TermsRequired | Error::UpdateRequired => Trouble::Missing,
        Error::Conflict => Trouble::NotNow,
        Error::Busy => Trouble::Busy,
        Error::Unavailable => Trouble::Unreachable,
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
    Receipt(serde_json::Value),
    Followed(String, Result<Following, Trouble>),
}

/// The gateway and Central, as the threads need them.
pub(super) trait Door: Send + Sync + 'static {
    /// Opens the session, or carries it on with a word of this moment. What was
    /// asked under the old one is still answered.
    fn renew(&self) -> Result<(), Trouble>;
    /// One answer's JSON.
    fn read(&self, what: Reading<'_>) -> Result<Vec<u8>, Refusal>;
    /// The answer to one of the newer pages' questions, as JSON.
    fn question(&self, question: &Question) -> Result<Vec<u8>, Refusal>;
    /// Central's directory.
    fn gateways(&self) -> Result<Vec<ListedGateway>, Error>;
    /// What Central answers one of its administrators.
    fn central(&self, ask: client::Ask) -> Result<serde_json::Value, Error>;
    fn change(&self, change: client::Change) -> Result<serde_json::Value, Error>;
    fn end(&self, game: &str, reason: &str) -> Result<(), Trouble>;
    fn order(&self, order: &Order) -> Result<(), Trouble>;
    fn follow(&self, game: &str) -> Result<Following, Trouble>;
    fn leave(&self);
    /// The session at the gateway as it stands, for what a followed table wears.
    fn session(&self) -> Option<Arc<Administration>> {
        None
    }
}

/// The real one.
pub(super) struct AtGateway {
    central: central::Handle,
    gateway: String,
    /// Held only to take it out or put it in, never while something is asked.
    session: Mutex<Option<Arc<Administration>>>,
}

/// What `mutex` guards. Nothing here is left half done by a panic.
fn held<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl AtGateway {
    pub(super) const fn new(central: central::Handle, gateway: String) -> Self {
        Self {
            central,
            gateway,
            session: Mutex::new(None),
        }
    }

    /// Does `act` to `game` with Central's word of this moment for just that.
    fn proven<T>(
        &self,
        act: GatewayAct,
        game: &str,
        done: impl FnOnce(&Administration, &baylee_account::SignedToken) -> Result<T, Turned>,
    ) -> Result<T, Trouble> {
        let (gateway, named) = (self.gateway.clone(), game.to_owned());
        let (token, changed) = self
            .central
            .call(async move |account| {
                let before = account
                    .account()
                    .map(baylee_account::Account::proof_generation);
                let token = account.act_token(gateway, act, named).await?;
                Ok((
                    token,
                    before
                        != account
                            .account()
                            .map(baylee_account::Account::proof_generation),
                ))
            })
            .map_err(opening)?;
        if changed {
            self.renew()?;
        }
        let session = self.session().ok_or(Trouble::Unreachable)?;
        done(&session, &token).map_err(|turned| acting(turned.error))
    }
}

impl Door for AtGateway {
    fn session(&self) -> Option<Arc<Administration>> {
        held(&self.session).clone()
    }

    fn renew(&self) -> Result<(), Trouble> {
        if let Some(session) = self.session() {
            let gateway = self.gateway.clone();
            let token = self
                .central
                .call(async move |account| account.administrator_token(gateway).await)
                .map_err(opening)?;
            match session.renewed(&token) {
                Ok(session) => {
                    *held(&self.session) = Some(Arc::new(session));
                    return Ok(());
                }
                // The gateway restarted and knows the session no more: a new
                // one is asked for below.
                Err(Error::Rejected) => *held(&self.session) = None,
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
        *held(&self.session) = Some(Arc::new(opened.map_err(opening)?));
        Ok(())
    }

    fn read(&self, what: Reading<'_>) -> Result<Vec<u8>, Refusal> {
        self.session().ok_or(Refusal::Session)?.read(what)
    }

    fn question(&self, question: &Question) -> Result<Vec<u8>, Refusal> {
        let session = self.session().ok_or(Refusal::Session)?;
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

    fn change(&self, change: client::Change) -> Result<serde_json::Value, Error> {
        self.central.call(async move |clerk| {
            clerk
                .account_mut()
                .ok_or(Error::Rejected)?
                .change_with_reply(&change)
        })
    }

    fn order(&self, order: &Order) -> Result<(), Trouble> {
        // Central signs this very order, for this moment and once.
        let asked = order.token().ok_or(Trouble::NotNow)?;
        let gateway = self.gateway.clone();
        let (token, changed) = self
            .central
            .call(async move |account| {
                let before = account
                    .account()
                    .map(baylee_account::Account::proof_generation);
                let token = account.order_token(gateway, asked).await?;
                Ok((
                    token,
                    before
                        != account
                            .account()
                            .map(baylee_account::Account::proof_generation),
                ))
            })
            .map_err(|error| match error {
                // A Central from before orders says no more than this, and the
                // right to read stands as it did.
                Error::Rejected | Error::TermsRequired => Trouble::Refused,
                error => opening(error),
            })?;
        if changed {
            self.renew()?;
        }
        let session = self.session().ok_or(Trouble::Unreachable)?;
        let token = token
            // It changes which programs run there, and the last sign-in with
            // the password is too long ago.
            .ok_or(Trouble::Password)?;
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

    fn leave(&self) {
        let session = held(&self.session).take();
        // Whoever still reads with it is told that it is over.
        if let Some(session) = session {
            session.leave();
        }
    }
}

/// Where something asked for waits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Lane {
    /// Orders and tickets, one after the other as they were given.
    Acts,
    /// What a page shows of this moment, asked for every few seconds: nothing that
    /// takes longer holds it up.
    Live,
    /// What else the gateway answers at once.
    Reads,
    /// The sums over a period.
    Sums,
    /// What Central is asked.
    Central,
}

impl Lane {
    fn of(ask: &Ask) -> Self {
        match ask {
            Ask::Do(_) | Ask::Follow { .. } | Ask::Ticket { .. } => Self::Acts,
            Ask::Read { wanted, .. } if wanted.side() == Side::Central => Self::Central,
            Ask::Read { wanted, .. } if wanted.is_a_sum() => Self::Sums,
            Ask::Read { wanted, .. } if wanted.is_of_this_moment() => Self::Live,
            Ask::Read { .. } => Self::Reads,
        }
    }
}

/// How many may wait in one queue.
const WAITING: usize = 16;

/// The page's end of the threads.
pub(super) struct Worker {
    acts: mpsc::SyncSender<Ask>,
    live: mpsc::SyncSender<Ask>,
    reads: mpsc::SyncSender<Ask>,
    sums: mpsc::SyncSender<Ask>,
    central: mpsc::SyncSender<Ask>,
    // The receiver has just one owner; the lock is only for `Sync`.
    said: Mutex<mpsc::Receiver<Said>>,
    session: Administrators,
}

impl Worker {
    pub(super) fn start(door: impl Door) -> Option<Self> {
        let at = Arc::new((door, Session::new()));
        let session: Administrators = {
            let at = Arc::clone(&at);
            Administrators(Arc::new(move || at.0.session()))
        };
        let (say, said) = mpsc::channel();
        let (acts, asked) = mpsc::sync_channel(WAITING);
        let (keeps, says) = (Arc::clone(&at), say.clone());
        std::thread::Builder::new()
            .name("gateway-administration".into())
            .spawn(move || act(&keeps.0, &keeps.1, &asked, &says))
            .ok()?;
        let lane = |threads: usize| {
            let (asks, asked) = mpsc::sync_channel(WAITING);
            let asked = Arc::new(Mutex::new(asked));
            for _ in 0..threads {
                let (at, asked, say) = (Arc::clone(&at), Arc::clone(&asked), say.clone());
                std::thread::Builder::new()
                    .name("gateway-administration-reads".into())
                    .spawn(move || {
                        while let Some(Ask::Read { wanted, since }) = next(&asked) {
                            let read = answered(&at.0, &at.1, &wanted, since);
                            // Nobody is left to hear it.
                            if say.send(Said::Read(wanted, read)).is_err() {
                                return;
                            }
                        }
                    })
                    .ok()?;
            }
            Some(asks)
        };
        Some(Self {
            acts,
            live: lane(1)?,
            reads: lane(2)?,
            sums: lane(2)?,
            // The account asks Central one thing at a time.
            central: lane(1)?,
            said: Mutex::new(said),
            session,
        })
    }

    /// Asks for something; `false` when the queue is full or its threads gone.
    pub(super) fn ask(&self, ask: Ask) -> bool {
        let lane = match Lane::of(&ask) {
            Lane::Acts => &self.acts,
            Lane::Live => &self.live,
            Lane::Reads => &self.reads,
            Lane::Sums => &self.sums,
            Lane::Central => &self.central,
        };
        lane.try_send(ask).is_ok()
    }

    /// The queue of the orders and tickets, for a followed table.
    pub(super) fn acts(&self) -> mpsc::SyncSender<Ask> {
        self.acts.clone()
    }

    /// The session at the gateway, for what a followed table wears.
    pub(super) fn session(&self) -> Administrators {
        self.session.clone()
    }

    /// The next answer that has come.
    pub(super) fn said(&mut self) -> Option<Said> {
        self.said
            .get_mut()
            .unwrap_or_else(PoisonError::into_inner)
            .try_recv()
            .ok()
    }
}

/// The next of a queue that several threads empty: one waits for it, and the
/// others for that one.
fn next(asked: &Mutex<mpsc::Receiver<Ask>>) -> Option<Ask> {
    held(asked).recv().ok()
}

/// How the session at the gateway stands, for every thread that uses it.
struct Session {
    stands: Mutex<Stands>,
    /// Held by whoever renews it: never two at once.
    renewing: Mutex<()>,
}

#[derive(Clone, Copy)]
struct Stands {
    open: Result<(), Trouble>,
    /// How often it was renewed.
    nth: u64,
    renew_at: Instant,
}

impl Session {
    fn new() -> Self {
        Self {
            stands: Mutex::new(Stands {
                open: Err(Trouble::Unreachable),
                nth: 0,
                renew_at: Instant::now(),
            }),
            renewing: Mutex::new(()),
        }
    }

    fn stands(&self) -> Stands {
        *held(&self.stands)
    }

    fn set(&self, open: Result<(), Trouble>, nth: u64) {
        *held(&self.stands) = Stands {
            open,
            nth,
            renew_at: Instant::now() + pause(open),
        };
    }

    /// How it stands, once it is open and its word recent: whoever finds it due
    /// renews it, and the others go on with it as it is, if it is.
    fn ready(&self, door: &impl Door) -> Stands {
        let stands = self.stands();
        if Instant::now() < stands.renew_at {
            return stands;
        }
        let turn = match self.renewing.try_lock() {
            Ok(turn) => turn,
            Err(_) if stands.open.is_ok() => return stands,
            Err(_) => held(&self.renewing),
        };
        // A renewal that got no answer leaves a session that still stands; the
        // gateway itself says when Central's word on it is too old.
        self.renew(door, stands, &turn, |open| match open {
            Err(Trouble::Unreachable | Trouble::Busy) => stands.open,
            open => open,
        })
    }

    /// Renews it, unless somebody has since it stood like `stood`.
    fn renew(
        &self,
        door: &impl Door,
        stood: Stands,
        _turn: &MutexGuard<'_, ()>,
        comes_to: impl FnOnce(Result<(), Trouble>) -> Result<(), Trouble>,
    ) -> Stands {
        if self.stands().nth == stood.nth {
            self.set(comes_to(door.renew()), stood.nth + 1);
        }
        self.stands()
    }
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

/// Carries out the orders, and keeps the session until nobody can give one.
fn act(door: &impl Door, session: &Session, asked: &mpsc::Receiver<Ask>, say: &mpsc::Sender<Said>) {
    loop {
        session.ready(door);
        // A reader may have found it gone meanwhile and moved its next time.
        let wait = session
            .stands()
            .renew_at
            .saturating_duration_since(Instant::now())
            .min(RENEW_AGAIN);
        let ask = match asked.recv_timeout(wait) {
            Ok(ask) => ask,
            Err(mpsc::RecvTimeoutError::Timeout) => continue,
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        };
        // Nobody may be left to hear it: a followed table outlives the page.
        let _ = match ask {
            Ask::Read { wanted, since } => {
                let read = answered(door, session, &wanted, since);
                say.send(Said::Read(wanted, read))
            }
            Ask::Do(deed) => {
                let done = match &deed {
                    Deed::Close { game, reason } => {
                        asked_of(door, session, |door| door.end(game, reason))
                    }
                    Deed::Gateway(order) => asked_of(door, session, |door| door.order(order)),
                    Deed::Central(change) => match changed(door, change.clone()) {
                        Ok(Some(receipt)) => {
                            let _ = say.send(Said::Receipt(receipt));
                            continue;
                        }
                        result => result.map(drop),
                    },
                };
                say.send(Said::Done(done))
            }
            Ask::Follow { game } => {
                let ticket = asked_of(door, session, |door| door.follow(&game));
                say.send(Said::Followed(game, ticket))
            }
            Ask::Ticket { game, give } => {
                give(match asked_of(door, session, |door| door.follow(&game)) {
                    Ok(following) => TicketAnswer::Ticket(following.ticket.as_str().to_owned()),
                    Err(Trouble::RightEnded) => TicketAnswer::Unauthorized,
                    Err(trouble) => TicketAnswer::Failed(format!("{trouble:?}")),
                });
                Ok(())
            }
        };
    }
    door.leave();
}

/// The answer to `wanted`, from whoever knows it.
fn answered(
    door: &impl Door,
    session: &Session,
    wanted: &Wanted,
    since: Option<u64>,
) -> Result<Answered, Trouble> {
    match wanted.side() {
        Side::Gateway => asked_of(door, session, |door| read(door, wanted, since)),
        // Central needs no session here, and says nothing about it.
        Side::Central => of_central(door, wanted),
    }
}

/// Asks the gateway for something, and once more after a word of this moment
/// where it takes the session no more: it ended there, or Central's word on it
/// grew old while the machine slept, or another thread renewed it just now. A
/// session refused with a new word too is over: `session` says so, and what is
/// asked for next is answered here instead of there.
fn asked_of<D: Door, T>(
    door: &D,
    session: &Session,
    ask: impl Fn(&D) -> Result<T, Trouble>,
) -> Result<T, Trouble> {
    let stood = session.ready(door);
    stood.open?;
    let answer = ask(door);
    if !matches!(answer, Err(Trouble::RightEnded)) {
        return answer;
    }
    let turn = held(&session.renewing);
    let stood = session.renew(door, stood, &turn, |open| open);
    drop(turn);
    stood.open?;
    let answer = ask(door);
    if matches!(answer, Err(Trouble::RightEnded)) && session.stands().nth == stood.nth {
        session.set(Err(Trouble::RightEnded), stood.nth);
    }
    answer
}

/// What the gateway says.
fn read(door: &impl Door, wanted: &Wanted, since: Option<u64>) -> Result<Answered, Trouble> {
    fn from<T: serde::de::DeserializeOwned>(
        answer: Result<Vec<u8>, Refusal>,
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
            if matches!(ask, client::Ask::Attachment { .. }) {
                return baylee_client_core::manage::desk::attachment::download(&ask, |request| {
                    door.central(request).map_err(at_central)
                })
                .map(Answered::File);
            }
            let answer = door.central(ask).map_err(at_central)?;
            asked.read(answer)
        }
        _ => Err(Trouble::Missing),
    }
}

fn changed(door: &impl Door, change: client::Change) -> Result<Option<serde_json::Value>, Trouble> {
    match door.change(change) {
        Ok(reply) if client::prove_again(&reply) => Err(Trouble::Password),
        Ok(reply) if reply["answer"] == "done" => Ok(None),
        Ok(reply) => Ok(Some(reply)),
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
    use std::sync::Barrier;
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
        /// What every other read comes to.
        fails: Option<Refusal>,
        ends: Option<Trouble>,
        ordered: Arc<AtomicU32>,
        /// What a question of the newer pages comes to.
        lacks: Option<Refusal>,
        /// What Central says.
        central: Option<Error>,
        /// It wants the password before a change.
        password: bool,
        /// A sum and Central answer only when they are told to.
        waits: Option<Arc<Mutex<mpsc::Receiver<()>>>>,
        /// So many reads are refused at one moment.
        together: Option<Arc<Barrier>>,
    }

    impl Pretend {
        fn wait(&self) {
            if let Some(waits) = &self.waits {
                let _ = held(waits).recv();
            }
        }
    }

    impl Door for Pretend {
        fn renew(&self) -> Result<(), Trouble> {
            let nth = self.renewed.fetch_add(1, Ordering::SeqCst);
            match self.over {
                Some(over) if nth >= over => Err(Trouble::RightEnded),
                _ => Ok(()),
            }
        }
        fn read(&self, reading: Reading<'_>) -> Result<Vec<u8>, Refusal> {
            let nth = self.read.fetch_add(1, Ordering::SeqCst);
            if self.forgets.contains(&nth) {
                if let Some(together) = &self.together {
                    together.wait();
                }
                return Err(Refusal::Session);
            }
            let answer = match reading {
                Reading::Overview => r#"{"role":"gateway","stats":{}}"#,
                _ => "{}",
            };
            self.fails.map_or_else(|| Ok(answer.into()), Err)
        }
        fn question(&self, _: &Question) -> Result<Vec<u8>, Refusal> {
            self.wait();
            let answer = made_up::STATISTICS.as_bytes().to_vec();
            self.lacks.map_or(Ok(answer), Err)
        }
        fn gateways(&self) -> Result<Vec<ListedGateway>, Error> {
            Err(Error::Rejected)
        }
        fn central(&self, _: client::Ask) -> Result<serde_json::Value, Error> {
            self.wait();
            let answer = serde_json::from_str(made_up::central::OVERVIEW).expect("JSON");
            self.central.map_or(Ok(answer), Err)
        }
        fn change(&self, _: client::Change) -> Result<serde_json::Value, Error> {
            self.central.map_or(
                Ok(serde_json::json!({"answer": if self.password {"prove_again"} else {"done"}})),
                Err,
            )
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
        fn leave(&self) {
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
            (Refusal::Conflict, Trouble::Unreachable),
            (Refusal::Unfit, Trouble::Unreachable),
            (Refusal::Missing, Trouble::Unreachable),
            (Refusal::Unavailable, Trouble::Unreachable),
            (Refusal::Unproven, Trouble::Unreachable),
            (Refusal::Failed, Trouble::Failed),
            (Refusal::Busy, Trouble::Busy),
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
        let table = worker.acts();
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

    /// A game that is still being played is no gateway without an answer.
    #[test]
    fn the_decks_of_a_running_game_are_said_to_come_later() {
        let door = Pretend {
            lacks: Some(Refusal::Conflict),
            ..Pretend::default()
        };
        let mut worker = Worker::start(door).expect("a thread");
        let decks = Wanted::Gateway(Question::GameDecks { game: "g".into() });
        assert!(worker.ask(of(decks)));
        assert!(matches!(
            next(&mut worker),
            Said::Read(_, Err(Trouble::StillPlayed))
        ));
    }

    /// What is slow has queues of its own, and so has what is of this moment.
    #[test]
    fn what_a_page_shows_of_now_waits_for_nothing_else() {
        let decks = Question::GameDecks { game: "g".into() };
        for (wanted, lane) in [
            (Wanted::Live, Lane::Live),
            (Wanted::Metrics, Lane::Live),
            (Wanted::Gateway(Question::Tables), Lane::Live),
            (Wanted::Overview, Lane::Reads),
            (Wanted::Gateway(decks), Lane::Reads),
            (COUNTS, Lane::Sums),
            (CENTRAL, Lane::Central),
        ] {
            assert_eq!(Lane::of(&of(wanted.clone())), lane, "{wanted:?}");
        }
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

    /// A sum the gateway takes long over, and Central when it does not answer,
    /// keep neither the tables nor an order waiting.
    #[test]
    fn nothing_waits_for_a_slow_sum() {
        let (go_on, waits) = mpsc::channel::<()>();
        let door = Pretend {
            waits: Some(Arc::new(Mutex::new(waits))),
            ..Pretend::default()
        };
        let mut worker = Worker::start(door.clone()).expect("a thread");
        assert!(worker.ask(of(COUNTS)));
        assert!(worker.ask(of(CENTRAL)));
        assert!(worker.ask(of(Wanted::Live)));
        assert!(matches!(next(&mut worker), Said::Read(Wanted::Live, Ok(_))));
        assert!(worker.ask(close()));
        assert!(matches!(next(&mut worker), Said::Done(Ok(()))));
        assert!(worker.said().is_none(), "the sum and Central still wait");
        for _ in 0..2 {
            go_on.send(()).expect("somebody waits");
            assert!(matches!(next(&mut worker), Said::Read(_, Ok(_))));
        }
        let renewed = door.renewed.load(Ordering::SeqCst);
        assert_eq!(renewed, 1, "one session for all of them");
    }

    /// Every thread finds the session gone at once, and it is opened again once.
    #[test]
    fn threads_that_lose_the_session_together_open_it_once() {
        let door = Pretend {
            forgets: vec![0, 1],
            together: Some(Arc::new(Barrier::new(2))),
            ..Pretend::default()
        };
        let mut worker = Worker::start(door.clone()).expect("a thread");
        // Each has threads of its own.
        for wanted in [Wanted::Live, Wanted::Overview] {
            assert!(worker.ask(of(wanted)));
        }
        for _ in 0..2 {
            assert!(matches!(next(&mut worker), Said::Read(_, Ok(_))));
        }
        assert_eq!(door.renewed.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn what_is_still_counted_is_no_gateway_without_an_answer() {
        for (lacks, says) in [
            (Refusal::Working, Trouble::Counting),
            (Refusal::Failed, Trouble::Failed),
            (Refusal::Unavailable, Trouble::Unreachable),
        ] {
            let door = Pretend {
                lacks: Some(lacks),
                ..Pretend::default()
            };
            let mut worker = Worker::start(door).expect("a thread");
            assert!(worker.ask(of(COUNTS)));
            let Said::Read(_, Err(trouble)) = next(&mut worker) else {
                panic!("{lacks:?} is no answer");
            };
            assert_eq!(trouble, says);
        }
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
