//! A casual deck may be off format and still play. Resolve a deck once when
//! selected and keep the result with its chair, outside the engine and records.
//! Never evaluate an opponent's private deck against a host-written blacklist
//! for the public warning. That would let a host query every card in the deck.
//!
//! What a table that keeps its rules turns a deck away with is worked out here
//! as well, so that the icon at a chair and the refusal at a door agree.

use super::rules::{ByBans, Hold, Terms};
use super::{Lobby, LobbyGame, LobbySeat, LobbyState, SeatKind, giant};
use crate::Shared;
use crate::store::Deck;
use baylee_cards::decks::LoadedDeck;
use baylee_cards::formats::{self, DeckSize, ListRules, PoolFacts, Report, Rules};
use baylee_cardtext::{DeckWarning, HiddenViolation, Problem};
use parking_lot::Mutex;
use std::collections::HashSet;
use std::sync::{Arc, OnceLock, Weak};

/// How many answers a deck keeps: a few megabytes at the largest table a room
/// may hold.
const KEPT: usize = 4;

/// A deck and what was found against it, by the format and the bans it was
/// asked about: a host may go back and forth between two, and each asks every
/// deck of the table. Shared, so that it can be asked beside the lobby
/// ([`Ahead`]) and answered from here under its lock.
#[derive(Debug)]
struct Verdicts {
    deck: Arc<LoadedDeck>,
    emperor: OnceLock<bool>,
    found: Mutex<Vec<Verdict>>,
    giants: Mutex<Vec<giant::Alone>>,
}

#[derive(Debug)]
struct Verdict {
    format: String,
    by: ByBans,
    catalog: Option<Weak<PoolFacts>>,
    found: Found,
}

impl Verdict {
    fn is_for(&self, format: &str, by: ByBans, facts: Option<&Arc<PoolFacts>>) -> bool {
        self.format == format && self.by == by && same_catalog(self.catalog.as_ref(), facts)
    }
}

/// What a deck was found to break.
#[derive(Clone, Debug, Default)]
pub(crate) struct Found {
    /// What everybody at the table may be told in some form. Of a list its
    /// host wrote there is nothing in it.
    warning: Option<DeckWarning>,
    /// What a table that keeps its rules turns the deck away with.
    pub(crate) refused: Vec<Problem>,
    /// Whether `refused` was worked out from a list its host wrote, so that
    /// `warning` does not say it.
    private: bool,
}

impl Found {
    /// Holds a deck to `format` under `hold`.
    pub(crate) fn of(
        deck: &LoadedDeck,
        format: &str,
        hold: Hold<'_>,
        facts: Option<&Arc<PoolFacts>>,
    ) -> Self {
        let report = |list: Option<&ListRules>| {
            #[cfg(test)]
            VALIDATED.with(|count| count.set(count.get() + 1));
            let facts = facts.map(AsRef::as_ref);
            let rules = Rules {
                format,
                facts,
                list,
            };
            formats::validate_loaded(deck, rules)
        };
        let unbanned = ListRules::default();
        let (open, held) = match hold {
            Hold::Format(None) => (report(None), None),
            Hold::Format(Some(list)) => {
                let held = report(Some(&*list.rules));
                (in_the_formats_words(&held), Some(held.problems))
            }
            Hold::None => (report(Some(&unbanned)), None),
            Hold::List(list) if !hold.private() => (report(Some(&*list.rules)), None),
            Hold::List(list) => (
                report(Some(&unbanned)),
                Some(report(Some(&*list.rules)).problems),
            ),
        };
        Self {
            refused: held.unwrap_or_else(|| open.problems.clone()),
            warning: DeckWarning::from_report(format, open),
            private: hold.private(),
        }
    }
}

/// A report by a format's official list, as one by the format itself.
fn in_the_formats_words(report: &Report) -> Report {
    let mut report = report.clone();
    for problem in &mut report.problems {
        match *problem {
            Problem::ListBanned { card } => *problem = Problem::Banned { card },
            Problem::ListRestricted { card, have } => *problem = Problem::Restricted { card, have },
            _ => {}
        }
    }
    report
}

impl Verdicts {
    /// What is against the deck in `format` under `hold`.
    fn against(&self, format: &str, hold: Hold<'_>, facts: Option<&Arc<PoolFacts>>) -> Found {
        let by = hold.key();
        let kept = self.found.lock();
        if let Some(verdict) = kept.iter().find(|one| one.is_for(format, by, facts)) {
            return verdict.found.clone();
        }
        drop(kept);
        let found = Found::of(&self.deck, format, hold, facts);
        let mut kept = self.found.lock();
        kept.retain(|one| one.format != format || one.by != by);
        keep(
            &mut kept,
            Verdict {
                format: format.to_owned(),
                by,
                catalog: facts.map(Arc::downgrade),
                found: found.clone(),
            },
        );
        found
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
        let (format, hold) = terms.view().hold(declared, DeckSize::of(&self.deck));
        let by = hold.key();
        let known = |one: &Verdict| one.is_for(format, by, facts);
        self.found.lock().iter().any(known)
            && (!terms.giant
                || self
                    .giants
                    .lock()
                    .iter()
                    .any(|alone| alone.is_for(format, terms.sixty)))
    }

