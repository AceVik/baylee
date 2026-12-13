//! Checking saved format variants alongside the active deck.
use super::{CardIndex, ChosenList, DeckBuilder, Report, Rules};
use crate::deckcheck::saved_overview;
use crate::prefs::{DeckFormatVariant, Preferences};

impl DeckFormatVariant {
    /// What a format switch would replace. The printing, finish and notes
    /// are preserved in exactly the same rows the deck editor saves.
    #[must_use]
    pub fn from_editor(deck: &DeckBuilder) -> Self {
        use crate::deckbuilder::Zone;
        Self {
            label: deck.format().into(),
            format: deck.format().into(),
            cards: deck.rows(Zone::Main),
            sideboard: deck.rows(Zone::Side),
            commanders: deck.commander_names(),
            banlist_id: deck.list().map(|list| list.id.clone()),
        }
    }

    /// Labels are descriptive. A changed card, printing, zone, note or
    /// banlist makes this an independent variant even in the same format.
    #[must_use]
    pub fn same_contents(&self, other: &Self) -> bool {
        self.format.eq_ignore_ascii_case(&other.format)
            && self.banlist_id == other.banlist_id
            && self.cards == other.cards
            && self.sideboard == other.sideboard
            && self.commanders == other.commanders
    }
}

impl Preferences {
    /// The save button captures an independent list. Saving the identical
    /// list twice has no effect, even if an earlier variant was deleted.
    pub fn capture_deck_variant(&mut self, key: &str, mut draft: DeckFormatVariant) {
        let variants = self.variants_for_deck(key);
        if variants.iter().any(|entry| draft.same_contents(entry)) {
            return;
        }
        let mut number = 1;
        while variants.iter().any(|entry| {
            entry.format.eq_ignore_ascii_case(&draft.format)
                && entry.label.eq_ignore_ascii_case(&draft.label)
        }) {
            number += 1;
            draft.label = format!("{} #{number}", draft.format);
        }
        self.upsert_deck_variant(key, draft);
    }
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
    fn saving_two_same_format_variants_preserves_both_and_deduplicates_repeat_saves() {
        let mut prefs = Preferences::default();
        let mut draft = variant();
        prefs.capture_deck_variant("deck", draft.clone());
        draft.sideboard.push("1 Island".into());
        prefs.capture_deck_variant("deck", draft.clone());
        prefs.capture_deck_variant("deck", draft);
        let saved = prefs.variants_for_deck("deck");
        assert_eq!(saved.len(), 2);
        assert_eq!(saved[0], variant());
        assert_ne!(saved[0].label, saved[1].label);
        assert!(!saved[0].same_contents(&saved[1]));
    }

    #[test]
    fn assigning_a_permanent_id_keeps_lists_despite_conflicting_labels() {
        let mut prefs = Preferences::default();
        let mut draft = variant();
        prefs.capture_deck_variant("new", draft.clone());
        draft.cards.push("1 Forest".into());
        prefs.capture_deck_variant("saved", draft);
        prefs.migrate_deck_variants("new", "saved");
        assert!(prefs.variants_for_deck("new").is_empty());
        let saved = prefs.variants_for_deck("saved");
        assert_eq!(saved.len(), 2);
        assert_eq!(saved[0].cards, ["1 Forest"]);
        assert!(saved[1].same_contents(&variant()));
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
