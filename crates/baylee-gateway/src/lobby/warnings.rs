//! A casual deck may be off format and still play. Resolve a deck once when
//! selected and keep the result with its chair, outside the engine and records.
//! Never evaluate an opponent's private deck against a host-written blacklist
//! for the public warning. That would let a host query every card in the deck.

use super::{Lobby, LobbyGame, LobbySeat, LobbyState, SeatKind, giant};
use crate::Shared;
use crate::store::Deck;
use baylee_cards::decks::LoadedDeck;
use baylee_cards::formats::{self, FREEFORM, PoolFacts, Rules};
use baylee_cardtext::{DeckWarning, HiddenViolation, Problem};
use baylee_core::preset::RoomSetup;
use parking_lot::Mutex;
use std::collections::HashSet;
use std::sync::{Arc, Weak};

/// How many formats' answers a deck keeps: a few megabytes at the largest
/// table a room may hold.
const KEPT: usize = 4;

/// A deck and what was found against it, by the format it was asked about: a
/// host may go back and forth between two, and each asks every deck of the
/// table. Shared, so that it can be asked beside the lobby ([`Ahead`]) and
/// answered from here under its lock.
#[derive(Debug)]
struct Verdicts {
    deck: Arc<LoadedDeck>,
    formats: Mutex<Vec<Verdict>>,
    giants: Mutex<Vec<giant::Alone>>,
}

#[derive(Debug)]
struct Verdict {
    format: String,
    catalog: Option<Weak<PoolFacts>>,
    warning: Option<DeckWarning>,
}

impl Verdicts {
    /// What is against the deck in `format`.
    fn against(&self, format: &str, facts: Option<&Arc<PoolFacts>>) -> Option<DeckWarning> {
        let kept = self.formats.lock();
        let known =
            |one: &&Verdict| one.format == format && same_catalog(one.catalog.as_ref(), facts);
        if let Some(verdict) = kept.iter().find(known) {
            return verdict.warning.clone();
        }
        drop(kept);
        #[cfg(test)]
        VALIDATED.with(|count| count.set(count.get() + 1));
        let report = formats::validate_loaded(
            &self.deck,
            Rules {
                format,
                facts: facts.map(AsRef::as_ref),
                list: None,
            },
        );
        let warning = DeckWarning::from_report(format, report);
        let mut kept = self.formats.lock();
        kept.retain(|one| one.format != format);
        keep(
            &mut kept,
            Verdict {
                format: format.to_owned(),
                catalog: facts.map(Arc::downgrade),
                warning: warning.clone(),
            },
        );
        warning
    }

    /// What a Two-Headed Giant table has against the deck alone.
    fn alone(&self, format: &str, sixty: bool) -> giant::Alone {
        let kept = self.giants.lock();
        if let Some(alone) = kept.iter().find(|alone| alone.is_for(format, sixty)) {
            return alone.clone();
        }
        drop(kept);
        let alone = giant::Alone::of(&self.deck, format, sixty);
        keep(&mut self.giants.lock(), alone.clone());
        alone
    }

    /// Whether all that a table with these terms asks is kept.
    fn knows(&self, terms: &Terms, declared: &str, facts: Option<&Arc<PoolFacts>>) -> bool {
        let format = seat_format(terms.table_format(), declared, terms.giant);
        let known =
            |one: &Verdict| one.format == format && same_catalog(one.catalog.as_ref(), facts);
        self.formats.lock().iter().any(known)
            && (!terms.giant
                || self
                    .giants
                    .lock()
                    .iter()
                    .any(|alone| alone.is_for(format, terms.sixty)))
    }

    /// Asks all that a table with these terms asks of the deck.
    fn judge(&self, terms: &Terms, declared: &str, facts: Option<&Arc<PoolFacts>>) {
        let format = seat_format(terms.table_format(), declared, terms.giant);
        self.against(format, facts);
        if terms.giant {
            self.alone(format, terms.sixty);
        }
    }
}

