//! A small, session-only sample from completed games played here. Never read
//! raw records, opposing hands, deck lists or another replay perspective.

use super::{Lobby, Screen, shelf::portrait::Style};
use crate::gamelog::LogBook;
use baylee_core::ids::{CardIndex, PlayerId};
use baylee_view::{LogEntry, LogEvent, LogObject, PlayerView};
use std::collections::{BTreeMap, VecDeque};

const GAMES: usize = 48;
const MAX_IDENTITIES: usize = 512;

/// Observations of one card across all versions of a deck in this session.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Card {
    /// Named, owned spells cast and lands played. Resolution is irrelevant.
    pub plays: u64,
    /// Sum of the game turn numbers of the plays, including folded repeats.
    pub turns: u128,
    /// Copies in the last own hand shown. A card can have been bounced.
    pub left: u64,
}

impl Card {
    fn merge(&mut self, other: Self) {
        self.plays = self.plays.saturating_add(other.plays);
        self.turns += other.turns;
        self.left = self.left.saturating_add(other.left);
    }
}

/// A two-seat record, grouped by the opponent's estimated strategy.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Matchup {
    /// Insufficient evidence stays in a separate unknown group.
    pub style: Style,
    /// Wins, losses and draws from the player's perspective.
    pub outcomes: [u32; 3],
}

/// All versions of a single saved deck, in the current session.
#[derive(Default)]
pub struct Report {
    /// Finished games with an unambiguous deck and log, including multiplayer.
    pub games: usize,
    /// Named cards from the player's own plays and last hand.
    pub cards: BTreeMap<CardIndex, Card>,
    /// Only heads-up games. No opponent identities or cards.
    pub matchups: Vec<Matchup>,
}

#[derive(Clone)]
struct Game {
    game: String,
    deck: String,
    cards: BTreeMap<CardIndex, Card>,
    duel: Option<(Style, Option<bool>)>,
}

#[derive(Default, Clone)]
pub(super) struct Session(VecDeque<Game>);

impl Session {
    pub(super) fn clear(&mut self) {
        self.0.clear();
    }

    fn keep(&mut self, game: Game) {
        self.0.retain(|record| record.game != game.game);
        self.0.push_front(game);
        self.0.truncate(GAMES);
    }

    fn report(&self, deck: &str) -> Report {
        let mut report = Report::default();
        for game in self.0.iter().filter(|game| game.deck == deck) {
            report.games += 1;
            for (&card, &stats) in &game.cards {
                report.cards.entry(card).or_default().merge(stats);
            }
            if let Some((style, won)) = game.duel {
                let rows = &mut report.matchups;
                let at = rows
                    .iter()
                    .position(|row| row.style == style)
                    .unwrap_or_else(|| {
                        rows.push(Matchup {
                            style,
                            ..Matchup::default()
                        });
                        rows.len() - 1
                    });
                rows[at].outcomes[match won {
                    Some(true) => 0,
                    Some(false) => 1,
                    None => 2,
                }] += 1;
            }
        }
        report
    }
}

impl Lobby {
    /// Called once on returning from a finished seated game. A game with
    /// ambiguous ownership is safer to omit than to assign to the wrong deck.
    pub fn remember_plays(&mut self, log: &LogBook, view: &PlayerView, won: Option<bool>) {
        let Screen::Seated(seat) = self.screen() else {
            return;
        };
        if seat.watching()
            || seat.game_id.is_empty()
            || seat.seat != u32::from(view.seat.get())
            || log.is_empty()
            || log.gaps() != 0
            || log.rewrites() != 0
            || view.seat(view.seat).is_none()
        {
            return;
        }
        let Some(deck) = self.played_deck() else {
            return;
        };
        if deck.id.is_empty() || self.decks().iter().filter(|d| d.name == deck.name).count() != 1 {
            return;
        }
        let opponent = match view.seats.as_slice() {
            [a, b] if a.player != b.player => Some(if a.player == view.seat {
                b.player
            } else {
                a.player
            }),
            _ => None,
        };
        let Some((cards, style)) = observe(
            log.entries(),
            view.seat,
            opponent,
            view.hand.iter().map(|card| card.card.index),
        ) else {
            return;
        };
        let game = Game {
            game: seat.game_id.clone(),
            deck: deck.id.clone(),
            cards,
            duel: style.map(|estimate| (estimate, won)),
        };
        self.observations.keep(game);
    }

    /// The caller names an existing saved deck. Never match by title here.
    #[must_use]
    pub fn observed_plays(&self, deck: &str) -> Report {
        self.observations.report(deck)
    }
}

fn observe(
    log: &[LogEntry],
    me: PlayerId,
    opponent: Option<PlayerId>,
    hand: impl Iterator<Item = CardIndex>,
) -> Option<(BTreeMap<CardIndex, Card>, Option<Style>)> {
    let mut cards = BTreeMap::<CardIndex, Card>::new();
    let mut opposing = BTreeMap::<CardIndex, u64>::new();
    for entry in log {
        let (player, object, origin, land) = match &entry.event {
            LogEvent::Cast {
                player,
                spell,
                from: Some(origin),
            } => (*player, spell, origin, false),
            LogEvent::LandPlayed {
                player,
                land,
                from: Some(origin),
            } => (*player, land, origin, true),
            _ => continue,
        };
        let LogObject::Known {
            card: Some(card),
            token: None,
            name,
            ..
        } = object
        else {
            continue;
        };
        if player != origin.owner || name.trim().is_empty() || entry.repeat == 0 || entry.turn == 0
        {
            continue;
        }
        let plays = u64::from(entry.repeat);
        if player == me {
            cards.entry(card.index).or_default().merge(Card {
                plays,
                turns: u128::from(entry.turn) * u128::from(plays),
                left: 0,
            });
        } else if Some(player) == opponent && !land && card.face == 0 {
            let count = opposing.entry(card.index).or_default();
            *count = count.saturating_add(plays);
        }
        if cards.len() > MAX_IDENTITIES || opposing.len() > MAX_IDENTITIES {
            return None;
        }
    }
    for index in hand {
        cards.entry(index).or_default().left += 1;
        if cards.len() > MAX_IDENTITIES {
            return None;
        }
    }
    Some((cards, opponent.map(|_| Style::observed(&opposing))))
}

#[cfg(test)]
mod tests;
