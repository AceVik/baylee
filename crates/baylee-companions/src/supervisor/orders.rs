//! What an administrator orders of this supervisor ([`crate::order`]).
//!
//! An order is answered when it is read and done a little later (`Pace::heard`),
//! so that the gateway has told whoever gave it before it is stopped. What
//! starts programs anew is a [`Turn`]: it waits like a newer release does and by
//! the same word, [`Stage::Ready`] and [`Says::holds`], so that a gateway counts
//! its games in one way only, takes no new ranked match meanwhile and leaves
//! those it plays to their other host.
//!
//! The file comes from the gateway, which faces the internet. So nothing in it
//! is believed: a version has to be the one this supervisor would name itself,
//! a release one goes back to passes what one that is installed passes, and it
//! counts by the hour here.

use super::{End, Next, Supervisor, blocking};
use crate::fetch::{Failed, Source};
use crate::order::{Answer, Hourly, Order, Refused, Restarts, Taken, What};
use crate::record::Record;
use crate::store::{Held, Store};
use crate::update::{News, unix_now};
use crate::wire::{self, HeldBack, LAUNCHED_VAR, Mode, Says, Stage};
use ed25519_dalek::VerifyingKey;
use semver::Version;
use std::time::{Duration, Instant};

/// So many orders an hour may start programs anew, over a restart too.
const TURNS: Hourly = Hourly(6);
/// So many looks for a newer release.
const LOOKS: Hourly = Hourly(6);
/// So many orders of any kind.
const ORDERS: Hourly = Hourly(30);
/// How long GitHub has to say that a release is still published. The gateway
/// waits a little longer for the answer.
const SAYS_WITHIN: Duration = Duration::from_secs(15);

/// What was ordered and waits for a moment no game would mind.
#[derive(Debug)]
enum Turn {
    Back {
        to: Version,
        /// Its package, held so that nobody removes it; none where it is the
        /// program the operator started.
        _held: Option<Box<Held>>,
    },
    Restart {
        part: Restarts,
        /// When nothing comes of it any more.
        until: Instant,
    },
}

/// The orders of this run.
#[derive(Debug, Default)]
pub(super) struct Orders {
    turn: Option<Turn>,
    /// When the gateway has read the answer to it.
    heard: Option<Instant>,
    /// GitHub is being asked about a release somebody goes back to.
    asks: bool,
    looks: Vec<u64>,
    all: Vec<u64>,
}

impl Orders {
    /// Whether something waits for its moment.
    pub(super) const fn waits(&self) -> bool {
        self.turn.is_some()
    }

    /// Whether that is a way back, which no game holds up for ever.
    pub(super) const fn goes_back(&self) -> bool {
        matches!(self.turn, Some(Turn::Back { .. }))
    }
}

impl Supervisor {
    /// Reads the order that lies there, and answers it.
    pub(super) async fn takes_an_order(&mut self) {
        let Order { id, what } = match Order::take(self.run.path()) {
            Taken::None => return,
            Taken::Broken => {
                tracing::warn!("what lay where orders are put is no order, and is dropped");
                return;
            }
            Taken::Order(order) => order,
        };
        tracing::info!("an administrator orders: {what:?}");
        let came = if ORDERS.takes(&mut self.orders.all, unix_now()) {
            match what {
                What::Look => self.looks_now(),
                What::Install { version } => self.installs(&version),
                What::Hold { version } => self.holds_back(&version),
                What::Back { version } => match self.asks_about(id.clone(), version) {
                    // Answered when GitHub has.
                    Ok(()) => return,
                    Err(why) => Err(why),
                },
                What::Restart { part } => self.starts_anew(part),
                What::Backup => Err(Refused::Unknown),
            }
        } else {
            Err(Refused::Often)
        };
        self.answers(id, came);
        self.judge();
        self.tell().await;
    }

