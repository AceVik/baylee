//! Composition of the main deck; sideboards never alter opening-hand odds.
use super::{DeckBuilder, PoolCard, Rarity, Zone};
use baylee_cards_dsl::KeywordSet;
use baylee_core::ids::CardIndex;
use baylee_core::types::{SupertypeSet, TypeSet};
use std::collections::{BTreeMap, BTreeSet};

/// Library counts for a probability estimate; commanders and sideboard are excluded.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LibraryStatistics {
    /// Cards in the library.
    pub cards: u32,
    /// Lands in the library.
    pub lands: u32,
    /// Nonlands with mana value at most two.
    pub early: u32,
    /// Detected sources of each colour, WUBRG. A source may appear in several counts.
    pub sources: [u32; 5],
}

impl LibraryStatistics {
    /// Probability of drawing at least `wanted` lands in `draws` cards, without replacement.
    /// Returns none if the library does not contain enough cards.
    #[must_use]
    pub fn lands_at_least(self, draws: u32, wanted: u32) -> Option<f64> {
        self.hits_at_least(self.lands, draws, wanted)
    }

    /// Chance of drawing a detected source of each colour, in WUBRG order.
    /// Each colour is evaluated separately, since the same source can count
    /// towards several colours. This does not predict mana available in play.
    #[must_use]
    pub fn source_odds(self, draws: u32) -> Option<[f64; 5]> {
        let mut odds = [0.0; 5];
        for (probability, copies) in odds.iter_mut().zip(self.sources) {
            *probability = self.hits_at_least(copies, draws, 1)?;
        }
        Some(odds)
    }

    /// The same draw without replacement, for any set of matching cards.
    pub(super) fn hits_at_least(self, matching: u32, draws: u32, wanted: u32) -> Option<f64> {
        if draws > self.cards || matching > self.cards || draws > super::MAX_DECK_CARDS {
            return None;
        }
        if wanted == 0 || draws.saturating_sub(self.cards - matching) >= wanted {
            return Some(1.0);
        }
        if wanted > matching.min(draws) {
            return Some(0.0);
        }
        let mut probabilities = vec![0.0; draws as usize + 1];
        probabilities[0] = 1.0;
        for drawn in 0..draws {
            let remaining = f64::from(self.cards - drawn);
            for successes in (0..=drawn).rev() {
                let p = probabilities[successes as usize];
                let hits_left = matching.saturating_sub(successes);
                let other_drawn = drawn - successes;
                let other_left = (self.cards - matching).saturating_sub(other_drawn);
                probabilities[successes as usize + 1] += p * f64::from(hits_left) / remaining;
                probabilities[successes as usize] = p * f64::from(other_left) / remaining;
            }
        }
        Some(
            probabilities
                .iter()
                .skip(wanted as usize)
                .sum::<f64>()
                .clamp(0.0, 1.0),
        )
    }

    /// Opening seven before mulligans. The three entries describe at least two
    /// lands, two to four lands, and at least one early nonland respectively.
    #[must_use]
    pub fn opening_odds(self) -> Option<[f64; 3]> {
        let two = self.lands_at_least(7, 2)?;
        let five = self.lands_at_least(7, 5)?;
        let cheap = self.hits_at_least(self.early, 7, 1)?;
        Some([two, (two - five).max(0.0), cheap])
    }
}

/// Conservative text-based estimate, not the card's colour identity: symbols in
/// costs and rules that do not add mana are not sources. Conditional abilities,
/// fetches and unusual production text can be missed.
fn source_colours(card: &PoolCard) -> [bool; 5] {
    let mut found = [false; 5];
    if card.basic_land {
        let basic = card
            .english_name
            .strip_prefix("Snow-Covered ")
            .unwrap_or(&card.english_name);
        found = ["Plains", "Island", "Swamp", "Mountain", "Forest"].map(|land| land == basic);
    }
    let oracle = baylee_cards::generated_oracle::ORACLE
        .get(card.index as usize)
        .and_then(|faces| faces.first())
        .copied()
        .unwrap_or(&card.oracle_text);
    for line in oracle.lines() {
        let Some((_, added)) = line.split_once("Add ") else {
            continue;
        };
        let added = added.split('.').next().unwrap_or(added);
        if added.contains("any color") || added.contains("any colour") {
            found.fill(true);
        }
        for (i, colour) in ["{W}", "{U}", "{B}", "{R}", "{G}"].iter().enumerate() {
            found[i] |= added.contains(colour);
        }
    }
    found
}

