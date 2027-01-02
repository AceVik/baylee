//! The decks of a table while people gather.

use baylee_cards::decks::{self, LoadedDeck};
use baylee_cardtext::{DeckWarning, RulesPick};
use baylee_client_core::lobby::local_table::{self, Chair, Rows, Seated};
use baylee_core::deckrow;
use baylee_core::preset::{AIProfile, GamePreset, RoomSetup, SeatController};
use baylee_party_wire::limits::CHAIRS;
use baylee_party_wire::room::{Refusal, SentDeck};
use baylee_party_wire::table::{FromTable, Judged, Player, Start};
use std::collections::BTreeMap;

/// The most decks kept: each chair's, and the one it is being changed for.
const KEPT: usize = 2 * CHAIRS;

struct Deck {
    sent: SentDeck,
    format: String,
    read: LoadedDeck,
}

/// Decks by the party program's number.
#[derive(Default)]
pub(super) struct Decks(BTreeMap<u32, Deck>);

impl Decks {
    /// Reads a deck and keeps it.
    pub fn read(&mut self, deck: u32, sent: SentDeck) -> FromTable {
        let read = if self.0.len() < KEPT || self.0.contains_key(&deck) {
            read(&sent)
        } else {
            Err(Refusal::Full)
        };
        match read {
            Ok(read) => {
                let cards = read.main.len() + read.commanders.len();
                let format = if sent.format.is_empty() {
                    decks::format_of(&sent.commanders).to_owned()
                } else {
                    sent.format.clone()
                };
                self.0.insert(deck, Deck { sent, format, read });
                FromTable::Read {
                    deck,
                    cards: u32::try_from(cards).unwrap_or(u32::MAX),
                }
            }
            Err(why) => FromTable::Unread { deck, why },
        }
    }

    pub fn forget(&mut self, deck: u32) {
        self.0.remove(&deck);
    }

    /// What each chair's deck breaks at a table of these settings.
    pub fn judge(
        &self,
        chairs: &[Judged],
        setup: &RoomSetup,
        lead: Option<u8>,
    ) -> Vec<Option<DeckWarning>> {
        let chairs: Vec<Chair<'_>> = chairs
            .iter()
            .map(|chair| Chair {
                decks: chair
                    .deck
                    .and_then(|deck| self.0.get(&deck))
                    .map(|deck| Rows {
                        format: &deck.format,
                        cards: &deck.sent.cards,
                        sideboard: &deck.sent.sideboard,
                        commanders: &deck.sent.commanders,
                    })
                    .into_iter()
                    .collect(),
                team: chair.team,
            })
            .collect();
        // A party has no table rules of its own yet: its setup decides alone.
        let rules = RulesPick::default();
        (0..chairs.len())
            .map(|at| local_table::deck_warning(setup, &rules, &chairs, lead.map(usize::from), at))
            .collect()
    }

    /// The game these chairs begin.
    pub fn deal(&self, start: &Start, seed: u64) -> Result<GamePreset, Refusal> {
        baylee_core::preset::GameType::check_hosted(start.setup.game_type.as_ref())
            .map_err(|_| Refusal::GameType)?;
        start
            .setup
            .validate(start.chairs.len())
            .map_err(|_| Refusal::Setup)?;
        let chairs = start
            .chairs
            .iter()
            .map(|chair| {
                Ok(Seated {
                    deck: &self.0.get(&chair.deck).ok_or(Refusal::NoDeck)?.read,
                    controller: match &chair.player {
                        Player::Person(_) => SeatController::Open,
                        Player::House(level) => {
                            SeatController::Ai(AIProfile::named(level).ok_or(Refusal::Setup)?)
                        }
                    },
                    team: chair.team,
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        let mut preset =
            local_table::new_game(seed, &chairs, &start.setup).map_err(|_| Refusal::Setup)?;
        // Nobody is timed out, and a chair whose person is away waits for
        // them: one cable or one lid closed must not hand everybody's game to
        // the house. The host can hand a chair over by hand.
        preset.house_rules.decision_timeout_secs = 0;
        preset.house_rules.reconnect_window_secs = 0;
        Ok(preset)
    }
}

/// A deck as cards, or the first thing about it that is none.
///
/// The same questions as `POST /decks` asks at a gateway, and measured first:
/// what follows expands every row.
fn read(sent: &SentDeck) -> Result<LoadedDeck, Refusal> {
    sent.measured().map_err(|_| Refusal::DeckSize)?;
    let mut at = 0;
    let mut known = |name: &str| {
        let row = at;
        at += 1;
        decks::by_name(name)
            .filter(|card| baylee_cards::plays(*card))
            .ok_or(Refusal::DeckCard(row))
    };
    for row in sent.cards.iter().chain(&sent.sideboard) {
        known(&deckrow::parse(row).map_err(|_| Refusal::DeckSize)?.name)?;
    }
    let leaders = sent
        .commanders
        .iter()
        .map(|name| known(name))
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .map(|card| decks::leader_of(card).ok_or(Refusal::DeckShape))
        .collect::<Result<Vec<_>, _>>()?;
    let lead = match leaders.as_slice() {
        [] => true,
        [only] => only.eligible_alone,
        [a, b] => a.index != b.index && decks::may_lead_together(a, b),
        _ => false,
    };
    if !lead {
        return Err(Refusal::DeckShape);
    }
    decks::from_lines(&sent.name, &sent.cards, &sent.sideboard, &sent.commanders)
        .map_err(|_| Refusal::DeckShape)
}