    fn answers(&self, id: String, came: Result<(), Refused>) {
        let refused = came.err();
        if let Some(why) = refused {
            tracing::warn!("that is not done: {why:?}");
        }
        if let Err(e) = (Answer { id, refused }).put(self.run.path()) {
            tracing::error!("an order could not be answered: {e}");
        }
    }

    /// Whether the operator leaves updates to an administrator, and somebody
    /// looks for them.
    fn ours_to_say(&self) -> Result<(), Refused> {
        if self.errand.is_none() {
            Err(Refused::Off)
        } else if self.setup.fixed_mode().is_some() {
            Err(Refused::Operator)
        } else {
            Ok(())
        }
    }

    fn looks_now(&mut self) -> Result<(), Refused> {
        let errand = self.errand.as_ref().ok_or(Refused::Off)?;
        if self.told.update.mode == Mode::Off {
            return Err(Refused::Off);
        }
        if !LOOKS.takes(&mut self.orders.looks, unix_now()) {
            return Err(Refused::Often);
        }
        errand.wake.notify_one();
        Ok(())
    }

    fn installs(&mut self, version: &Version) -> Result<(), Refused> {
        self.ours_to_say()?;
        let update = &self.told.update;
        let name = version.to_string();
        if update.mode == Mode::Off {
            return Err(Refused::Off);
        }
        if !update.package {
            return Err(Refused::Built);
        }
        if update.available.as_ref() != Some(&name) {
            return Err(Refused::Unknown);
        }
        if self.record.is_bad(&name) && !self.record.held.contains_key(&name) {
            return Err(Refused::Failed);
        }
        if self.orders.goes_back() || self.orders.asks {
            return Err(Refused::Busy);
        }
        self.notes_a_turn(|record| record.wants(&name))?;
        if let Some(errand) = &self.errand {
            errand.wake.notify_one();
        }
        Ok(())
    }

    fn holds_back(&mut self, version: &Version) -> Result<(), Refused> {
        if matches!(&self.orders.turn, Some(Turn::Back { to, .. }) if to == version) {
            tracing::info!("nobody goes back to release {version}");
            self.drops_the_turn();
            return Ok(());
        }
        self.ours_to_say()?;
        let name = version.to_string();
        if self.told.update.available.as_ref() != Some(&name) {
            return Err(Refused::Unknown);
        }
        self.notes(|record| record.hold(&name, unix_now()))
    }

    /// The release one goes back to from here.
    fn back(&self) -> Result<Version, Refused> {
        self.setup.text(LAUNCHED_VAR).ok_or(Refused::Unknown)?;
        let to = self.record.back(&self.setup.version)?;
        let launcher = self.setup.launcher();
        if launcher.as_ref() == Some(&to) {
            return Ok(to);
        }
        // Any other is started from its package, and by a program that starts
        // nothing older than itself, and nothing at all with updates off.
        if self.told.update.mode == Mode::Off {
            return Err(Refused::Off);
        }
        let here = self
            .store
            .as_ref()
            .is_some_and(|store| store.has(&to.to_string()));
        if !here || launcher.is_some_and(|launcher| to < launcher) {
            return Err(Refused::Gone);
        }
        Ok(to)
    }

    /// Whether somebody may go back to `version` now.
    fn may_go_back(&self, version: &Version) -> Result<(), Refused> {
        self.ours_to_say()?;
        if self.back()? != *version {
            return Err(Refused::Unknown);
        }
        // A release that is here goes in at the next moment without a game:
        // it is held back first.
        let waits = matches!(self.next, Some(Next::Release { .. }))
            && matches!(self.told.update.stage, Stage::Ready | Stage::Asks);
        if waits || self.orders.waits() || self.rises.is_some() {
            return Err(Refused::Busy);
        }
        Ok(())
    }