fn add_card(out: &mut LibraryStatistics, card: &PoolCard, count: u32) {
    out.cards += count;
    if card.is("Land") {
        out.lands += count;
    } else if card.cmc <= 2 {
        out.early += count;
    }
    for (total, present) in out.sources.iter_mut().zip(source_colours(card)) {
        if present {
            *total += count;
        }
    }
}

impl DeckBuilder {
    /// The actual library represented by the resolved main deck.
    #[must_use]
    pub fn library_statistics(&self) -> LibraryStatistics {
        let mut out = LibraryStatistics::default();
        for (card, count) in self.library_rows() {
            add_card(&mut out, card, count);
        }
        out
    }

    /// Omit just one copy per commander, even across different printings.
    pub(super) fn library_rows(&self) -> impl Iterator<Item = (&PoolCard, u32)> {
        let mut commanders: BTreeMap<usize, u32> =
            self.commanders().iter().map(|&slot| (slot, 1)).collect();
        self.entries(Zone::Main).iter().filter_map(move |entry| {
            let card = self.card(entry.slot)?;
            let count = u32::from(entry.count);
            let skip = commanders.get_mut(&entry.slot).map_or(0, |left| {
                let n = (*left).min(count);
                *left -= n;
                n
            });
            (count > skip).then_some((card, count - skip))
        })
    }

    /// Comparable saved variant, only when every main row and commander resolves.
    #[must_use]
    pub fn variant_library_statistics(
        &self,
        variant: &crate::prefs::DeckFormatVariant,
    ) -> Option<LibraryStatistics> {
        if variant.cards.len() > super::MAX_DECK_LINES
            || variant.commanders.len() > super::MAX_DECK_LINES
        {
            return None;
        }
        let mut counts = BTreeMap::<usize, u32>::new();
        let mut total = 0_u32;
        for line in &variant.cards {
            let row = baylee_core::deckrow::parse(line).ok()?;
            total = total.checked_add(row.count)?;
            if total > super::MAX_DECK_CARDS {
                return None;
            }
            *counts.entry(self.slot_of(&row.name)?).or_default() += row.count;
        }
        for name in &variant.commanders {
            let count = counts.get_mut(&self.slot_of(name)?)?;
            *count = count.checked_sub(1)?;
        }
        let mut out = LibraryStatistics::default();
        for (slot, count) in counts {
            add_card(&mut out, self.card(slot)?, count);
        }
        Some(out)
    }
}

/// Main-deck statistics. Only rarity depends on the chosen printing.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Statistics {
    /// Distinct rules identities in the main deck.
    pub unique: usize,
    /// Quantity-weighted nonland mana value; absent for all-land decks.
    pub average_mana: Option<f64>,
    /// Sum of nonland mana values, counting each copy.
    pub total_mana: u64,
    /// Number of instant or flash nonlands. Absent without matching definitions.
    pub instant_speed: Option<u32>,
    /// Number of legendary cards. Absent without matching definitions.
    pub legendary: Option<usize>,
    /// Common, uncommon, rare and mythic or special printings.
    pub rarities: [u32; 4],
    /// Fraction of main-deck cards that are lands.
    pub land_share: Option<f64>,
    /// Probability of at least one land in seven cards without replacement,
    /// before mulligans; absent for decks smaller than seven.
    pub opening_land: Option<f64>,
}

