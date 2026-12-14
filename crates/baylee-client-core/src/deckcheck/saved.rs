//! Resolve a saved deck or format variant before checking it. A missing
//! card, leader or list must never leave a seemingly legal remainder.
use crate::deckbuilder::{MAX_DECK_CARDS, MAX_DECK_LINES};
use crate::lobby::DeckLegality;
use baylee_cards::formats::{self, DeckCards, PoolFacts, Report, Rules, Standing};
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
    let (report, _) = saved_overview(
        main,
        sideboard,
        commanders,
        baylee_cards::decks::by_name,
        Some(Rules {
            format,
            facts,
            list: None,
        }),
    );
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
    let expand = |rows: &[deckrow::Row]| {
        let mut cards = Vec::new();
        for row in rows {
            cards.extend(std::iter::repeat_n(
                index(&row.name)?,
                usize::try_from(row.count).ok()?,
            ));
        }
        Some(cards)
    };
    let check = || {
        let rules = rules?;
        if commanders.len() > MAX_DECK_LINES {
            return None;
        }
        let mut main = expand(&main)?;
        let side = expand(&side)?;
        let mut leaders = Vec::new();
        for name in commanders {
            let leader = index(name)?;
            let at = main.iter().position(|&card| card == leader)?;
            main.swap_remove(at);
            leaders.push(leader);
        }
        Some(formats::validate(
            DeckCards {
                main: &main,
                side: &side,
                leaders: &leaders,
            },
            rules,
        ))
    };
    (check().unwrap_or(unchecked), totals)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saves_flag_duplicates_and_council_bans_without_guessing_catalog_legality() {
        let main = ["99 Island".to_string(), "1 Sol Ring".to_string()];
        let check = |format, side: &[String]| saved_legality(format, &main, side, &[], None);
        assert_eq!(check("highlander", &[]).standing, "unknown");
        assert!(check("highlander", &["1 Sol Ring".into()]).illegal());
        assert!(check("euhighlander", &[]).illegal());
        assert_eq!(
            check("euhighlander", &["200000 Island".into()]).standing,
            "unknown"
        );
    }
}
