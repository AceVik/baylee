//! Replay-list metadata read directly from kept record lines.
use crate::{Line, RECORD_VERSION, ReplayError, lines_of};
use baylee_core::{
    ids::CardIndex,
    preset::{SeatController, SeatSpec},
};

/// Who played a seat of a local record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Controller {
    /// The player at this computer: the record's open seat.
    You,
    /// The house, at this level (`AIProfile::NAMED`'s key; empty for a
    /// profile that is none of them).
    House(String),
    /// Another player.
    Player,
}

/// One seat of a local record, as the Replays list shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeatSummary {
    /// Who played it.
    pub controller: Controller,
    /// Its team, if the table had teams.
    pub team: Option<u8>,
    /// Its deck's colour identity as `WUBRG` letters (empty: colourless).
    pub colours: String,
    /// Its first commander, for a commander deck.
    pub commander: Option<CardIndex>,
    /// How many cards its deck holds.
    pub cards: usize,
}

/// What the Replays list shows of a local record, read without playing it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Summary {
    /// The build that recorded it.
    pub build: String,
    /// The first line's host time, milliseconds since the Unix epoch (0:
    /// nothing was told).
    pub started: u64,
    /// The last line's.
    pub ended: u64,
    /// The inputs it holds.
    pub inputs: u64,
    /// Whether it has its end.
    pub complete: bool,
    /// The winning seats; empty for a draw or an unfinished game.
    pub winners: Vec<u8>,
    /// Why it ended, as the engine names the reason; empty when it did not.
    pub reason: String,
    /// The turn it ended on, where the record says.
    pub turn: Option<u32>,
    /// The seats in seat order.
    pub seats: Vec<SeatSummary>,
}

/// A deck's colour identity (CR 903.4) as `WUBRG` letters: its cards' and
/// its commanders' together.
#[must_use]
pub fn deck_colours(spec: &SeatSpec) -> String {
    let identity = spec
        .deck
        .iter()
        .chain(&spec.commanders)
        .filter_map(|entry| baylee_cards::by_index(entry.card))
        .fold(baylee_core::color::ColorSet::EMPTY, |set, card| {
            set.union(card.color_identity)
        });
    identity
        .iter()
        .map(baylee_core::color::Color::symbol)
        .collect()
}

/// What the Replays list shows of a local record (`records/`), read by
/// scanning its lines; no engine is built.
///
/// # Errors
/// The record does not open with a header this build reads, or a complete
/// line does not parse.
pub fn summary(record: &[u8]) -> Result<Summary, ReplayError> {
    let mut lines = lines_of(record);
    let Some(Line::Header {
        record: RECORD_VERSION,
        build,
        preset,
        ..
    }) = lines.next().transpose()?
    else {
        return Err(ReplayError::NoHeader);
    };
    let mut summary = Summary {
        build,
        started: 0,
        ended: 0,
        inputs: 0,
        complete: false,
        winners: Vec::new(),
        reason: String::new(),
        turn: None,
        seats: preset
            .seats
            .iter()
            .map(|spec| SeatSummary {
                controller: match &spec.controller {
                    SeatController::Open => Controller::You,
                    SeatController::Ai(profile) => Controller::House(
                        baylee_core::preset::AIProfile::NAMED
                            .iter()
                            .chain(&baylee_core::preset::AIProfile::REFERENCES)
                            .find(|(_, named)| named == profile)
                            .map_or_default(|(key, _)| (*key).to_owned()),
                    ),
                    SeatController::Human { .. } => Controller::Player,
                },
                team: spec.team,
                colours: deck_colours(spec),
                commander: spec.commanders.first().map(|entry| entry.card),
                cards: spec.deck.len(),
            })
            .collect(),
    };
    for line in lines {
        let at = match line? {
            Line::Header { .. } => return Err(ReplayError::NoHeader),
            Line::Input { at, .. } => {
                summary.inputs += 1;
                at
            }
            Line::Chair { at, .. }
            | Line::Connection { at, .. }
            | Line::Setting { at, .. }
            | Line::DeclaredMind { at, .. } => at,
            Line::End {
                at,
                winners,
                reason,
                turn,
                ..
            } => {
                summary.complete = true;
                summary.winners = winners;
                summary.reason = reason;
                summary.turn = turn;
                at
            }
        };
        if summary.started == 0 {
            summary.started = at;
        }
        summary.ended = summary.ended.max(at);
    }
    Ok(summary)
}
