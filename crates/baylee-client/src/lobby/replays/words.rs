//! A recorded game in words: its players, its day, what came of it.

use super::*;

/// The local offset from UTC, in seconds, now.
pub(super) fn local_offset() -> i32 {
    crate::wallclock::offset()
}

/// A day's heading: Today, Yesterday, else the date.
pub(super) fn day_heading(day: i64, today: i64, ms: u64, offset: i32, lang: Lang) -> String {
    match today - day {
        0 => ReplayPhrase::Today.text(lang).to_uppercase(),
        1 => ReplayPhrase::Yesterday.text(lang).to_uppercase(),
        _ => local_time(ms, offset)
            .map_or_else(String::new, |at| lang.month_day(at.date()).to_uppercase()),
    }
}

pub(super) fn local_time(ms: u64, offset: i32) -> Option<time::OffsetDateTime> {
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

/// What a row says of its players: "You (G) · Bob#0012 (Atraxa) · …".
pub(in crate::lobby) fn players_line(entry: &Entry, lang: Lang) -> String {
    entry
        .players
        .iter()
        .map(|p| {
            let name = if p.you {
                ReplayPhrase::You.text(lang).to_string()
            } else if let Some(level) = &p.house {
                house_name(lang, level)
            } else if p.ai_account() {
                client_core::aiplayers::named(&p.name, lang)
            } else if p.model {
                ReplayPhrase::LanguageModel.text(lang).to_string()
            } else if p.former {
                ReplayPhrase::FormerPlayer.text(lang).to_string()
            } else {
                p.name.clone()
            };
            let mark = entry.decks.iter().find(|d| d.seat == p.seat).and_then(|d| {
                d.commander.and_then(card_name).or_else(|| {
                    d.colours
                        .as_ref()
                        .filter(|c| !c.is_empty() && (p.you || entry.is_local()))
                        .cloned()
                })
            });
            match mark {
                Some(mark) => format!("{name} ({mark})"),
                None => name,
            }
        })
        .collect::<Vec<_>>()
        .join(" \u{b7} ")
}

/// Returns `(icon, accent_color)` for a replay `Outcome`.
pub(super) fn outcome_style(outcome: Outcome) -> (char, Color) {
    match outcome {
        Outcome::Won => ('\u{f091}', Color::srgb(0.32, 0.84, 0.52)),
        Outcome::Lost => ('\u{f714}', tokens::DANGER),
        Outcome::Draw => ('\u{f2b5}', tokens::GOLD),
        Outcome::Unfinished | Outcome::Unknown => ('\u{f252}', tokens::MUTED),
    }
}