#[cfg(test)]
thread_local! {
    /// How often a deck was held to a format's or a list's rules here.
    pub(crate) static VALIDATED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

fn keep<T>(kept: &mut Vec<T>, one: T) {
    if kept.len() >= KEPT {
        kept.remove(0);
    }
    kept.push(one);
}

/// Whether an answer was given by this snapshot of the catalog.
fn same_catalog(by: Option<&Weak<PoolFacts>>, facts: Option<&Arc<PoolFacts>>) -> bool {
    by.map(Weak::as_ptr) == facts.map(Arc::as_ptr)
}

/// What decides which format's rules the decks of a table are read by.
#[derive(Clone, Debug)]
pub(crate) struct Terms {
    /// The format the table says it plays.
    pub(crate) format: Option<String>,
    /// The format of the host's own deck, for a table that goes by it.
    pub(crate) host_format: Option<String>,
    by_host: bool,
    giant: bool,
    sixty: bool,
}

impl Terms {
    /// The same table under another setup.
    pub(crate) fn set_up(&mut self, setup: &RoomSetup) {
        self.by_host = setup.format.is_host();
        self.giant = setup.two_headed_giant;
        self.sixty = setup.starting_life == 60;
    }

    fn table_format(&self) -> Option<&str> {
        let host = self.host_format.as_deref().filter(|_| self.by_host);
        table_format(self.format.as_deref(), host, self.giant, self.sixty)
    }
}

/// The one format every deck of a table is read by, if there is one: what the
/// host said, else what the host's own deck plays where the table goes by it.
fn table_format<'a>(
    format: Option<&'a str>,
    host: Option<&'a str>,
    giant: bool,
    sixty: bool,
) -> Option<&'a str> {
    let format = format.or_else(|| host.filter(|&format| format != FREEFORM));
    if giant {
        if sixty {
            return Some("commander");
        }
        if format == Some("commander") {
            return Some(FREEFORM);
        }
    }
    format
}

/// A waiting table's decks, taken under the lobby's lock to be judged beside
/// it ([`LobbyGame::ahead`]): a change of the format or the list asks up to
/// 96 of them, and no other room waits for that. What was worked out stays
/// with each deck, so the change itself only looks it up; a deck that came
/// meanwhile is judged there and then.
pub(crate) struct Ahead {
    /// The table's terms, for the caller to change to what they will be.
    pub(crate) terms: Terms,
    decks: Vec<(Arc<Verdicts>, String)>,
}

impl Ahead {
    pub(crate) fn judge(&self, facts: Option<&Arc<PoolFacts>>) {
        for (deck, declared) in &self.decks {
            deck.judge(&self.terms, declared, facts);
        }
    }

    /// Whether [`Self::judge`] has nothing left to work out.
    fn known(&self, facts: Option<&Arc<PoolFacts>>) -> bool {
        let known =
            |(deck, declared): &(Arc<Verdicts>, String)| deck.knows(&self.terms, declared, facts);
        self.decks.iter().all(known)
    }

    /// The decks themselves, for a list to be held against them.
    pub(crate) fn decks(&self) -> impl Iterator<Item = &Arc<LoadedDeck>> {
        self.decks.iter().map(|(deck, _)| &deck.deck)
    }
}

#[derive(Clone, Debug)]
pub(crate) struct Review {
    deck: Arc<Verdicts>,
    /// Only the deck's own format or a format its player submitted or
    /// confirmed may name cards to other players.
    confirmed: Option<(String, bool)>,
    checked_format: String,
    /// The catalog cache owns each immutable snapshot. A waiting room
    /// must never keep obsolete catalog data alive across ingests.
    catalog: Option<Weak<PoolFacts>>,
    warning: Option<DeckWarning>,
    list_problems: Vec<Problem>,
    /// What a Two-Headed Giant partner may not bring too.
    unified: giant::Unified,
    /// What such a table has against the deck alone, as it was asked last.
    alone: Option<giant::Alone>,
}

impl LobbySeat {
    /// Every deck the chair may play, beside its check: the chair's one, the
    /// house's where it has none (that deck has no row), or every one of its
    /// set.
    pub(super) fn reviewed(&self) -> impl Iterator<Item = (Option<&Deck>, &Review)> {
        let one = self
            .review
            .iter()
            .filter(|_| self.pool.is_empty())
            .map(|review| (self.deck.as_ref(), review.as_ref()));
        let set = self
            .pool
            .iter()
            .filter_map(|one| Some((Some(&*one.deck), one.review.as_deref()?)));
        one.chain(set)
    }

    /// Holds every deck the host or its player gave the chair up to a list
    /// (`held` answers what it finds) and remembers it. Strict list failures
    /// are private even when the owner edits a list after a deck was
    /// submitted. Keep them out of the shared report.
    pub(crate) fn mark_list(&mut self, held: impl Fn(&Arc<LoadedDeck>) -> Vec<Problem>) {
        self.off_list = false;
        let one = self.review.iter_mut().filter(|_| self.deck.is_some());
        let set = self.pool.iter_mut().filter_map(|one| one.review.as_mut());
        for review in one.chain(set) {
            review.list_problems = held(&review.deck.deck);
            self.off_list |= !review.list_problems.is_empty();
        }
    }