    /// Asks GitHub whether `to` is still published and is what is here. A
    /// release that was withdrawn is gone back to by nobody, and none is while
    /// that cannot be known.
    fn asks_about(&mut self, id: String, to: Version) -> Result<(), Refused> {
        self.may_go_back(&to)?;
        if self.orders.asks {
            return Err(Refused::Busy);
        }
        let errand = self.errand.clone().ok_or(Refused::Off)?;
        self.orders.asks = true;
        let own = self.setup.launcher().as_ref() == Some(&to);
        let keys = self.setup.launcher_keys();
        tokio::spawn(async move {
            let (setup, store, version) = (errand.setup.clone(), errand.store.clone(), to.clone());
            let looked =
                blocking(move || still_good(&setup.source, &store, &version, own, keys.as_deref()));
            let came = tokio::time::timeout(SAYS_WITHIN, looked)
                .await
                .unwrap_or(Err(Refused::Unreachable));
            let _ = errand.news.send(News::Back { id, to, came }).await;
        });
        Ok(())
    }

    /// GitHub has answered what [`Self::asks_about`] asked.
    pub(super) fn goes_back_to(
        &mut self,
        id: String,
        to: Version,
        came: Result<Option<Box<Held>>, Refused>,
    ) {
        self.orders.asks = false;
        let came = came.and_then(|held| {
            // Something else may have come meanwhile.
            self.may_go_back(&to)?;
            self.notes_a_turn(|_| {})?;
            self.takes_its_turn(Turn::Back { to, _held: held });
            Ok(())
        });
        self.answers(id, came);
        self.judge();
    }

    fn starts_anew(&mut self, part: Restarts) -> Result<(), Refused> {
        // Both start everything anew themselves.
        let release = matches!(self.next, Some(Next::Release { .. }))
            && self.told.update.stage == Stage::Ready;
        if release || self.orders.waits() || self.orders.asks || self.rises.is_some() {
            return Err(Refused::Busy);
        }
        self.notes_a_turn(|_| {})?;
        self.takes_its_turn(Turn::Restart {
            part,
            until: Instant::now() + self.setup.pace.restart_waits,
        });
        Ok(())
    }

    fn takes_its_turn(&mut self, turn: Turn) {
        self.orders.turn = Some(turn);
        self.orders.heard = Some(Instant::now() + self.setup.pace.heard);
    }

    /// Writes down what `change` makes of the record, or leaves it as it was.
    fn notes(&mut self, change: impl FnOnce(&mut Record)) -> Result<(), Refused> {
        let before = self.record.clone();
        change(&mut self.record);
        // Without a directory of its own it is kept for this run.
        if self.state.is_none() || self.write_record() {
            return Ok(());
        }
        self.record = before;
        Err(Refused::Disk)
    }

    /// The same for an order that starts programs anew, which is counted.
    fn notes_a_turn(&mut self, change: impl FnOnce(&mut Record)) -> Result<(), Refused> {
        let mut turns = self.record.turns.clone();
        if !TURNS.takes(&mut turns, unix_now()) {
            return Err(Refused::Often);
        }
        self.notes(|record| {
            record.turns = turns;
            change(record);
        })
    }

    fn drops_the_turn(&mut self) {
        self.orders.turn = None;
        self.told.update.stage = Stage::Idle;
    }

    /// A release that goes in starts everything anew: nobody waits for the
    /// restart of a part any more.
    pub(super) fn goes_in_instead(&mut self) {
        if matches!(self.orders.turn, Some(Turn::Restart { .. })) {
            tracing::info!("the newer release starts everything anew, so no part is by itself");
            self.orders.turn = None;
        }
    }

    /// Puts what was ordered into what the gateway and the page are told.
    pub(super) fn shows_orders(&mut self) {
        let back = self.back().ok().map(|to| to.to_string());
        let held = self.record.held_back(&self.setup.version);
        let update = &mut self.told.update;
        update.back = back;
        // One that a newer one has overtaken holds nothing up.
        update.held = held
            .map(|(version, since)| (version.to_string(), since))
            .filter(|(version, _)| update.available.as_ref().is_none_or(|out| out == version))
            .map(|(version, since)| HeldBack { version, since });
        update.turn = self.orders.turn.as_ref().map(|turn| match turn {
            Turn::Back { to, .. } => wire::Turn::Back {
                version: to.to_string(),
            },
            Turn::Restart { part, .. } => wire::Turn::Restart { part: *part },
        });
        if update.turn.is_some() {
            update.stage = Stage::Ready;
        }
    }

