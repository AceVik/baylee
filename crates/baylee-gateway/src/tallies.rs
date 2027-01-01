//! Adds up the finished games, one after the other, for the administration's
//! sums (`docs/protocol/orders.md` §"More of the administration from the
//! client").
//!
//! A game's record is read once, in the background and never while somebody
//! waits for an answer: who sat at each chair, how its connection held, which
//! cards people's decks had, and since the records say it who began and what
//! the cards did. What is kept are sums (`baylee_db::manage::tallies`): for a
//! chair no account, and for a card the day and in how many decks it was, not
//! whose. Between two games the reader rests longer than it read, so an old
//! gateway's thousands of games take hours and nothing else notices.

use std::collections::{BTreeMap, BTreeSet};
use std::io::BufRead as _;
use std::time::Duration;

use baylee_core::preset::{AIProfile, GamePreset, SeatController};
use baylee_db::manage::tallies::{self as store, CardTally, MAX_NAME, SeatTally, Tally, Untallied};
use baylee_gamehost::record::{Acts, ChairChange, ConnectionChange, Mind, MindKind, Source};
use sea_orm::DbErr;
use serde::Deserialize;
use time::OffsetDateTime;

use crate::Shared;

/// How long the reader waits when it has read every game.
const IDLE: Duration = Duration::from_secs(10);
/// The least it rests between two.
const REST: Duration = Duration::from_millis(200);
/// It rests this many times as long as it read.
const RESTS: u32 = 4;
/// The most a record may unpack to and still be read.
const MAX_UNPACKED: u64 = 128 * 1024 * 1024;

/// Reads for as long as the process runs.
pub(crate) fn spawn(state: Shared) {
    tokio::spawn(async move {
        loop {
            let began = tokio::time::Instant::now();
            let rest = match one(&state).await {
                Ok(true) => REST.max(began.elapsed() * RESTS),
                Ok(false) => IDLE,
                Err(e) => {
                    tracing::warn!("adding up a finished game: {e}");
                    IDLE
                }
            };
            tokio::time::sleep(rest).await;
        }
    });
}

/// Adds up the newest finished game that is not, or marks the cards of a
/// reported one. `false` when there is none.
async fn one(state: &Shared) -> Result<bool, DbErr> {
    let db = &state.db;
    let unsettled = crate::manage::unsettled(state);
    if let Some(game) = store::next(db, OffsetDateTime::now_utc(), &unsettled).await? {
        let id = game.game_id.clone();
        let tally = read(state, game).await?;
        if let Err(e) = store::keep(db, &id, tally.as_ref()).await {
            // One game that cannot be kept must not hold up all others.
            tracing::warn!(game = id, "a finished game is left out of the sums: {e}");
            store::keep(db, &id, None).await?;
        }
        return Ok(true);
    }
    let Some(id) = store::next_reported(db).await? else {
        return Ok(false);
    };
    let cards = match store::tallied(db, &id).await? {
        Some(game) => read(state, game).await?.map_or_default(|tally| {
            let held = tally.cards.iter().filter(|card| card.decks > 0);
            held.map(|card| card.card).collect()
        }),
        None => Vec::new(),
    };
    store::keep_reported(db, &id, cards).await?;
    Ok(true)
}

/// What `game`'s record adds up to; `None` when it says nothing or is larger
/// than anything the gateway reads.
async fn read(state: &Shared, game: Untallied) -> Result<Option<Tally>, DbErr> {
    let size = u64::try_from(game.bytes).unwrap_or(u64::MAX);
    if size == 0 || size > crate::replays::MAX_RECORD_BYTES {
        return Ok(None);
    }
    let packed = store::record(&state.db, &game.game_id).await?.concat();
    Ok(tokio::task::spawn_blocking(move || add_up(&packed, &game))
        .await
        .ok()
        .flatten())
}

/// The parts of a record's lines that are added up. The rest of a line is
/// passed over, so a record whose actions this build no longer knows is still
/// one.
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum Said {
    Header {
        preset: Box<GamePreset>,
    },
    Input {
        seat: u8,
        by: Source,
    },
    Chair {
        seat: u8,
        change: ChairChange,
    },
    Connection {
        seat: u8,
        change: ConnectionChange,
    },
    DeclaredMind {
        seat: u8,
        mind: Mind,
    },
    End {
        #[serde(default)]
        acts: Option<Box<Acts>>,
    },
    #[serde(other)]
    Other,
}

/// A chair while its record is read.
#[derive(Default)]
struct Chair {
    sums: SeatTally,
    /// Whether its connection is lost and nobody sat down for it yet.
    gone: bool,
    mind: Option<Mind>,
}