impl DeckBuilder {
    /// Main-deck composition includes commanders. Opening hands exclude them.
    #[must_use]
    pub fn statistics(&self) -> Statistics {
        let counts = self.counts();
        let mut slots = BTreeSet::new();
        let mut total_mana = 0_u64;
        let mut instant_speed = 0;
        let mut legendary = 0;
        let mut rarities = [0; 4];
        let mut complete = counts.main > 0 && self.missing().is_empty();
        let mut nonlands = 0_u32;
        for entry in self.entries(Zone::Main) {
            let Some(card) = self.card(entry.slot) else {
                complete = false;
                continue;
            };
            slots.insert(card.index);
            let bucket = match self.entry_rarity(entry) {
                Rarity::Common => 0,
                Rarity::Uncommon => 1,
                Rarity::Rare => 2,
                Rarity::Mythic | Rarity::Special | Rarity::Bonus => 3,
            };
            rarities[bucket] += u32::from(entry.count);
            if !card.is("Land") {
                total_mana += u64::from(entry.count) * u64::from(card.cmc);
                nonlands += u32::from(entry.count);
            }
            // Text in a card's language can mention Flash without granting
            // it, or describe Flashback. Read the actual front face instead.
            let Some(def) = baylee_cards::by_index(CardIndex::new(card.index))
                .filter(|def| def.oracle_id == card.oracle_id)
            else {
                complete = false;
                continue;
            };
            let front = &def.faces[0];
            if !card.is("Land")
                && (front.types.contains(TypeSet::INSTANT)
                    || def.keywords_for_face(0).contains(KeywordSet::FLASH))
            {
                instant_speed += u32::from(entry.count);
            }
            if front.supertypes.contains(SupertypeSet::LEGENDARY) {
                legendary += usize::from(entry.count);
            }
        }
        Statistics {
            unique: slots.len(),
            average_mana: (nonlands > 0).then(|| total_mana as f64 / f64::from(nonlands)),
            total_mana,
            instant_speed: (complete && nonlands > 0).then_some(instant_speed),
            legendary: complete.then_some(legendary),
            rarities,
            land_share: (counts.main > 0).then(|| f64::from(counts.lands) / f64::from(counts.main)),
            opening_land: self.library_statistics().lands_at_least(7, 1),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::deckbuilder::{Coverage, PoolCard};

    #[test]
    fn main_deck_uses_front_face_keywords_in_every_locale() {
        use baylee_core::generated::index::{
            COUNTERSPELL, FOREST, SERRA_ANGEL, VENSER_SHAPER_SAVANT,
        };
        let mut deck = DeckBuilder::new();
        let rows = [VENSER_SHAPER_SAVANT, COUNTERSPELL, SERRA_ANGEL, FOREST].map(|index| {
            let def = baylee_cards::by_index(index).unwrap();
            let mut row = PoolCard::from_registry(&baylee_cards::pool::row_without_partners(def));
            row.type_line = "Créature".into();
            row.oracle_text = "Flashback".into();
            row
        });
        deck.set_pool(rows.to_vec(), true);
        for slot in [0, 0, 1, 2, 3] {
            assert!(deck.add(slot, Zone::Main));
        }
        assert!(deck.add(1, Zone::Side));
        let stats = deck.statistics();
        assert_eq!(stats.legendary, Some(2));
        assert_eq!(stats.instant_speed, Some(3));
        assert_eq!(stats.rarities.iter().sum::<u32>(), 5);
        assert_eq!(stats.total_mana, 15);
        let mut stale = rows.to_vec();
        stale[0].oracle_id.clear();
        deck.set_pool(stale, true);
        assert_eq!(deck.statistics().legendary, None);
        assert_eq!(deck.statistics().instant_speed, None);
    }

    #[test]
    fn colours_are_marginal_draw_chances_and_can_overlap() {
        let mut library = LibraryStatistics {
            cards: 8,
            sources: [2, 1, 0, 7, 1],
            ..Default::default()
        };
        let odds = library.source_odds(7).unwrap();
        for (estimate, expected) in odds.into_iter().zip([1.0, 0.875, 0.0, 1.0, 0.875]) {
            assert!((estimate - expected).abs() < 1e-10);
        }
        assert_eq!(library.source_odds(9), None);
        library.sources[4] = 9;
        assert_eq!(library.source_odds(7), None);
    }

    #[test]
    fn land_probability_is_without_replacement_and_checks_bounds() {
        let library = LibraryStatistics {
            cards: 8,
            lands: 4,
            ..Default::default()
        };
        assert_eq!(library.lands_at_least(7, 4), Some(0.5));
        assert_eq!(library.lands_at_least(8, 4), Some(1.0));
        assert_eq!(library.lands_at_least(8, 5), Some(0.0));
        assert_eq!(library.lands_at_least(9, 1), None);
    }

    #[test]
    fn opening_seven_handles_short_libraries_and_guaranteed_draws() {
        let mut library = LibraryStatistics {
            cards: 6,
            lands: 3,
            early: 2,
            ..Default::default()
        };
        assert_eq!(library.opening_odds(), None);
        library.cards = 7;
        assert_eq!(library.opening_odds(), Some([1.0; 3]));
        library.lands = 7;
        library.early = 0;
        assert_eq!(library.opening_odds(), Some([1.0, 0.0, 0.0]));
    }

    #[test]
    fn colours_come_from_mana_production_not_colour_identity_or_costs() {
        let mut card = PoolCard {
            index: u32::MAX,
            identity: "WUBRG".into(),
            mana_cost: "{W}".into(),
            oracle_text: "{T}: Add {U} or {R}.".into(),
            ..Default::default()
        };
        assert_eq!(source_colours(&card), [false, true, false, true, false]);
        card.oracle_text = "Add one mana of any color.".into();
        assert_eq!(source_colours(&card), [true; 5]);
        card.oracle_text = "Pay {G}: Draw a card.".into();
        assert_eq!(source_colours(&card), [false; 5]);
        card.oracle_text.clear();
        card.basic_land = true;
        card.english_name = "Snow-Covered Plains".into();
        assert_eq!(source_colours(&card), [true, false, false, false, false]);
    }

    #[test]
    fn saved_variant_excludes_commanders_and_never_uses_an_incomplete_list() {
        let mut deck = DeckBuilder::new();
        deck.set_pool(
            vec![
                PoolCard {
                    index: u32::MAX,
                    english_name: "Leader".into(),
                    name: "Leader".into(),
                    kinds: vec!["Creature".into()],
                    ..PoolCard::default()
                },
                PoolCard {
                    index: u32::MAX - 1,
                    english_name: "Field".into(),
                    name: "Field".into(),
                    kinds: vec!["Land".into()],
                    ..PoolCard::default()
                },
            ],
            true,
        );
        let mut variant = crate::prefs::DeckFormatVariant {
            label: "test".into(),
            format: "freeform".into(),
            banlist_id: None,
            cards: vec!["1 Leader".into(), "7 Field".into()],
            sideboard: vec![],
            commanders: vec!["Leader".into()],
        };
        let library = deck.variant_library_statistics(&variant).unwrap();
        assert_eq!((library.cards, library.lands), (7, 7));
        variant.cards.push("1 Missing".into());
        assert_eq!(deck.variant_library_statistics(&variant), None);
        variant.cards = vec!["250 Field".into(), "1 Field".into()];
        assert_eq!(deck.variant_library_statistics(&variant), None);
    }
    #[test]
    fn counts_copies_excludes_sideboard_and_uses_sampling_without_replacement() {
        let mut deck = DeckBuilder::new();
        deck.set_pool(
            vec![
                PoolCard {
                    index: 1,
                    english_name: "Forest".into(),
                    name: "Forest".into(),
                    kinds: vec!["Land".into()],
                    basic_land: true,
                    coverage: Coverage::Implemented,
                    ..PoolCard::default()
                },
                PoolCard {
                    index: 2,
                    english_name: "Elf".into(),
                    name: "Elf".into(),
                    kinds: vec!["Creature".into()],
                    cmc: 3,
                    coverage: Coverage::Implemented,
                    ..PoolCard::default()
                },
            ],
            true,
        );
        deck.load(
            "d",
            "test",
            &["4 Forest".into(), "4 Elf".into()],
            &["15 Forest".into()],
            &[],
        );
        let stats = deck.statistics();
        assert_eq!(stats.unique, 2);
        assert_eq!(stats.average_mana, Some(3.0));
        assert_eq!(stats.land_share, Some(0.5));
        assert_eq!(stats.opening_land, Some(1.0));
        deck.load("d", "test", &["60 Forest".into()], &[], &[]);
        assert_eq!(deck.statistics().average_mana, None);
        deck.start_new();
        assert_eq!(deck.statistics(), Statistics::default());
    }
}
