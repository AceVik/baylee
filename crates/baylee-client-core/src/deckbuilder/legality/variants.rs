//! Checking saved format variants alongside the active deck.
use super::{CardIndex, ChosenList, DeckBuilder, DeckCards, Report};
use crate::deckbuilder::{MAX_DECK_CARDS, MAX_DECK_LINES};
use crate::prefs::DeckFormatVariant;
use baylee_core::deckrow;

/// Parse once for both the label and the verdict. The row grammar also
/// serves imports and accepts far larger counts than a saved deck can hold.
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

fn unchecked() -> Report {
    let mut report = Report::default();
    report.unchecked.statuses = true;
    report
}

impl DeckBuilder {
    /// Validates a saved variant against its format and available catalog.
    #[must_use]
    pub fn validate_variant(&self, variant: &DeckFormatVariant) -> Report {
        self.variant_overview(variant).0
    }

    /// The verdict and the main/sideboard counts, including the leaders in
    /// the main count. Omit totals when the saved rows cannot be read.
    #[must_use]
    pub fn variant_overview(&self, variant: &DeckFormatVariant) -> (Report, Option<[u32; 2]>) {
        let (Some((main, count)), Some((side, side_count))) =
            (parse_zone(&variant.cards), parse_zone(&variant.sideboard))
        else {
            return (unchecked(), None);
        };
        let report = self
            .check_variant(variant, &main, &side)
            .unwrap_or_else(unchecked);
        (report, Some([count, side_count]))
    }

    /// Never drop an unresolved row or substitute a different list. Either
    /// could turn the incomplete remainder into a seemingly legal deck.
    fn check_variant(
        &self,
        variant: &DeckFormatVariant,
        main: &[deckrow::Row],
        side: &[deckrow::Row],
    ) -> Option<Report> {
        if variant.commanders.len() > MAX_DECK_LINES {
            return None;
        }
        let list = match &variant.banlist_id {
            Some(id) => Some(self.list().filter(|list| &list.id == id)?),
            None => None,
        };
        let format = list
            .and_then(ChosenList::required_format)
            .unwrap_or(&variant.format);
        let index = |name: &str| {
            let card = self.pool.get(self.slot_of(name)?)?;
            Some(CardIndex::new(card.index))
        };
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
        let mut main = expand(main)?;
        let side = expand(side)?;
        let mut leaders = Vec::new();
        for name in &variant.commanders {
            let leader = index(name)?;
            let at = main.iter().position(|&card| card == leader)?;
            main.swap_remove(at);
            leaders.push(leader);
        }
        Some(self.check_format(
            DeckCards {
                main: &main,
                side: &side,
                leaders: &leaders,
            },
            format,
            list.map(|list| list.rules.as_ref()),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_cards::formats::FREEFORM;
    use baylee_cardtext::Standing;

    fn variant() -> DeckFormatVariant {
        DeckFormatVariant {
            label: "Local".to_owned(),
            format: FREEFORM.into(),
            cards: vec![],
            sideboard: vec![],
            commanders: vec![],
            banlist_id: None,
        }
    }

    #[test]
    fn missing_cards_leaders_or_list_do_not_make_a_legal_remainder() {
        let b = DeckBuilder::new();
        let mut saved = variant();
        saved.cards.push("3 Island".to_owned());
        saved.sideboard.push("1 Counterspell".to_owned());
        let (report, totals) = b.variant_overview(&saved);
        assert_eq!(report.standing(), Standing::Unknown);
        assert_eq!(totals, Some([3, 1]));
        saved = variant();
        saved.commanders.push("Missing".to_owned());
        assert_eq!(b.validate_variant(&saved).standing(), Standing::Unknown);
        saved = variant();
        saved.banlist_id = Some("unavailable".into());
        assert_eq!(b.validate_variant(&saved).standing(), Standing::Unknown);
    }

    #[test]
    fn invalid_or_oversized_saved_rows_do_not_expand_or_show_partial_counts() {
        let b = DeckBuilder::new();
        for rows in [
            vec!["Island".to_owned()],
            vec!["1000000 Island".to_owned()],
            vec!["250 Island".to_owned(), "1 Plains".to_owned()],
            vec!["1 Island".to_owned(); MAX_DECK_LINES + 1],
        ] {
            let mut saved = variant();
            saved.sideboard = rows;
            let (report, totals) = b.variant_overview(&saved);
            assert_eq!(report.standing(), Standing::Unknown);
            assert_eq!(totals, None);
        }
        assert_eq!(parse_zone(&["250 Island".to_owned()]).unwrap().1, 250);
    }
}