    /// Reads the decks that have not been read yet.
    fn resolve(&mut self) {
        for one in &mut self.pool {
            if one.review.is_none() {
                let read = crate::routes::loaded_deck(&one.deck).ok();
                one.review = read.map(|deck| Review::of(Arc::new(deck)));
            }
        }
        if self.review.is_some() || !self.pool.is_empty() {
            return;
        }
        let deck = match &self.deck {
            Some(deck) => crate::routes::loaded_deck(deck).ok(),
            None if self.kind == SeatKind::Ai => crate::routes::house_deck().ok(),
            None => None,
        };
        self.review = deck.map(|deck| Review::of(Arc::new(deck)));
    }
}

impl Review {
    /// The check of a deck that was read and not asked anything yet.
    pub(super) fn of(deck: Arc<LoadedDeck>) -> Box<Self> {
        Box::new(Self {
            unified: giant::Unified::of(&deck),
            deck: Arc::new(Verdicts {
                deck,
                formats: Mutex::default(),
                giants: Mutex::default(),
            }),
            confirmed: None,
            checked_format: String::new(),
            catalog: None,
            warning: None,
            list_problems: Vec::new(),
            alone: None,
        })
    }

    /// The deck as it was read.
    pub(super) fn loaded(&self) -> &Arc<LoadedDeck> {
        &self.deck.deck
    }

    /// [`Verdicts::judge`] for a deck that has no chair yet.
    pub(super) fn judge(&self, terms: &Terms, declared: &str, facts: Option<&Arc<PoolFacts>>) {
        self.deck.judge(terms, declared, facts);
    }

    /// The cards a Two-Headed Giant partner may not bring too.
    pub(super) fn unified(&self) -> &giant::Unified {
        &self.unified
    }

    /// What a Two-Headed Giant table has against the deck alone, if that was
    /// asked for this format and starting life.
    pub(super) fn alone(&self, format: &str, sixty: bool) -> Option<&giant::Alone> {
        self.alone
            .as_ref()
            .filter(|alone| alone.is_for(format, sixty))
    }

    /// Checks the deck against `format` where it was not yet, or where the
    /// catalog moved on since.
    fn check(&mut self, format: &str, facts: Option<&Arc<PoolFacts>>) {
        if self.checked_format == format && same_catalog(self.catalog.as_ref(), facts) {
            return;
        }
        format.clone_into(&mut self.checked_format);
        self.catalog = facts.map(Arc::downgrade);
        self.warning = self.deck.against(format, facts);
    }
}

/// Whether the warnings a table shows are of the format it plays now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Judged {
    Yes,
    /// Its host changed ([`LobbyGame::hand_to`]) and [`catch_up`] is to come.
    No,
}

impl Lobby {
    /// Reviews the decks of every table whose host changed, where that is
    /// only looked up; the others are answered, to be judged beside the
    /// lobby first.
    pub(crate) fn unjudged(&mut self, facts: Option<&Arc<PoolFacts>>) -> Vec<Ahead> {
        let mut open = Vec::new();
        for game in self
            .games
            .values_mut()
            .filter(|game| game.judged == Judged::No)
        {
            let table = game.ahead();
            if table.known(facts) {
                game.judged = Judged::Yes;
                game.review_decks(facts, None);
            } else {
                open.push(table);
            }
        }
        open
    }
}

/// Judges the decks of the tables whose host changed, beside the lobby. A
/// table that changes again meanwhile is asked again, a few times: the next
/// hand-over and the start of a game ask anyway.
pub(crate) async fn catch_up(state: Shared) {
    // One at a time: whoever leaves and joins in a hurry asks for many, and
    // the first does the work of all.
    static ONE: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
    let _one = ONE.lock().await;
    let open = |game: &LobbyGame| game.judged == Judged::No;
    if !state.lobby.lock().games.values().any(open) {
        return;
    }
    let facts = state.pool_table().await;
    for _ in 0..8 {
        let open = state.lobby.lock().unjudged(facts.as_ref());
        if open.is_empty() {
            break;
        }
        let facts = facts.clone();
        let judged = tokio::task::spawn_blocking(move || {
            for table in open {
                table.judge(facts.as_ref());
            }
        });
        if judged.await.is_err() {
            break;
        }
    }
    state.lobby_moved();
}

