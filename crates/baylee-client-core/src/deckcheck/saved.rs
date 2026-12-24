//! Resolve a saved deck or format variant before checking it. A missing
//! card, leader or list must never leave a seemingly legal remainder.
use crate::deckbuilder::{MAX_DECK_CARDS, MAX_DECK_LINES};
use crate::lobby::DeckLegality;
use baylee_cards::decks::{DeckCard, LoadedDeck};
use baylee_cards::formats::{self, ListRules, PoolFacts, Report, Rules, Standing};
use baylee_core::{deckrow, ids::CardIndex};

/// Recheck the stored rows against the active catalog, where available.
/// A draft may always be saved even if the format check fails.
#[must_use]
pub fn saved_legality(
    format: &str,
    main: &[String],
    sideboard: &[String],
    commanders: &[String],
    facts: Option<&PoolFacts>,
) -> DeckLegality {
    let report = saved_report(format, main, sideboard, commanders, facts);
    DeckLegality {
        standing: match report.standing() {
            Standing::Legal => "legal",
            Standing::Illegal => "illegal",
            Standing::Unknown => "unknown",
        }
        .into(),
        problems: report.problems,
    }
}

/// Keep partial checks visible in a room, even alongside definite violations.
#[must_use]
pub fn saved_report(
    format: &str,
    main: &[String],
    sideboard: &[String],
    commanders: &[String],
    facts: Option<&PoolFacts>,
) -> Report {
    saved_report_under(format, main, sideboard, commanders, facts, None)
}

/// [`saved_report`] with a list in the place of the format's bans; an empty
/// one lifts them.
#[must_use]
pub fn saved_report_under(
    format: &str,
    main: &[String],
    sideboard: &[String],
    commanders: &[String],
    facts: Option<&PoolFacts>,
    list: Option<&ListRules>,
) -> Report {
    saved_overview(
        main,
        sideboard,
        commanders,
        baylee_cards::decks::by_name,
        Some(Rules {
            format,
            facts,
            list,
        }),
    )
    .0
}

/// Count before expanding. The import grammar admits larger quantities than
/// a saved zone may hold. Keep totals even if the registry lacks a name.
fn parse_zone(rows: &[String]) -> Option<(Vec<deckrow::Row>, u32)> {
    if rows.len() > MAX_DECK_LINES {
        return None;
    }
    let mut total = 0_u32;
    let mut parsed = Vec::with_capacity(rows.len());
    for line in rows {
        let row = deckrow::parse(line).ok()?;
        total = total.checked_add(row.count)?;
        if total > MAX_DECK_CARDS {
            return None;
        }
        parsed.push(row);
    }
    Some((parsed, total))
}

/// Resolve the bounded deck used for offline team checks.
#[must_use]
pub fn saved_deck(main: &[String], side: &[String], commanders: &[String]) -> Option<LoadedDeck> {
    let (main, _) = parse_zone(main)?;
    let (side, _) = parse_zone(side)?;
    resolve(&main, &side, commanders, baylee_cards::decks::by_name)
}

fn resolve(
    main: &[deckrow::Row],
    side: &[deckrow::Row],
    commanders: &[String],
    index: impl Fn(&str) -> Option<CardIndex>,
) -> Option<LoadedDeck> {
    if commanders.len() > MAX_DECK_LINES {
        return None;
    }
    let expand = |rows: &[deckrow::Row]| {
        let mut cards = Vec::new();
        for row in rows {
            cards.extend(std::iter::repeat_n(
                DeckCard::chosen(index(&row.name)?, &row.print),
                usize::try_from(row.count).ok()?,
            ));
        }
        Some(cards)
    };
    let mut main = expand(main)?;
    let mut leaders = Vec::new();
    for name in commanders {
        let leader = index(name)?;
        let at = main.iter().position(|card| card.index == leader)?;
        leaders.push(main.swap_remove(at));
    }
    Some(LoadedDeck {
        name: String::new(),
        main,
        sideboard: expand(side)?,
        commanders: leaders,
    })
}

pub(crate) fn saved_overview(
    main: &[String],
    side: &[String],
    commanders: &[String],
    index: impl Fn(&str) -> Option<CardIndex>,
    rules: Option<Rules<'_>>,
) -> (Report, Option<[u32; 2]>) {
    let mut unchecked = Report::default();
    unchecked.unchecked.statuses = true;
    let (Some((main, count)), Some((side, side_count))) = (parse_zone(main), parse_zone(side))
    else {
        return (unchecked, None);
    };
    let totals = Some([count, side_count]);
    let report = rules.and_then(|rules| {
        let deck = resolve(&main, &side, commanders, index)?;
        Some(formats::validate_loaded(&deck, rules))
    });
    (report.unwrap_or(unchecked), totals)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offline_warnings_keep_circled_colours_when_resolving_a_saved_deck() {
        let report = saved_report(
            "commander",
            &[
                "1 Thalia, Guardian of Thraben".into(),
                "98 Plains".into(),
                "1 Cryptic Spires circles=WU".into(),
            ],
            &[],
            &["Thalia, Guardian of Thraben".into()],
            None,
        );
        assert!(report.unchecked.statuses);
        assert_eq!(
            report.problems,
            [baylee_cardtext::Problem::OutsideIdentity {
                card: baylee_cards::decks::by_name("Cryptic Spires")
                    .unwrap()
                    .get(),
            }]
        );
    }

    #[test]
    fn saves_flag_duplicates_and_council_bans_without_guessing_catalog_legality() {
        let main = ["99 Island".to_string(), "1 Mind Stone".to_string()];
        let check = |format, side: &[String]| saved_legality(format, &main, side, &[], None);
        assert_eq!(check("highlander", &[]).standing, "unknown");
        assert!(check("highlander", &["1 Mind Stone".into()]).illegal());
        assert_eq!(
            check("highlander", &["200000 Island".into()]).standing,
            "unknown"
        );
        let ring = ["99 Island".to_string(), "1 Sol Ring".to_string()];
        for name in ["highlander", "euhighlander"] {
            assert!(
                saved_legality(name, &ring, &[], &[], None).illegal(),
                "{name}: a ban the council names needs no catalog"
            );
        }
    }
}
