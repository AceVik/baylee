//! An Adventure loadout is a single list of owned cards. Its caller supplies
//! the realm's size interval and translates registry identities back to counts.
use super::{Collection, Commander, DeckBuilder, Holding, PrintChoice, Zone};
use crate::deckbuilder::{BuildField, Entry, MAX_DECK_CARDS, PoolCard};
use baylee_core::ids::CardIndex;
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
        Self::adventure_editor(name, cards, size, false)
    }

    fn adventure_editor(
        name: &str,
        cards: impl IntoIterator<Item = (PoolCard, u16, u16)>,
        size: RangeInclusive<usize>,
        repair: bool,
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
            if count > copies && !repair {
                return None;
            }
            if copies == 0 && count == 0 {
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

    /// Whether this is an isolated single list with no sideboard zone: an
    /// Adventure loadout, or the deck of a draft ([`Self::drafted`]).
    #[must_use]
    pub const fn adventure(&self) -> bool {
        matches!(
            self.limited,
            Some(
                Collection::Adventure { .. } | Collection::Expedition { .. } | Collection::Draft(_)
            )
        )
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

    /// Open a fixed-size Adventure Commander list. The session supplies the
    /// per-card limits, including ownership, identity and copy restrictions.
    #[must_use]
    pub fn for_expedition(
        name: &str,
        cards: impl IntoIterator<Item = (PoolCard, u16, u16)>,
        size: usize,
        leader: CardIndex,
        extras: u8,
    ) -> Option<Self> {
        let mut builder = Self::adventure_editor(name, cards, size..=size, true)?;
        let slot = builder.slot_of_index(leader.get())?;
        if builder.count_of(slot, Zone::Main) != 1
            || !builder.card(slot)?.commander
            || usize::try_from(builder.counts().main).ok()? != size
        {
            return None;
        }
        let Some(Collection::Adventure { mut limits, .. }) = builder.limited.take() else {
            return None;
        };
        limits.stock.get_mut(&leader.get())?.copies = 1;
        builder.commanders = vec![slot];
        builder.limited = Some(Collection::Expedition {
            limits,
            extras: u16::from(extras),
        });
        builder.recheck();
        Some(builder)
    }

    /// Whether this Adventure visit uses a fixed commander.
    #[must_use]
    pub const fn expedition(&self) -> bool {
        matches!(self.limited, Some(Collection::Expedition { .. }))
    }

    /// The number of nonbasic copies beyond singleton and the permitted total.
    #[must_use]
    pub fn expedition_copies(&self) -> Option<(u16, u16)> {
        let Some(Collection::Expedition { extras, .. }) = &self.limited else {
            return None;
        };
        let used = self
            .main
            .iter()
            .filter(|entry| self.card(entry.slot).is_some_and(|card| !card.basic_land))
            .map(|entry| entry.count.saturating_sub(1))
            .sum();
        Some((used, *extras))
    }

    /// The aggregate copy budget binds only a nonbasic card already in use.
    #[must_use]
    pub fn expedition_copy_limit(&self, slot: usize) -> bool {
        self.expedition_copies().is_some_and(|(used, limit)| {
            used >= limit
                && self.card(slot).is_some_and(|card| !card.basic_land)
                && self.count_of(slot, Zone::Main) > 0
        })
    }

    /// The fixed commander is already counted once in the main deck.
    #[must_use]
    pub fn fixed_commander(&self, slot: usize) -> bool {
        self.expedition() && self.is_commander(slot)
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
    fn expedition_locks_the_commander_and_counts_extra_copies_across_cards() {
        let leader = baylee_cards::decks::by_name("General Tazri").unwrap();
        let mut deck = DeckBuilder::for_expedition(
            "Expedition",
            [
                row("General Tazri", 1, 1),
                row("Forest", 4, 2),
                row("Lightning Bolt", 2, 1),
                row("Island", 4, 1),
                row("Sol Ring", 2, 0),
            ],
            5,
            leader,
            1,
        )
        .unwrap();
        let fixed = deck.slot_of_index(leader.get()).unwrap();
        let first = deck.slot_of("Lightning Bolt").unwrap();
        let second = deck.slot_of("Sol Ring").unwrap();
        let basic = deck.slot_of("Forest").unwrap();
        assert!(deck.adventure() && deck.expedition() && deck.saveable());
        assert_eq!(deck.counts().main, 5);
        assert_eq!(deck.composition().2, [leader]);
        assert_eq!(deck.composition().0.len(), 4);
        assert!(!deck.remove(fixed, Zone::Main));
        assert!(!deck.remove_at(deck.commander_row(fixed).unwrap(), Zone::Main));
        assert!(!deck.add(fixed, Zone::Main));
        deck.remove_commander(fixed);
        deck.clear_commander();
        assert_eq!(deck.commanders(), &[fixed]);

        assert!(deck.remove(basic, Zone::Main));
        assert!(!deck.saveable());
        assert!(deck.add(first, Zone::Main));
        assert_eq!(deck.expedition_copies(), Some((1, 1)));
        assert!(deck.saveable());
        assert!(deck.remove(basic, Zone::Main));
        assert!(deck.add(second, Zone::Main));
        assert!(deck.remove(deck.slot_of("Island").unwrap(), Zone::Main));
        assert!(deck.expedition_copy_limit(second));
        assert!(!deck.add(second, Zone::Main));
        assert!(deck.remove(first, Zone::Main));
        assert_eq!(deck.expedition_copies(), Some((0, 1)));
        assert!(deck.add(second, Zone::Main));
        assert!(deck.add(basic, Zone::Main));
        assert!(deck.saveable());
        assert_eq!(deck.expedition_copies(), Some((1, 1)));
    }

    #[test]
    fn expedition_can_repair_a_deck_after_its_extra_copy_permission_changes() {
        let leader = baylee_cards::decks::by_name("General Tazri").unwrap();
        let mut deck = DeckBuilder::for_expedition(
            "Expedition",
            [
                row("General Tazri", 1, 1),
                row("Forest", 4, 2),
                row("Lightning Bolt", 1, 2),
            ],
            5,
            leader,
            0,
        )
        .unwrap();
        let spell = deck.slot_of("Lightning Bolt").unwrap();
        let basic = deck.slot_of("Forest").unwrap();
        assert_eq!(deck.expedition_copies(), Some((1, 0)));
        assert!(!deck.saveable());
        assert!(deck.overview(Lang::En).problems[0].text.contains("budget"));
        assert!(deck.remove(spell, Zone::Main));
        assert!(!deck.add(spell, Zone::Main));
        assert!(deck.add(basic, Zone::Main));
        assert!(deck.saveable());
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
