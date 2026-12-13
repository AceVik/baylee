//! Checking saved format variants alongside the active deck.
use super::{CardIndex, ChosenList, DeckBuilder, Report, Rules};
use crate::deckcheck::saved_overview;
use crate::prefs::DeckFormatVariant;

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
        saved_overview(
            &variant.cards,
            &variant.sideboard,
            &variant.commanders,
            |name| Some(CardIndex::new(self.pool.get(self.slot_of(name)?)?.index)),
            self.variant_rules(variant),
        )
    }

    /// An unavailable list cannot be replaced by the current list.
    fn variant_rules<'a>(&'a self, variant: &'a DeckFormatVariant) -> Option<Rules<'a>> {
        let list = match &variant.banlist_id {
            Some(id) => Some(self.list().filter(|list| &list.id == id)?),
            None => None,
        };
        let format = list
            .and_then(ChosenList::required_format)
            .unwrap_or(&variant.format);
        Some(Rules {
            format,
            facts: self.pool_facts().map(AsRef::as_ref),
            list: list.map(|list| list.rules.as_ref()),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::deckbuilder::MAX_DECK_LINES;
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
        let mut saved = variant();
        saved.cards.push("250 Island".to_owned());
        assert_eq!(b.variant_overview(&saved).1, Some([250, 0]));
    }
}
