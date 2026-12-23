//! The question in front of a search the card only offers.
//!
//! The rules that read a search fold "you may search" and "search for up to
//! two" into one flag, and a search with it still begins: its library is
//! looked through and shuffled whatever its player wanted. This module goes
//! over a face once it is read and writes the printed "may" as a clause
//! around the search.

use super::Tx;
use super::as_printed::without_reminders;

/// Whether every search this text prints is one its player may decline.
/// Where some are and some are not, nothing here tells which is which.
fn every_search_is_offered(oracle: &str) -> bool {
    let said = without_reminders(oracle).to_lowercase();
    let searches = ["search ", "searches "]
        .iter()
        .flat_map(|verb| said.match_indices(verb))
        .filter(|(at, _)| {
            let sentence = said[*at..].split('.').next().unwrap_or_default();
            sentence.contains("librar")
        })
        .count();
    searches > 0 && searches == said.matches("may search ").count()
}

/// The end of the group that opens at `open`, one past its closing brace.
pub(super) fn end_of_group(text: &str, open: usize) -> Option<usize> {
    let mut depth = 0_usize;
    for (at, c) in text[open..].char_indices() {
        match c {
            '{' => depth += 1,
            '}' => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    return Some(open + at + 1);
                }
            }
            _ => {}
        }
    }
    None
}

/// Whether what stands at `at` is already part of a clause somebody may
/// decline.
fn is_offered(text: &str, at: usize) -> bool {
    text.match_indices("Effect::MayDo")
        .filter(|(start, _)| *start < at)
        .filter_map(|(start, _)| end_of_group(text, start))
        .any(|end| end > at)
}

/// `text` with each search in it asked for first; `up_to` is whether the face
/// prints "up to" a number of cards.
fn offer_searches(text: &str, up_to: bool) -> String {
    let mut out = String::new();
    let mut rest = 0;
    while let Some(at) = ["Effect::SearchLibrary {", "Effect::SearchLibraryOf {"]
        .iter()
        .filter_map(|head| Some(rest + text[rest..].find(head)?))
        .min()
    {
        let Some(end) = end_of_group(text, at) else {
            break;
        };
        out.push_str(&text[rest..at]);
        rest = end;
        let search = &text[at..end];
        if is_offered(text, at) {
            out.push_str(search);
            continue;
        }
        // A yes is the whole "may": the search it leads to is not offered
        // again. For a stated quality it may still find less, or nothing (CR
        // 701.23b); for any cards only where the face says "up to".
        let search = if up_to && search.contains("filter: &Filter::Any,") {
            search.to_string()
        } else {
            search.replace("optional: true", "optional: false")
        };
        let searcher = search
            .split_once("library: ")
            .and_then(|(_, rel)| rel.split_once(','))
            .map(|(rel, _)| rel)
            .filter(|rel| *rel != "PlayerRel::You" && search.contains("owner_searches: true"));
        let offered = match searcher {
            Some(player) => {
                format!("Effect::MayDoFor {{ player: {player}, effects: &[{search}] }}")
            }
            None => format!("Effect::MayDo {{ effects: &[{search}] }}"),
        };
        out.push_str(&offered);
    }
    out.push_str(&text[rest..]);
    out
}

impl Tx<'_> {
    /// "You may search your library": whoever says no has not searched, so
    /// nobody looks through the library, it is not shuffled, and nothing that
    /// waits for a search happens.
    pub(super) fn ask_before_searching(&mut self, oracle: &str) {
        if every_search_is_offered(oracle) {
            let up_to = without_reminders(oracle)
                .to_lowercase()
                .contains("for up to ");
            for ability in &mut self.body.abilities {
                *ability = offer_searches(ability, up_to);
            }
        }
    }
}
