//! The page's numbers and places in words.

use std::time::Duration;

use super::answers::{Barred, Kind, Role, Seat, Stage};
use super::rows::{GameRow, Place};
use crate::cachefill::words::span;
use crate::i18n::{Lang, Phrase, ai_name};
use crate::lobby::shelf::format_label;
use crate::sizewords;

/// A share of something as a percentage: "7 %", "0.4 %".
#[must_use]
pub fn percent(lang: Lang, share: f64) -> String {
    let percent = (share * 100.0).max(0.0);
    let number = if percent < 9.95 {
        tenths(lang, percent)
    } else {
        format!("{percent:.0}")
    };
    match lang {
        Lang::En | Lang::Ja | Lang::Ko | Lang::ZhHans | Lang::ZhHant => format!("{number}%"),
        _ => format!("{number}\u{a0}%"),
    }
}

/// `value` with one decimal in `lang`'s way; a whole number loses its zero.
fn tenths(lang: Lang, value: f64) -> String {
    let text = format!("{value:.1}");
    text.strip_suffix(".0").map_or_else(
        || text.replace('.', &lang.decimal_mark().to_string()),
        str::to_owned,
    )
}

/// A number: "1.204", "12,5"; one decimal where it is not whole.
#[must_use]
pub fn number(lang: Lang, value: f64) -> String {
    let size = value.abs();
    let text = if (size * 10.0).round() % 10.0 == 0.0 || size >= 999.95 {
        lang.grouped(size.round() as u64)
    } else {
        tenths(lang, size)
    };
    if value < 0.0 && size >= 0.05 {
        format!("\u{2212}{text}")
    } else {
        text
    }
}

/// How long something took: "3.4 ms", "120 ms".
#[must_use]
pub fn millis(lang: Lang, ms: f64) -> String {
    let number = if ms < 9.95 {
        tenths(lang, ms.max(0.0))
    } else {
        format!("{ms:.0}")
    };
    Phrase::ManageMillis.fill(lang, &[&number])
}

/// How often something happens: "12/s".
#[must_use]
pub fn per_second(lang: Lang, rate: f64) -> String {
    let number = if rate < 9.95 {
        tenths(lang, rate.max(0.0))
    } else {
        format!("{rate:.0}")
    };
    Phrase::ManagePerSecond.fill(lang, &[&number])
}

/// Bytes: "1.2 GB".
#[must_use]
pub fn bytes(lang: Lang, bytes: u64) -> String {
    sizewords::size(lang, bytes)
}

/// Bytes a second: "3.2 MB/s".
#[must_use]
pub fn byte_rate(lang: Lang, rate: f64) -> String {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // saturates
    sizewords::rate(lang, rate.max(0.0) as u64)
}

/// A measurement in words, or that there is none.
#[must_use]
pub fn or_unknown<T>(lang: Lang, value: Option<T>, say: impl FnOnce(Lang, T) -> String) -> String {
    value.map_or_else(
        || Phrase::ManageUnknown.text(lang).to_owned(),
        |value| say(lang, value),
    )
}

/// A duration: "45 s", "12 min", "2 h 5 min", and from two days on "3 d 4 h".
#[must_use]
pub fn duration(lang: Lang, secs: u64) -> String {
    let hours = secs / 3600;
    if hours >= 48 {
        let parts = [(hours / 24).to_string(), (hours % 24).to_string()];
        return Phrase::ManageDays.fill(lang, &[&parts[0], &parts[1]]);
    }
    span(lang, Duration::from_secs(secs))
}

/// As what the reader administers the gateway.
#[must_use]
pub fn role(lang: Lang, role: Role) -> &'static str {
    match role {
        Role::Central => Phrase::ManageRoleCentral,
        Role::Gateway => Phrase::ManageRoleGateway,
    }
    .text(lang)
}

/// What kind of table it is.
#[must_use]
pub fn kind(lang: Lang, kind: Kind) -> &'static str {
    match kind {
        Kind::Room => Phrase::ManageKindRoom,
        Kind::Ranked => Phrase::ManageKindRanked,
        Kind::Adventure => Phrase::ManageKindAdventure,
        Kind::Challenge => Phrase::ManageKindChallenge,
        Kind::Tower => Phrase::ManageKindTower,
        Kind::Lab => Phrase::ManageKindLab,
        Kind::Draft => Phrase::StepDraft,
    }
    .text(lang)
}