/// Adds up a record of one or more gzip members. A line that cannot be read
/// ends it there, as the end of a record that was cut off does; one without a
/// header says nothing.
fn add_up(packed: &[u8], game: &Untallied) -> Option<Tally> {
    use std::io::Read as _;
    let unpacked = flate2::read::MultiGzDecoder::new(packed).take(MAX_UNPACKED);
    let mut lines = std::io::BufReader::new(unpacked)
        .split(b'\n')
        .map_while(|line| {
            let line = line.ok()?;
            serde_json::from_slice::<Said>(&line).ok()
        });
    let Said::Header { preset } = lines.next()? else {
        return None;
    };
    let mut chairs: Vec<Chair> = preset.seats.iter().map(|_| Chair::default()).collect();
    let mut acts = None;
    for line in lines {
        match line {
            Said::Input { seat, by } => {
                let Some(chair) = chairs.get_mut(usize::from(seat)) else {
                    continue;
                };
                chair.sums.answers += 1;
                match by {
                    Source::StandIn => chair.sums.stood_in += 1,
                    Source::Clock => chair.sums.clocks += 1,
                    Source::Seat | Source::House => {}
                }
            }
            Said::Connection { seat, change } => {
                let Some(chair) = chairs.get_mut(usize::from(seat)) else {
                    continue;
                };
                match change {
                    ConnectionChange::Lost { .. } => {
                        chair.sums.lost += 1;
                        chair.gone = true;
                    }
                    ConnectionChange::Back => {
                        chair.sums.back += i32::from(chair.gone);
                        chair.gone = false;
                    }
                }
            }
            Said::Chair { seat, change } => {
                let Some(chair) = chairs.get_mut(usize::from(seat)) else {
                    continue;
                };
                match change {
                    ChairChange::StoodIn if chair.gone => {
                        chair.sums.sat_down += 1;
                        chair.sums.away = true;
                        chair.gone = false;
                    }
                    ChairChange::HandedBack => chair.sums.away = false,
                    _ => {}
                }
            }
            Said::DeclaredMind { seat, mind } => {
                if let Some(chair) = chairs.get_mut(usize::from(seat))
                    && mind.kind != MindKind::Undeclared
                {
                    chair.mind = Some(mind);
                }
            }
            Said::End { acts: said } => acts = said,
            Said::Header { .. } | Said::Other => {}
        }
    }
    Some(tally(&preset, chairs, acts.as_deref(), game))
}

fn tally(preset: &GamePreset, chairs: Vec<Chair>, acts: Option<&Acts>, game: &Untallied) -> Tally {
    use sha2::{Digest, Sha256};
    let house = &preset.house_rules;
    let kind = baylee_core::preset::GameType::resolve(
        preset.seats.len(),
        preset.seats.iter().any(|s| s.team.is_some()),
        house.two_headed_giant,
        house.game_type.as_ref(),
    );
    let mut decks = Vec::new();
    let mut cards: BTreeMap<u32, CardTally> = BTreeMap::new();
    let mut seats = Vec::new();
    for (at, (chair, spec)) in chairs.into_iter().zip(&preset.seats).enumerate() {
        let (who, name) = sat(
            game.seated.get(at).map_or("", String::as_str),
            &spec.controller,
            chair.mind.as_ref(),
        );
        let deck = || spec.deck.iter().chain(&spec.commanders);
        if who == "person" {
            let mut list = Vec::new();
            for (group, entries) in [(0_u8, &spec.deck), (1, &spec.commanders)] {
                list.extend(entries.iter().map(|e| (group, e.card.get())));
            }
            list.sort_unstable();
            let mut key = Sha256::new();
            for (group, card) in &list {
                key.update([*group]);
                key.update(card.to_le_bytes());
            }
            if !list.is_empty() {
                decks.push(format!(
                    "{}-{}",
                    list.len(),
                    crate::report::hex(&key.finalize())
                ));
            }
            let won = i16::try_from(at).is_ok_and(|seat| game.winners.contains(&seat));
            for card in deck()
                .map(|entry| entry.card.get())
                .collect::<BTreeSet<_>>()
            {
                let of = cards.entry(card).or_default();
                of.decks += 1;
                of.decided += i32::from(game.decided);
                of.won += i32::from(game.decided && won);
            }
        }
        seats.push(SeatTally {
            who,
            name,
            cards: i32::try_from(deck().count()).unwrap_or(i32::MAX),
            ..chair.sums
        });
    }
    if let Some(acts) = acts {
        let count = |n: u32| i32::try_from(n).unwrap_or(i32::MAX);
        for &(card, n) in &acts.cast {
            cards.entry(card).or_default().cast = count(n);
        }
        for &(card, n) in &acts.used {
            cards.entry(card).or_default().used = count(n);
        }
    }
    Tally {
        game_type: Some(format!("{kind:?}")),
        decks,
        began: acts.and_then(|acts| acts.began).map(i16::from),
        acts: acts.is_some(),
        seats,
        cards: cards
            .into_iter()
            .filter_map(|(card, of)| {
                Some(CardTally {
                    card: i32::try_from(card).ok()?,
                    ..of
                })
            })
            .collect(),
    }
}

/// What sat at a chair, and which level or model it was. What the store says
/// (`seated`) goes before what the chair's program said of itself, which nobody
/// checked and which only names a model here; the store says nothing of old
/// games.
fn sat(
    seated: &str,
    controller: &SeatController,
    mind: Option<&Mind>,
) -> (&'static str, Option<String>) {
    let level = || match controller {
        SeatController::Ai(profile) => AIProfile::NAMED
            .iter()
            .chain(&AIProfile::REFERENCES)
            .find(|(_, named)| named == profile)
            .map(|(name, _)| (*name).to_owned()),
        SeatController::Human { .. } | SeatController::Open => {
            mind.and_then(|mind| named(&[&mind.level]))
        }
    };
    let model = || mind.and_then(|mind| named(&[&mind.model, &mind.provider]));
    match (seated, controller, mind.map(|mind| mind.kind)) {
        ("person", ..) => ("person", None),
        ("house", ..) | (_, SeatController::Ai(_), _) => ("house", level()),
        ("model", _, Some(MindKind::House)) => ("model", level()),
        ("model", ..) => ("model", model()),
        (_, _, Some(MindKind::House)) => ("house", level()),
        (_, _, Some(MindKind::Scripted | MindKind::LlmApi | MindKind::LlmCli | MindKind::Mcp)) => {
            ("model", model())
        }
        _ => ("person", None),
    }
}

/// The first of `said` that says something, as short as it is kept.
fn named(said: &[&str]) -> Option<String> {
    said.iter()
        .map(|name| {
            let plain = name.chars().filter(|c| !c.is_control());
            plain.take(MAX_NAME).collect::<String>().trim().to_owned()
        })
        .find(|name| !name.is_empty())
}

#[cfg(test)]
mod tests;