    /// Asks all that a table with these terms asks of the deck.
    fn judge(&self, terms: &Terms, declared: &str, facts: Option<&Arc<PoolFacts>>) {
        let (format, hold) = terms.view().hold(declared, DeckSize::of(&self.deck));
        self.against(format, hold, facts);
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
}

#[derive(Clone, Debug)]
pub(crate) struct Review {
    deck: Arc<Verdicts>,
    /// Only the deck's own format or a format its player submitted or
    /// confirmed may name cards to other players.
    confirmed: Option<(String, bool)>,
    checked_format: String,
    checked_by: ByBans,
    /// The catalog cache owns each immutable snapshot. A waiting room
    /// must never keep obsolete catalog data alive across ingests.
    catalog: Option<Weak<PoolFacts>>,
    found: Found,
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

    /// Whether a table that keeps its rules turns the chair's deck away, of a
    /// set any. The house's own deck is nobody's choice and is not asked.
    fn turned_away(&self) -> bool {
        let one = self.review.iter().filter(|_| self.deck.is_some());
        let set = self.pool.iter().filter_map(|one| one.review.as_ref());
        one.chain(set)
            .any(|review| !review.found.refused.is_empty())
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
                emperor: OnceLock::new(),
                deck,
                found: Mutex::default(),
                giants: Mutex::default(),
            }),
            confirmed: None,
            checked_format: String::new(),
            checked_by: ByBans::None,
            catalog: None,
            found: Found::default(),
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

    /// Holds the deck to `format` under `hold` where it was not yet, or where
    /// the catalog moved on since.
    fn check(&mut self, format: &str, hold: Hold<'_>, facts: Option<&Arc<PoolFacts>>) {
        let by = hold.key();
        if self.checked_format == format
            && self.checked_by == by
            && same_catalog(self.catalog.as_ref(), facts)
        {
            return;
        }
        format.clone_into(&mut self.checked_format);
        self.checked_by = by;
        self.catalog = facts.map(Arc::downgrade);
        self.found = self.deck.against(format, hold, facts);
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
        let terms = self.terms();
        let (view, giant, sixty) = (terms.view(), terms.giant, terms.sixty);
        // Whoever changes something between a hand-over and [`catch_up`]
        // does not work it out under the lock instead: what is known is
        // shown, and of the rest only the deck just chosen is asked, so it
        // has its warning even where no [`catch_up`] came through.
        let unjudged = self.judged == Judged::No;
        for seat in &mut self.seats {
            seat.resolve();
            let confirmed = confirmed == Some(seat.seat);
            let one = seat.review.iter_mut().map(|review| (&seat.deck, review));
            let check = |deck: Option<&Deck>, review: &mut Review| {
                let declared = deck.map_or("commander", |d| d.format.as_str());
                let (format, hold) = view.hold(declared, DeckSize::of(review.loaded()));
                if confirmed {
                    review.confirmed = Some((format.to_owned(), giant));
                }
                if unjudged && !confirmed && !review.deck.knows(&terms, declared, facts) {
                    return;
                }
                review.check(format, hold, facts);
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
            if !unjudged || confirmed {
                seat.off_list = terms.rules.strict && seat.turned_away();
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
                    warning.emperor |= one.emperor;
                    for reason in one.hidden {
                        hide(warning, reason);
                    }
                    for problem in one.problems {
                        if named.insert(problem) {
                            warning.problems.push(problem);
                        }
                    }
                }
                Some(warning) => warning.emperor |= one.emperor,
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
        let (format, _) = self.view().hold(declared, DeckSize::of(review.loaded()));
        // The house's own deck, and one of the shared shelf, is nobody's
        // secret: every player reads its list (`GET /decks/shared`).
        let house = deck.map_or(seat.kind == SeatKind::Ai, |d| d.account_id.is_empty());
        let confirmed = review.confirmed.as_ref().filter(|(key, _)| key == format);
        let shared = owner || house || format == declared || confirmed.is_some();
        let variant_shared = owner || house || confirmed.is_some_and(|(_, giant)| *giant);
        let mut warning = review
            .found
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
        let found = &review.found;
        // The start check may name a card to its supplier. The shared
        // warning says only whether the chair can play at this range.
        if self
            .setup
            .game_type
            .as_ref()
            .is_some_and(baylee_core::preset::SpecialGameType::limits_range)
            && *review.deck.emperor.get_or_init(|| {
                crate::routes::game_types::check_emperor_deck(review.loaded()).is_err()
            })
        {
            ensure(&mut warning, format).emperor = true;
        }
        if found.private && review.checked_format == format {
            let listed = |problem: &Problem| category(*problem) == Some(HiddenViolation::RoomList);
            if owner {
                merge(&mut warning, format, found.refused.iter().copied(), true);
            } else if found.refused.iter().any(listed) {
                // This states only that the table's list names a card of the
                // deck, not which or how many: a host reads the same off
                // `off_list`.
                hide(ensure(&mut warning, format), HiddenViolation::RoomList);
            }
        }
        warning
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