/// How far a table is that is not being played.
#[must_use]
pub fn stage(lang: Lang, stage: Stage) -> Option<&'static str> {
    match stage {
        Stage::Waiting => Some(Phrase::RoomWaiting.text(lang)),
        Stage::Drafting => Some(Phrase::ManageDrafting.text(lang)),
        Stage::Playing => None,
    }
}

/// A table in one line: who sits there and what is still free, who opened it,
/// what is played, how one gets in, and since when.
#[must_use]
pub fn about(lang: Lang, row: &GameRow) -> String {
    let playing = row.stage == Stage::Playing;
    let free = row.seats.iter().filter(|seat| seat.free()).count();
    let there: Vec<String> = row
        .seats
        .iter()
        .filter(|seat| playing || !seat.free())
        .map(|seat| sitter(lang, seat))
        .collect();
    let mut about = vec![there.join(", ")];
    if !playing {
        if free > 0 {
            about.push(Phrase::ManageFreeChairs.fill(lang, &[&free.to_string()]));
        }
        if let Some(host) = &row.host {
            about.push(Phrase::ManageHostIs.fill(lang, &[host]));
        }
        let formats = row.formats.iter().map(|key| format_label(lang, key));
        about.push(formats.collect::<Vec<_>>().join(", "));
        about.extend(row.opens.clone());
        if row.locked {
            about.push(Phrase::PlayPassword.text(lang).to_owned());
        }
        if row.rematch {
            about.push(Phrase::PlayRematch.text(lang).to_owned());
        }
    }
    if let Some(age) = row.age {
        let since = if playing {
            Phrase::ManageAge
        } else {
            Phrase::ManageOpenFor
        };
        about.push(since.fill(lang, &[&duration(lang, age)]));
    }
    if row.spectators > 0 {
        about.push(Phrase::SpectatorCount.fill(lang, &[&row.spectators.to_string()]));
    }
    about.retain(|part| !part.is_empty());
    about.join(" · ")
}

/// Why a table at `stage` cannot be closed.
#[must_use]
pub fn unclosed(lang: Lang, stage: Stage, why: Barred) -> &'static str {
    if stage != Stage::Playing && why == Barred::NotPlaying {
        Phrase::ManageBarWaits.text(lang)
    } else {
        barred(lang, why)
    }
}

/// Why something cannot be done at a table.
#[must_use]
pub fn barred(lang: Lang, why: Barred) -> &'static str {
    match why {
        Barred::SwitchedOff => Phrase::ManageBarSwitchedOff,
        Barred::NotPlaying => Phrase::ManageBarNotPlaying,
        Barred::Starting => Phrase::ManageBarStarting,
        Barred::BeforeUpdate => Phrase::ManageBarBeforeUpdate,
        Barred::Seated => Phrase::ManageBarSeated,
        Barred::TwoHosts => Phrase::ManageBarTwoHosts,
        Barred::OwnRules => Phrase::ManageBarOwnRules,
    }
    .text(lang)
}

/// Where somebody is.
#[must_use]
pub fn place(lang: Lang, place: &Place) -> String {
    match place {
        Place::Playing(table) => Phrase::ManagePlaying.fill(lang, &[table]),
        Place::Watching(table) => Phrase::ManageWatching.fill(lang, &[table]),
        Place::Waiting(table) => Phrase::ManageWaiting.fill(lang, &[table]),
        Place::Lobby => Phrase::ManageLobby.text(lang).to_owned(),
    }
}

/// Who sits in a chair: a person's handle, a model's name, the house AI by its
/// strength, or the word for a ranked player, whom their host knows by no name.
#[must_use]
pub fn sitter(lang: Lang, seat: &Seat) -> String {
    if seat.kind == "ai" {
        let ai = seat.ai.as_deref().unwrap_or_default();
        return match ai_name(lang, ai) {
            Some(name) => name.to_owned(),
            None if ai.is_empty() => Phrase::SeatHouse.text(lang).to_owned(),
            None => ai.to_owned(),
        };
    }
    let model = seat.hosted.as_ref().map(|hosted| &hosted.label);
    if let Some(name) = seat.player.as_ref().or(seat.bridge.as_ref()).or(model) {
        return name.clone();
    }
    let ranked = seat
        .account_id
        .as_deref()
        .is_some_and(|id| id.starts_with("ranked/"));
    if ranked {
        Phrase::ManageRankedPlayer
    } else {
        Phrase::ManageUnnamed
    }
    .text(lang)
    .to_owned()
}
