//! What a format is called and what is wrong with a deck, in English: for a
//! refusal's `error`, a log and a program that reads neither the problems nor
//! the client's own words (`baylee_client_core::deckcheck`).

use baylee_cardtext::Problem;
use baylee_core::ids::CardIndex;

use super::{HIGHLANDER, canonical_format};

/// A paper format's own name, and any other key as it is written.
#[must_use]
pub fn english_name(format: &str) -> &str {
    match canonical_format(format) {
        "standard" => "Standard",
        "pioneer" => "Pioneer",
        "modern" => "Modern",
        "legacy" => "Legacy",
        "vintage" => "Vintage",
        "pauper" => "Pauper",
        "commander" => "Commander",
        "duel" => "Duel Commander",
        "premodern" => "Premodern",
        "oathbreaker" => "Oathbreaker",
        "paupercommander" => "Pauper Commander",
        HIGHLANDER => "European Highlander",
        other => other,
    }
}

/// How many problems [`in_english`] names before it only counts them.
const NAMED: usize = 5;

/// What is wrong with a deck, in one line: the first few problems, and how
/// many more there are.
#[must_use]
pub fn in_english(problems: &[Problem]) -> String {
    let mut said: Vec<String> = problems.iter().take(NAMED).map(|p| one(*p)).collect();
    if let Some(more) = problems.len().checked_sub(NAMED).filter(|more| *more > 0) {
        said.push(format!("and {more} more"));
    }
    said.join(", ")
}

fn one(problem: Problem) -> String {
    let card = |n: u32| {
        crate::by_index(CardIndex::new(n))
            .map_or_else(|| format!("card #{n}"), |def| def.name().to_string())
    };
    let cards = |n: u32| {
        if n == 1 {
            "1 card".to_owned()
        } else {
            format!("{n} cards")
        }
    };
    match problem {
        Problem::UnknownCard { card: n } => format!("card #{n} is no card this build knows"),
        Problem::TooFew { have, need } => {
            format!("it holds {} and needs at least {need}", cards(have))
        }
        Problem::WrongSize { have, need } => {
            format!("it holds {} and must hold exactly {need}", cards(have))
        }
        Problem::TooManyCopies {
            card: n,
            have,
            limit,
        } => format!("{} is in it {have} times and may be {limit}", card(n)),
        Problem::SideboardTooBig { have, limit } => {
            format!("the sideboard holds {} and may hold {limit}", cards(have))
        }
        Problem::Leaders { have } => format!("it has {have} commanders and needs one or two"),
        Problem::NotALeader { card: n } => format!("{} may not be a commander", card(n)),
        Problem::CannotLeadTogether { card: a, with: b } => {
            format!("{} and {} may not lead together", card(a), card(b))
        }
        Problem::OutsideIdentity { card: n } => {
            format!("{} is outside the commanders' colors", card(n))
        }
        Problem::LeadersNotTaken => "the format has no commanders".to_owned(),
        Problem::TeamOverlap => "the partners' decks share a card they may not share".to_owned(),
        Problem::Banned { card: n } => format!("{} is banned", card(n)),
        Problem::Restricted { card: n, have } => {
            format!(
                "{} is restricted to one copy and is in it {have} times",
                card(n)
            )
        }
        Problem::NotLegal { card: n } => format!("{} is not in the format", card(n)),
        Problem::ListBanned { card: n } => format!("{} is banned by the list", card(n)),
        Problem::ListRestricted { card: n, have } => format!(
            "{} is restricted to one copy by the list and is in it {have} times",
            card(n)
        ),
        Problem::ListBannedAsCommander { card: n } => {
            format!("the list bans {} as a commander", card(n))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_list_of_problems_is_counted_and_not_recited() {
        let card = crate::decks::by_name("Sol Ring").unwrap().get();
        let problems = [Problem::Banned { card }; 7];
        assert_eq!(
            in_english(&problems[..2]),
            "Sol Ring is banned, Sol Ring is banned"
        );
        assert!(in_english(&problems).ends_with("Sol Ring is banned, and 2 more"));
        assert!(!in_english(&problems[..5]).contains("more"));
        assert_eq!(in_english(&[]), "");
    }

    #[test]
    fn a_format_is_called_by_its_own_name() {
        assert_eq!(english_name("euhighlander"), "European Highlander");
        assert_eq!(english_name("duel"), "Duel Commander");
        assert_eq!(english_name("tlr"), "tlr");
    }
}
