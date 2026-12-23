//! A table without a server: what is wrong with its decks, and its game.
//!
//! Played alone the client asks both itself. At a LAN party the table's engine
//! does, beside the host, for everybody. Neither has a gateway's catalog, so a
//! format's verdict stays visibly unchecked where one would be needed.

use crate::deckcheck::{saved_deck, saved_report};
use baylee_cards::decks::LoadedDeck;
use baylee_cards::formats::{FREEFORM, two_headed_giant};
use baylee_cardtext::{DeckWarning, Problem};
use baylee_core::preset::{GamePreset, HouseRules, RoomSetup, SeatController};

/// A deck by its rows, as its owner keeps it.
#[derive(Clone, Copy, Debug)]
pub struct Rows<'a> {
    /// The format it names, or the one its shape suggests.
    pub format: &'a str,
    /// The main deck, commanders included.
    pub cards: &'a [String],
    /// The sideboard.
    pub sideboard: &'a [String],
    /// The commanders by name.
    pub commanders: &'a [String],
}

impl Rows<'_> {
    fn deck(self) -> Option<LoadedDeck> {
        saved_deck(self.cards, self.sideboard, self.commanders)
    }
}

/// A chair with what its deck is judged by.
#[derive(Clone, Copy, Debug)]
pub struct Chair<'a> {
    /// Its deck, once it has one.
    pub deck: Option<Rows<'a>>,
    /// Its team.
    pub team: Option<u8>,
}

/// What the format of the table at `at` finds wrong with that chair's deck.
///
/// A table whose settings name no format plays that of the deck in the `lead`
/// chair, unless that is freeform; then each deck is held to its own.
#[must_use]
pub fn deck_warning(
    setup: &RoomSetup,
    chairs: &[Chair<'_>],
    lead: Option<usize>,
    at: usize,
) -> Option<DeckWarning> {
    let deck = chairs.get(at)?.deck?;
    let mut format = lead
        .filter(|_| setup.format.is_host())
        .and_then(|lead| chairs.get(lead)?.deck)
        .map(|deck| deck.format)
        .filter(|format| *format != FREEFORM)
        .unwrap_or(deck.format);
    if setup.two_headed_giant {
        if setup.starting_life == 60 {
            format = "commander";
        } else if format == "commander" {
            format = "freeform";
        }
    }
    let mut report = saved_report(format, deck.cards, deck.sideboard, deck.commanders, None);
    for problem in team_problems(setup, chairs, at, format) {
        if !report.problems.contains(&problem) {
            report.problems.push(problem);
        }
    }
    DeckWarning::from_report(format, report)
}

/// What two teammates' decks break together.
fn team_problems(setup: &RoomSetup, chairs: &[Chair<'_>], at: usize, format: &str) -> Vec<Problem> {
    if !setup.two_headed_giant {
        return Vec::new();
    }
    let chair = &chairs[at];
    let Some(deck) = chair.deck.and_then(Rows::deck) else {
        return Vec::new();
    };
    let partner = chairs
        .iter()
        .enumerate()
        .find(|(i, other)| *i != at && chair.team.is_some() && other.team == chair.team)
        .and_then(|(_, other)| other.deck)
        .filter(|other| setup.format.is_host() || other.format == format)
        .and_then(Rows::deck);
    two_headed_giant(&deck, partner.as_ref(), format, setup.starting_life == 60)
}

/// Who plays a chair of a game about to begin.
#[derive(Clone, Debug)]
pub struct Seated<'a> {
    /// Its deck, read.
    pub deck: &'a LoadedDeck,
    /// A person or the house.
    pub controller: SeatController,
    /// Its team.
    pub team: Option<u8>,
}

/// The game of a new table: the chairs in seat order under the table's
/// settings, checked as a whole.
///
/// # Errors
/// Why these settings make no game.
pub fn new_game(seed: u64, chairs: &[Seated<'_>], setup: &RoomSetup) -> Result<GamePreset, String> {
    let decks: Vec<&LoadedDeck> = chairs.iter().map(|chair| chair.deck).collect();
    let mut preset = baylee_cards::decks::preset_for_all(seed, &decks);
    // A table asks the order of triggers and how a trampler divides its
    // damage, this one too (`docs/protocol.md`).
    preset.house_rules = HouseRules::new_table();
    for (spec, chair) in preset.seats.iter_mut().zip(chairs) {
        spec.controller = chair.controller.clone();
        spec.team = chair.team;
    }
    baylee_cards::decks::apply_room_setup(&mut preset, setup)?;
    preset.validate().map_err(|why| why.to_string())?;
    Ok(preset)
}
