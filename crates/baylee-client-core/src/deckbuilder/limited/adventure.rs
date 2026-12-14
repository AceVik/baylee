//! An Adventure loadout is a single list of owned cards. Its caller supplies
//! the realm's size interval and translates registry identities back to counts.
use super::{Collection, Commander, DeckBuilder, Holding, PrintChoice, Zone};
use crate::deckbuilder::{BuildField, Entry, MAX_DECK_CARDS, PoolCard};
use std::{collections::BTreeMap, ops::RangeInclusive};

impl DeckBuilder {
    /// Open an independent editor from (card, owned, used) triples. Reject
    /// duplicate identities and impossible counts instead of dropping rows.
    /// An incomplete list can be edited but cannot be submitted.
    #[must_use]
    pub fn for_adventure(
        name: &str,
        cards: impl IntoIterator<Item = (PoolCard, u16, u16)>,
        size: RangeInclusive<usize>,
    ) -> Option<Self> {
        let minimum = u16::try_from(*size.start()).ok()?;
        let total = u16::try_from(*size.end()).ok()?;
        if minimum == 0 || size.is_empty() || u32::from(total) > MAX_DECK_CARDS {
            return None;
        }
        let mut pool = Vec::new();
        let mut stock = BTreeMap::new();
        let mut main = Vec::new();
        let mut room = total;
        for (card, copies, count) in cards {
            if count > copies {
                return None;
            }
            if copies == 0 {
                continue;
            }
            let holding = Holding {
                copies,
                print: PrintChoice::default(),
            };
            if stock.insert(card.index, holding).is_some() {
                return None;
            }
            if count > 0 {
                room = room.checked_sub(count)?;
                main.push(Entry {
                    slot: pool.len(),
                    count,
                    print: PrintChoice::default(),
                    note: None,
                });
            }
            pool.push(card);
        }
        if pool.is_empty() {
            return None;
        }
        // Keep the registry indices supplied by the caller. Resolving a
        // translated or alternate card name could silently change its slot.
        let mut builder = Self {
            name: crate::textbuf::TextBuffer::new(name),
            show_in_deck: true,
            ..Self::default()
        };
        builder.set_pool(pool, false);
        builder.main = main;
        builder.sort_zone(Zone::Main);
        builder.limited = Some(Collection::Adventure {
            limits: Commander {
                total,
                side: 0,
                stock,
            },
            minimum,
        });
        builder.focus_on(BuildField::Search);
        builder.recheck();
        Some(builder)
    }

    /// Whether this is an isolated Adventure loadout, with no sideboard.
    #[must_use]
    pub const fn adventure(&self) -> bool {
        matches!(self.limited, Some(Collection::Adventure { .. }))
    }

