//! What an administrator asks this gateway's store from the game client
//! (`docs/protocol/orders.md` §"More of the administration from the client"):
//! its statistics ([`statistics`]), what became of the cards ([`card_use`]),
//! who wins ([`balance`]), when people play ([`people`]), how connections held
//! ([`connections`]), how the AIs did ([`ai_results`]) and what is played
//! ([`modes`]), which missing cards its decks wait for ([`wanted`]), its
//! finished games ([`games`]), its accounts and their bans ([`players`]), what
//! everybody here was told ([`notices`]), what the administrators ordered
//! ([`audit`]), what they set ([`settings`]) and tidying up its tables
//! ([`upkeep`]), what the machine measured and the database says of itself
//! ([`machine`]), and what went wrong ([`faults`], [`log`]). What was there
//! before any of it is filled in behind the running gateway ([`fill`]).
//!
//! Nothing here answers with a sign-in name, an address, a session or a deck's
//! cards. A record is read by the background alone, which adds up what
//! [`tallies`] keeps. The answers are rows of this crate's own; the gateway
//! writes them out field by field.

pub mod activity;
pub mod ai_results;
pub mod audit;
pub mod balance;
pub mod card_use;
pub mod connections;
pub mod decks;
pub mod faults;
pub mod fill;
pub mod games;
pub mod log;
pub mod machine;
pub mod modes;
pub mod notices;
pub mod people;
mod period;
pub mod players;
pub mod range;
pub mod search;
pub mod settings;
pub mod statistics;
pub mod tallies;
pub mod upkeep;
pub mod wanted;

/// `to_char` of a `timestamptz` as every answer writes a moment.
macro_rules! iso {
    ($column:expr) => {
        concat!(
            "to_char(",
            $column,
            " AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"')"
        )
    };
}
pub(crate) use iso;

/// Every game this gateway played, as one relation: those on record here, and
/// the fights of the Tower, whose records its authority keeps.
pub(crate) const PLAYED: &str = "(\
    SELECT game_id, coalesce(kind, 'unknown') AS kind, format, started_at, ended_at, \
        turn, winners, end_reason, build FROM game_record \
    UNION ALL \
    SELECT game_id, 'tower', NULL, started_at, ended_at, turn, winners, end_reason, build \
        FROM tower_game)";

/// Who sat in them. A Tower fight is a person against the house.
pub(crate) const SAT: &str = "(\
    SELECT game_id, seat, account_id, seated, colours, commander FROM game_record_seat \
    UNION ALL \
    SELECT game_id, 0::smallint, account_id, 'person', NULL, NULL FROM tower_game \
    UNION ALL \
    SELECT game_id, 1::smallint, NULL, 'house', NULL, NULL FROM tower_game)";

/// How the game `p` of [`PLAYED`] ended, as the page's word for it. The
/// reasons are the engine's own (`GameEnded.reason`).
pub(crate) const END: &str = "CASE \
    WHEN p.ended_at IS NULL THEN 'cut_off' \
    WHEN p.end_reason = 'closed by an admin' THEN 'closed' \
    WHEN p.end_reason = 'nobody is left' THEN 'abandoned' \
    WHEN p.end_reason = 'Conceded' AND cardinality(p.winners) > 0 THEN 'given_up' \
    WHEN cardinality(p.winners) > 0 THEN 'won' \
    WHEN p.end_reason = 'Draw' THEN 'drawn' \
    ELSE 'other' END";

/// Whether how the game `p` ended is all on record, as a condition over the ids
/// `unsettled`: the games being played and those that ended a moment ago.
///
/// Two statements write an end: the last piece of the record says when
/// ([`crate::records::append`]), and who won and why comes behind it
/// ([`crate::records::finish`]). Read between the two, a game that somebody won
/// would be one that ended in some other way. A game that is not among them and
/// says nothing never will: its engine or the gateway stopped, or it is from
/// before the reasons were kept.
pub(crate) fn settled(unsettled: &str) -> String {
    format!("(p.end_reason IS NOT NULL OR p.game_id <> ALL({unsettled}::text[]))")
}