impl LobbyGame {
    /// What the host's own deck plays.
    fn host_format(&self) -> Option<&str> {
        self.seats
            .iter()
            .find(|s| s.account_id.is_some() && s.account_id == self.host)?
            .deck
            .as_ref()
            .map(|d| d.format.as_str())
    }

    fn warning_format(&self) -> Option<&str> {
        table_format(
            self.format.as_deref(),
            self.host_format().filter(|_| self.setup.format.is_host()),
            self.setup.two_headed_giant,
            self.setup.starting_life == 60,
        )
    }

    /// What decides the rules the table's decks are read by, as it stands.
    pub(crate) fn terms(&self) -> Terms {
        let mut terms = Terms {
            format: self.format.clone(),
            host_format: self.host_format().map(str::to_owned),
            by_host: false,
            giant: false,
            sixty: false,
        };
        terms.set_up(&self.setup);
        terms
    }

    /// The table's decks, to be judged before it changes; none where
    /// [`Self::review_decks`] asks nothing.
    pub(crate) fn ahead(&self) -> Ahead {
        let asked = self.state == LobbyState::Waiting && self.public_in_lobby();
        let seats = self.seats.iter().filter(|_| asked);
        let decks = seats.flat_map(LobbySeat::reviewed).map(|(deck, review)| {
            let declared = deck.map_or("commander", |deck| deck.format.as_str());
            (Arc::clone(&review.deck), declared.to_owned())
        });
        Ahead {
            terms: self.terms(),
            decks: decks.collect(),
        }
    }

    /// Refresh the room when a deck, format or readiness changes. `confirmed`
    /// names the seat whose player just chose a deck or explicitly said ready.
    /// An edited room setting alone never authorizes a new disclosure.
    pub(crate) fn review_decks(
        &mut self,
        facts: Option<&Arc<PoolFacts>>,
        confirmed: Option<usize>,
    ) {
        if self.state != LobbyState::Waiting || !self.public_in_lobby() {
            return;
        }
        let table_format = self.warning_format().map(str::to_owned);
        let giant = self.setup.two_headed_giant;
        let sixty = self.setup.starting_life == 60;
        // Whoever changes something between a hand-over and [`catch_up`]
        // does not work it out under the lock instead: what is known is
        // shown, and of the rest only the deck just chosen is asked, so it
        // has its warning even where no [`catch_up`] came through.
        let unjudged = (self.judged == Judged::No).then(|| self.terms());
        for seat in &mut self.seats {
            seat.resolve();
            let confirmed = confirmed == Some(seat.seat);
            let one = seat.review.iter_mut().map(|review| (&seat.deck, review));
            let check = |deck: Option<&Deck>, review: &mut Review| {
                let declared = deck.map_or("commander", |d| d.format.as_str());
                let format = seat_format(table_format.as_deref(), declared, giant);
                if confirmed {
                    review.confirmed = Some((format.to_owned(), giant));
                }
                if let Some(terms) = &unjudged
                    && !confirmed
                    && !review.deck.knows(terms, declared, facts)
                {
                    return;
                }
                review.check(format, facts);
                if giant && review.alone(format, sixty).is_none() {
                    review.alone = Some(review.deck.alone(format, sixty));
                }
            };
            for (deck, review) in one {
                check(deck.as_ref(), review);
            }
            for one in &mut seat.pool {
                if let Some(review) = &mut one.review {
                    check(Some(&one.deck), review);
                }
            }
        }
    }

    /// Called only for a participant with a claimed chair in this waiting
    /// room. For a set, what any of its decks is warned of, as far as they
    /// are held to one format: the chair may play any of them.
    pub(crate) fn warning_for(&self, seat: &LobbySeat, me: &str) -> Option<DeckWarning> {
        let mut whole: Option<DeckWarning> = None;
        // Twelve decks may have a thousand problems between them, and every
        // listing asks: looked up, not searched for.
        let mut named = HashSet::new();
        for (deck, review) in seat.reviewed() {
            let Some(one) = self.warning_of(seat, deck, review, me) else {
                continue;
            };
            match &mut whole {
                None => {
                    named.extend(one.problems.iter().copied());
                    whole = Some(one);
                }
                Some(warning) if warning.format == one.format => {
                    for reason in one.hidden {
                        hide(warning, reason);
                    }
                    for problem in one.problems {
                        if named.insert(problem) {
                            warning.problems.push(problem);
                        }
                    }
                }
                Some(_) => {}
            }
        }
        whole
    }

