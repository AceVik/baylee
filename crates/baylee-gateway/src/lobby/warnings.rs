//! A casual deck may be off format and still play. Resolve a deck once when
//! selected and keep the result with its chair, outside the engine and records.
//! Never evaluate an opponent's private deck against a host-written blacklist
//! for the public warning. That would let a host query every card in the deck.

use super::{LobbyGame, LobbySeat, LobbyState, SeatKind, giant};
use crate::store::Deck;
use baylee_cards::decks::LoadedDeck;
use baylee_cards::formats::{self, FREEFORM, PoolFacts, Rules};
use baylee_cardtext::{DeckWarning, HiddenViolation, Problem};
use std::collections::HashSet;
use std::sync::{Arc, Weak};

#[derive(Clone, Debug)]
pub(crate) struct Review {
    deck: Arc<LoadedDeck>,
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
            .filter_map(|one| Some((Some(&one.deck), one.review.as_deref()?)));
        one.chain(set)
    }

    /// Holds every deck the host or its player gave the chair up to a list
    /// (`held` answers what it finds) and remembers it. Strict list failures
    /// are private even when the owner edits a list after a deck was
    /// submitted. Keep them out of the shared report.
    pub(crate) fn mark_list(&mut self, held: impl Fn(&LoadedDeck) -> Vec<Problem>) {
        self.off_list = false;
        let one = self.review.iter_mut().filter(|_| self.deck.is_some());
        let set = self.pool.iter_mut().filter_map(|one| one.review.as_mut());
        for review in one.chain(set) {
            review.list_problems = held(&review.deck);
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
            deck,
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
        &self.deck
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
        let unchanged = match (&self.catalog, facts) {
            (Some(previous), Some(now)) => std::ptr::eq(previous.as_ptr(), Arc::as_ptr(now)),
            (None, None) => true,
            _ => false,
        };
        if self.checked_format == format && unchanged {
            return;
        }
        let report = formats::validate_loaded(
            &self.deck,
            Rules {
                format,
                facts: facts.map(AsRef::as_ref),
                list: None,
            },
        );
        format.clone_into(&mut self.checked_format);
        self.catalog = facts.map(Arc::downgrade);
        self.warning = DeckWarning::from_report(format, report);
    }
}

impl LobbyGame {
    fn warning_format(&self) -> Option<&str> {
        let format = self.format.as_deref().or_else(|| {
            if !self.setup.format.is_host() {
                return None;
            }
            self.seats
                .iter()
                .find(|s| s.account_id.is_some() && s.account_id == self.host)?
                .deck
                .as_ref()
                .map(|d| d.format.as_str())
                .filter(|&f| f != FREEFORM)
        });
        if self.setup.two_headed_giant {
            if self.setup.starting_life == 60 {
                return Some("commander");
            }
            if format == Some("commander") {
                return Some(FREEFORM);
            }
        }
        format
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
                review.check(format, facts);
                if giant && review.alone(format, sixty).is_none() {
                    review.alone = Some(giant::Alone::of(&review.deck, format, sixty));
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

    /// A disconnect can change the table format without an HTTP request.
    /// Reuse the current snapshot if available, without I/O under the lock.
    pub(super) fn review_after_handover(&mut self) {
        let facts = self
            .seats
            .iter()
            .flat_map(LobbySeat::reviewed)
            .find_map(|(_, review)| review.catalog.as_ref()?.upgrade());
        self.review_decks(facts.as_ref(), None);
    }

    /// Called only for a participant with a claimed chair in this waiting
    /// room. For a set, what any of its decks is warned of, as far as they
    /// are held to one format: the chair may play any of them.
    pub(super) fn warning_for(&self, seat: &LobbySeat, me: &str) -> Option<DeckWarning> {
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
