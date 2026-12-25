//! A recorded game in words: its players, its day, what came of it.

#[allow(clippy::wildcard_imports)] // the replays' own vocabulary
use super::*;
use baylee_client_core::replay::library::Player;

/// The local offset from UTC, in seconds, now.
pub(in crate::lobby) fn local_offset() -> i32 {
    crate::wallclock::offset()
}

pub(in crate::lobby) fn local_time(ms: u64, offset: i32) -> Option<time::OffsetDateTime> {
    let utc = time::OffsetDateTime::from_unix_timestamp(i64::try_from(ms / 1000).ok()?).ok()?;
    Some(utc.to_offset(time::UtcOffset::from_whole_seconds(offset).ok()?))
}

/// A house seat in a replay's list. A record keeps the level's wire spelling, so
/// the reader's word for it comes from here, and a spelling this client does not
/// know is shown as the record has it.
pub(super) fn house_name(lang: Lang, level: &str) -> String {
    if level.is_empty() {
        return ReplayPhrase::House.text(lang).to_string();
    }
    let named = baylee_client_core::i18n::ai_name(lang, level).unwrap_or(level);
    ReplayPhrase::HouseLevel.fill(lang, &[named])
}

/// Who sat there, in the reader's words.
pub(in crate::lobby) fn seat_name(player: &Player, lang: Lang) -> String {
    if player.you {
        ReplayPhrase::You.text(lang).to_string()
    } else if let Some(level) = &player.house {
        house_name(lang, level)
    } else if player.ai_account() {
        client_core::aiplayers::named(&player.name, lang)
    } else if player.model {
        ReplayPhrase::LanguageModel.text(lang).to_string()
    } else if player.former {
        ReplayPhrase::FormerPlayer.text(lang).to_string()
    } else {
        client_core::social::text::clean_name(&player.name)
    }
}

/// What is known of the deck a player played: its commander's name, and its
/// colours where they are no secret.
pub(in crate::lobby) fn seat_deck(entry: &Entry, player: &Player) -> (Option<String>, String) {
    let Some(deck) = entry.decks.iter().find(|deck| deck.seat == player.seat) else {
        return (None, String::new());
    };
    let colours = deck
        .colours
        .clone()
        .filter(|_| player.you || entry.is_local());
    (
        deck.commander.and_then(card_name),
        colours.unwrap_or_default(),
    )
}