    /// What one deck the chair may play is warned of.
    fn warning_of(
        &self,
        seat: &LobbySeat,
        deck: Option<&Deck>,
        review: &Review,
        me: &str,
    ) -> Option<DeckWarning> {
        if seat.kind == SeatKind::Human
            && seat.account_id.is_some()
            && seat.seat_token_hash.is_none()
        {
            // A rematch reservation can contain a newer, unconfirmed deck.
            return None;
        }
        let owner = seat.account_id.as_deref() == Some(me)
            || (seat.account_id.is_none() && deck.is_some_and(|d| d.account_id == me))
            || (seat.kind == SeatKind::Ai && deck.is_none() && self.hosted_by(me));
        let declared = deck.map_or("commander", |d| d.format.as_str());
        let format = seat_format(self.warning_format(), declared, self.setup.two_headed_giant);
        // The house's own deck, and one of the shared shelf, is nobody's
        // secret: every player reads its list (`GET /decks/shared`).
        let house = deck.map_or(seat.kind == SeatKind::Ai, |d| d.account_id.is_empty());
        let confirmed = review.confirmed.as_ref().filter(|(key, _)| key == format);
        let shared = owner || house || format == declared || confirmed.is_some();
        let variant_shared = owner || house || confirmed.is_some_and(|(_, giant)| *giant);
        let mut warning = review
            .warning
            .as_ref()
            .filter(|w| w.format == format)
            .cloned();
        if !shared && let Some(report) = &mut warning {
            let problems = std::mem::take(&mut report.problems);
            merge(&mut warning, format, problems, false);
        }
        merge(
            &mut warning,
            format,
            self.team_problems(seat.seat, review, format),
            variant_shared,
        );
        if seat.off_list {
            if owner {
                merge(
                    &mut warning,
                    format,
                    review.list_problems.iter().copied(),
                    true,
                );
            } else {
                // This states only the already visible off_list bit, regardless
                // of how many cards or which restrictions caused it.
                ensure(&mut warning, format)
                    .hidden
                    .push(HiddenViolation::RoomList);
            }
        }
        warning
    }
}

fn seat_format<'a>(table: Option<&'a str>, declared: &'a str, giant: bool) -> &'a str {
    match table {
        None if giant && declared == "commander" => FREEFORM,
        _ => table.unwrap_or(declared),
    }
}

fn ensure<'a>(warning: &'a mut Option<DeckWarning>, format: &str) -> &'a mut DeckWarning {
    warning.get_or_insert_with(|| DeckWarning {
        format: format.to_owned(),
        ..DeckWarning::default()
    })
}

fn merge(
    warning: &mut Option<DeckWarning>,
    format: &str,
    extra: impl IntoIterator<Item = Problem>,
    show_cards: bool,
) {
    for problem in extra {
        let report = ensure(warning, format);
        if !show_cards && let Some(reason) = category(problem) {
            hide(report, reason);
            continue;
        }
        if !report.problems.contains(&problem) {
            report.problems.push(problem);
        }
    }
}

/// Names a category of what is wrong, once. Neither the number of cards nor
/// their ordering by registry index should be inferable from a host's format
/// change.
fn hide(report: &mut DeckWarning, reason: HiddenViolation) {
    if let Err(at) = report.hidden.binary_search(&reason) {
        report.hidden.insert(at, reason);
    }
}

/// Shape and team issues without card identities need no redaction.
fn category(problem: Problem) -> Option<HiddenViolation> {
    Some(match problem {
        Problem::Banned { .. } => HiddenViolation::Banned,
        Problem::Restricted { .. } => HiddenViolation::Restricted,
        Problem::NotLegal { .. } | Problem::UnknownCard { .. } => HiddenViolation::NotLegal,
        Problem::TooManyCopies { .. } => HiddenViolation::TooManyCopies,
        Problem::OutsideIdentity { .. } => HiddenViolation::OutsideIdentity,
        Problem::NotALeader { .. } | Problem::CannotLeadTogether { .. } => HiddenViolation::Leader,
        Problem::ListBanned { .. }
        | Problem::ListBannedAsCommander { .. }
        | Problem::ListRestricted { .. } => HiddenViolation::RoomList,
        Problem::TooFew { .. }
        | Problem::WrongSize { .. }
        | Problem::SideboardTooBig { .. }
        | Problem::Leaders { .. }
        | Problem::LeadersNotTaken
        | Problem::TeamOverlap => return None,
    })
}
