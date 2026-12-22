//! A casual deck may be off format and still play. Resolve a deck once when
//! selected and keep the result with its chair, outside the engine and records.
//! Never evaluate an opponent's private deck against a host-written blacklist
//! for the public warning. That would let a host query every card in the deck.

use super::{LobbyGame, LobbySeat, LobbyState, SeatKind};
use baylee_cards::decks::LoadedDeck;
use baylee_cards::formats::{self, FREEFORM, PoolFacts, Rules};
use baylee_cardtext::{DeckWarning, HiddenViolation, Problem};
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
}

impl LobbySeat {
    /// The cached deck for a room check, including the house fallback.
    pub(crate) fn loaded(&self) -> Option<&LoadedDeck> {
        Some(self.review.as_ref()?.deck.as_ref())
    }

    /// Strict list failures are private even when the owner edits a list
    /// after a deck was submitted. Keep them out of the shared report.
    pub(crate) fn mark_list(&mut self, problems: Vec<Problem>) {
        self.off_list = !problems.is_empty();
        if let Some(review) = &mut self.review {
            review.list_problems = problems;
        }
    }

    fn resolve(&self) -> Option<Box<Review>> {
        let deck = match &self.deck {
            Some(deck) => crate::routes::loaded_deck(deck).ok()?,
            None if self.kind == SeatKind::Ai => crate::routes::house_deck().ok()?,
            None => return None,
        };
        Some(Box::new(Review {
            deck: Arc::new(deck),
            confirmed: None,
            checked_format: String::new(),
            catalog: None,
            warning: None,
            list_problems: Vec::new(),
        }))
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
        for seat in &mut self.seats {
            if seat.review.is_none() {
                seat.review = seat.resolve();
            }
            let Some(review) = &mut seat.review else {
                continue;
            };
            let declared = seat
                .deck
                .as_ref()
                .map_or("commander", |d| d.format.as_str());
            let format = seat_format(
                table_format.as_deref(),
                declared,
                self.setup.two_headed_giant,
            );
            if confirmed == Some(seat.seat) {
                review.confirmed = Some((format.to_owned(), self.setup.two_headed_giant));
            }
            let unchanged = match (&review.catalog, facts) {
                (Some(previous), Some(now)) => std::ptr::eq(previous.as_ptr(), Arc::as_ptr(now)),
                (None, None) => true,
                _ => false,
            };
            if review.checked_format == format && unchanged {
                continue;
            }
            let report = formats::validate_loaded(
                &review.deck,
                Rules {
                    format,
                    facts: facts.map(AsRef::as_ref),
                    list: None,
                },
            );
            format.clone_into(&mut review.checked_format);
            review.catalog = facts.map(Arc::downgrade);
            review.warning = DeckWarning::from_report(format, report);
        }
    }

    /// A disconnect can change the table format without an HTTP request.
    /// Reuse the current snapshot if available, without I/O under the lock.
    pub(super) fn review_after_handover(&mut self) {
        let facts = self
            .seats
            .iter()
            .find_map(|seat| seat.review.as_ref()?.catalog.as_ref()?.upgrade());
        self.review_decks(facts.as_ref(), None);
    }

    /// Called only for a participant with a claimed chair in this waiting room.
    pub(super) fn warning_for(&self, seat: &LobbySeat, me: &str) -> Option<DeckWarning> {
        let review = seat.review.as_ref()?;
        if seat.kind == SeatKind::Human
            && seat.account_id.is_some()
            && seat.seat_token_hash.is_none()
        {
            // A rematch reservation can contain a newer, unconfirmed deck.
            return None;
        }
        let owner = seat.account_id.as_deref() == Some(me)
            || (seat.account_id.is_none()
                && seat.deck.as_ref().is_some_and(|d| d.account_id == me))
            || (seat.kind == SeatKind::Ai && seat.deck.is_none() && self.hosted_by(me));
        let declared = seat
            .deck
            .as_ref()
            .map_or("commander", |d| d.format.as_str());
        let format = seat_format(self.warning_format(), declared, self.setup.two_headed_giant);
        let house = seat.kind == SeatKind::Ai && seat.deck.is_none();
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
            self.team_problems(seat.seat, format),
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
            // Neither the number of cards nor their ordering by registry
            // index should be inferable from a host's format change.
            if let Err(at) = report.hidden.binary_search(&reason) {
                report.hidden.insert(at, reason);
            }
            continue;
        }
        if !report.problems.contains(&problem) {
            report.problems.push(problem);
        }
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