    /// Does what waits, once the gateway says that no game would mind; a way
    /// back also when it has waited as long as a release would.
    pub(super) async fn has_its_turn(
        &mut self,
        says: &Says,
        stop: std::pin::Pin<&mut impl Future<Output = ()>>,
    ) -> Option<End> {
        let overdue =
            self.orders.goes_back() && self.patience.is_some_and(|it| Instant::now() >= it.ends);
        // A word from before it knew that something waits is no answer.
        let free = says.ok && says.ready && (says.holds.is_none() || overdue);
        let heard = self.orders.heard.is_none_or(|at| Instant::now() >= at);
        if !free || !heard || self.rises.is_some() {
            if let Some(Turn::Restart { part, until }) = self.orders.turn
                && Instant::now() >= until
            {
                let part = match part {
                    Restarts::Agent => "agent",
                    Restarts::Gateway => "gateway",
                };
                let said =
                    format!("the {part} was not started anew: there was a game all the time");
                tracing::warn!("{said}");
                self.told.update.came(said, None, false);
                self.drops_the_turn();
                self.judge();
                self.tell().await;
            }
            return None;
        }
        match self.orders.turn.take()? {
            Turn::Back { to, .. } => {
                if let Some(why) = &says.holds {
                    tracing::warn!("the way back has waited long enough: {why}");
                }
                tracing::info!("back from release {} to {to}", self.setup.version);
                let mut record = self.record.clone();
                record.goes_back(&self.setup.version, &to, unix_now());
                self.gives_way(record).await
            }
            Turn::Restart { part, .. } => match self.next.take() {
                // Which puts both anew by itself.
                Some(Next::Engines(set)) => {
                    self.told.update.stage = Stage::Idle;
                    self.shows_orders();
                    self.switch(*set, stop).await
                }
                next => {
                    self.next = next;
                    self.restarts(part).await
                }
            },
        }
    }

    async fn restarts(&mut self, part: Restarts) -> Option<End> {
        tracing::info!("the {part:?} is started anew, as ordered");
        self.told.update.stage = Stage::Idle;
        // The gateway first, which stores its games.
        self.stop_gateway().await;
        if part == Restarts::Agent {
            self.stop_agent().await;
            // Checked again, like one that ended by itself.
            self.stale = true;
            self.pause = self.setup.pace.again;
            self.due = Instant::now();
        }
        if let Err(e) = self.start_gateway() {
            tracing::error!("the gateway does not start again: {e}");
            return Some(End::Gateway(1));
        }
        self.row(None);
        self.judge();
        self.tell().await;
        None
    }
}

/// The package of `to`, where it is still published and is, signature and
/// all, what is here; nothing where it is the operator's `own` program.
fn still_good(
    source: &Source,
    store: &Store,
    to: &Version,
    own: bool,
    launcher: Option<&[VerifyingKey]>,
) -> Result<Option<Box<Held>>, Refused> {
    let version = to.to_string();
    let signed = source.signed(store, &version).map_err(|why| {
        tracing::warn!("release {version}: {why}");
        match why {
            Failed::NotThere => Refused::Withdrawn,
            Failed::Network(_) => Refused::Unreachable,
            Failed::Disk(_) => Refused::Disk,
            Failed::Refused(_) | Failed::Before => Refused::Gone,
        }
    })?;
    if own {
        return Ok(None);
    }
    let held = store.taken(&version).map_err(|_| Refused::Gone)?;
    if held.is_of(&signed) && launcher.is_none_or(|keys| held.signed_by(keys)) {
        Ok(Some(Box::new(held)))
    } else {
        Err(Refused::Gone)
    }
}