    /// The inclusive main-deck size range for this Adventure visit.
    #[must_use]
    pub fn adventure_size(&self) -> Option<RangeInclusive<usize>> {
        match &self.limited {
            Some(Collection::Adventure { limits, minimum }) => {
                Some(usize::from(*minimum)..=usize::from(limits.total))
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{deckbuilder::Coverage, i18n::Lang};

    fn row(name: &str, owned: u16, count: u16) -> (PoolCard, u16, u16) {
        let index = baylee_cards::decks::by_name(name).unwrap();
        let card = PoolCard {
            index: index.get(),
            name: name.into(),
            english_name: name.into(),
            basic_land: matches!(name, "Forest" | "Plains" | "Island"),
            commander: name == "General Tazri",
            coverage: Coverage::Implemented,
            ..PoolCard::default()
        };
        (card, owned, count)
    }

    fn editor() -> DeckBuilder {
        DeckBuilder::for_adventure(
            "Green Stompy",
            [
                row("Forest", 20, 20),
                row("General Tazri", 5, 4),
                row("Island", 36, 36),
                row("Plains", 22, 0),
                row("Lightning Bolt", 0, 0),
            ],
            60..=80,
        )
        .unwrap()
    }

    #[test]
    fn adventure_stock_limits_basic_lands_and_extra_spell_copies() {
        let mut deck = editor();
        assert!(deck.adventure() && deck.saveable() && !deck.dirty());
        assert_eq!(deck.adventure_size(), Some(60..=80));
        assert_eq!(deck.overview(Lang::En).count, "60 / 60–80");
        assert!(deck.overview(Lang::En).headline.contains("Adventure"));
        assert!(!deck.filtered());
        assert_eq!(deck.results().len(), 4);
        deck.set_text("Lightning Bolt");
        assert!(deck.results().is_empty());
        deck.set_text("Plains");
        assert_eq!(deck.results(), &[3]);
        deck.clear_filters();
        assert_eq!(deck.results().len(), 4);
        assert!(deck.slot_of("Lightning Bolt").is_none());
        assert!(!deck.can_add(0, Zone::Main));
        assert!(!deck.add(0, Zone::Main));
        assert!(deck.remove(0, Zone::Main));
        assert!(!deck.saveable());
        assert!(deck.problems(Lang::En).iter().any(|issue| issue.blocking));
        assert!(matches!(
            deck.report().problems.as_slice(),
            [baylee_cardtext::Problem::TooFew { have: 59, need: 60 }]
        ));
        assert!(deck.can_add(1, Zone::Main));
        assert!(deck.add(1, Zone::Main));
        assert!(deck.saveable() && deck.dirty());
        assert!(!deck.add(1, Zone::Main));
        assert!(deck.inspect(3).is_none());
        for _ in 0..20 {
            assert!(deck.window_add(Zone::Main));
        }
        assert!(!deck.can_add(3, Zone::Main));
        assert!(!deck.window_step(Zone::Main, true));
        assert!(deck.saveable());
        assert_eq!(deck.composition().0.len(), 80);
        assert!(deck.save().is_none());
    }

    #[test]
    fn adventure_cannot_move_cards_into_other_zones_or_load_library_rows() {
        let mut deck = editor();
        let original = deck.draft();
        deck.set_zone(Zone::Side);
        assert_eq!(deck.zone(), Zone::Main);
        assert!(!deck.add(3, Zone::Side));
        assert!(!deck.move_entry(0, Zone::Main, Zone::Side));
        assert!(!deck.set_commander(1));
        assert!(!deck.sync_limited_card_copies(deck.card(1).unwrap().index, 20));
        deck.open_import();
        deck.import_paste("60 Forest");
        assert!(deck.transfer().is_none());
        deck.load("other", "Other", &["80 Forest".into()], &[], &[]);
        deck.restore(&DeckBuilder::default().draft());
        deck.start_new();
        assert!(!deck.ask_pool_facts());
        deck.set_pool(vec![], true);
        deck.set_name("Other");
        assert_eq!(deck.draft(), original);
        let (main, side, leaders) = deck.composition();
        assert_eq!(main.len(), 60);
        assert!(side.is_empty() && leaders.is_empty());
    }

    #[test]
    fn closing_an_adventure_visit_preserves_the_classic_draft_and_pool() {
        let mut lobby = crate::lobby::Lobby::default();
        let regular = lobby.builder_mut();
        regular.set_pool(vec![row("Lightning Bolt", 1, 0).0], false);
        regular.set_name("Independent classic draft");
        assert!(regular.add(0, Zone::Main));
        let original = regular.draft();
        lobby.open_scoped_builder(editor());
        assert!(lobby.builder_mut().add(3, Zone::Main));
        lobby.builder_mut().saved(Some("unrelated-library-deck"));
        assert!(lobby.builder().dirty());
        assert!(lobby.builder().editing().is_none());
        assert!(lobby.builder().save().is_none());
        assert!(lobby.close_scoped_builder());
        let regular = lobby.builder();
        assert!(regular.dirty() && !regular.adventure());
        assert_eq!(regular.draft(), original);
        assert_eq!(regular.pool().len(), 1);
    }

    #[test]
    fn invalid_adventure_counts_and_duplicate_cards_cannot_silently_change_a_list() {
        let duplicates = [row("Forest", 20, 20), row("Forest", 20, 20)];
        assert!(DeckBuilder::for_adventure("test", duplicates, 60..=80).is_none());
        for (owned, used) in [(0, 1), (20, 21), (81, 81)] {
            assert!(
                DeckBuilder::for_adventure("test", [row("Forest", owned, used)], 60..=80).is_none()
            );
        }
    }
}
