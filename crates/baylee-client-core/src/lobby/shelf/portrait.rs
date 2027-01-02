//! A private deck's visual identity and likely game plan. Computed on save,
//! never while drawing a shelf, picking a deck or highlighting a filter.
use super::DeckSummary;
use crate::i18n::Phrase;
use baylee_cards::deckgen::profile::{
    CardProfile, ROLE_BURN_DRAIN, ROLE_DEATH_PAYOFF, ROLE_FINISHER, ROLE_LORD_ANTHEM,
    ROLE_SAC_OUTLET, ROLE_SPELLSLINGER, ROLE_TOKENS,
};
use baylee_cards_dsl::Coverage;
use baylee_core::{
    deckdigest::{Digest, Leader},
    deckrow::{self, Row},
    ids::CardIndex,
    types::{SupertypeSet, TypeSet},
};
use serde::{Deserialize, Serialize};
use std::{
    cmp::Reverse,
    collections::{BTreeMap, BTreeSet},
};

#[cfg(test)]
mod tests;

/// Plan inferred from resolved main-deck spells. This is independent of
/// the player's selected format and has no bearing on legality.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Style {
    /// Partial list or too little evidence for a useful estimate.
    #[default]
    Unclear,
    /// Efficient early threats or burn.
    Aggro,
    /// A mix of threats and answers.
    Midrange,
    /// Interaction and card advantage, with few creatures.
    Control,
    /// Mana acceleration into expensive threats.
    Ramp,
    /// A critical mass of token makers.
    Tokens,
    /// Sacrifice outlets together with payoffs for dying.
    Aristocrats,
    /// Spell payoffs supported by many instants and sorceries.
    Spellslinger,
}

impl Style {
    /// Estimate from publicly cast spells only. Recasting one card must not
    /// manufacture a sample. Use the same evidence threshold as the shelf.
    pub(crate) fn observed(casts: &BTreeMap<CardIndex, u64>) -> Self {
        if casts.len() < 4 {
            return Self::Unclear;
        }
        let mut unknown = 0;
        let mut spells = Vec::new();
        for (&index, &plays) in casts {
            let copies = plays.min(4);
            let Some(card) = baylee_cards::by_index(index)
                .filter(|d| matches!(d.coverage, Coverage::Implemented | Coverage::Generated))
            else {
                unknown += copies;
                continue;
            };
            let profile = CardProfile::from_def(card);
            if !profile.land {
                spells.push(Spell {
                    profile,
                    copies,
                    printings: BTreeMap::new(),
                });
            }
        }
        Sample::collect(spells.iter()).style(unknown)
    }

    /// Unfinished decks carry no speculative badge.
    #[must_use]
    pub const fn label(self) -> Option<Phrase> {
        Some(match self {
            Self::Unclear => return None,
            Self::Aggro => Phrase::DeckStyleAggro,
            Self::Midrange => Phrase::DeckStyleMidrange,
            Self::Control => Phrase::DeckStyleControl,
            Self::Ramp => Phrase::AdvisorRamp,
            Self::Tokens => Phrase::DeckStyleTokens,
            Self::Aristocrats => Phrase::DeckStyleAristocrats,
            Self::Spellslinger => Phrase::DeckStyleSpellslinger,
        })
    }
}

/// The cache never needs the deck's rows, notes, title or history.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Portrait {
    /// Counts, colours and exact printing choices.
    pub digest: Digest,
    /// Estimated strategy.
    pub style: Style,
    /// Structural legality at save time. Later catalogue checks take precedence.
    pub legality: super::super::DeckLegality,
}

impl Portrait {
    /// Invalidate derived data across client versions and council changes,
    /// even if the user hasn't edited a single card. Bump the key when changing
    /// the analysis or legality rules within the same client version.
    #[must_use]
    pub fn revision() -> &'static str {
        use sha2::{Digest as _, Sha256};
        use std::sync::OnceLock;
        static REVISION: OnceLock<String> = OnceLock::new();
        REVISION.get_or_init(|| {
            let mut hash = Sha256::new();
            // v3 knows every card the deck waits for, and not the first eight.
            hash.update(b"baylee/deck-analysis/v3");
            hash.update(env!("CARGO_PKG_VERSION"));
            for card in baylee_cards::formats::EUROPEAN_BANS {
                hash.update(card.get().to_le_bytes());
            }
            crate::social::sealing::hex(&hash.finalize())
        })
    }

    /// Local cache key. Length prefixes distinguish rows, zones and names.
    /// A handwritten edit invalidates the cache even on the same second.
    #[must_use]
    pub fn key(
        format: &str,
        cards: &[String],
        sideboard: &[String],
        commanders: &[String],
    ) -> String {
        use sha2::{Digest as _, Sha256};
        let mut hash = Sha256::new();
        hash.update(Self::revision());
        hash.update((format.len() as u64).to_le_bytes());
        hash.update(format);
        for rows in [cards, sideboard, commanders] {
            hash.update((rows.len() as u64).to_le_bytes());
            for row in rows {
                hash.update((row.len() as u64).to_le_bytes());
                hash.update(row);
            }
        }
        crate::social::sealing::hex(&hash.finalize())
    }

    /// Read the registry once per unique main-deck spell for the analysis.
    /// Sideboard cards have no influence on the main deck's portrait.
    #[must_use]
    pub fn of(format: &str, cards: &[String], sideboard: &[String], commanders: &[String]) -> Self {
        let mut digest = baylee_cards::digest::digest(cards, sideboard, commanders);
        let mut spells = BTreeMap::<CardIndex, Spell>::new();
        let mut unresolved = 0u64;
        for line in cards {
            let Ok(row) = deckrow::parse(line) else {
                unresolved += 1;
                continue;
            };
            let Some(card) =
                baylee_cards::decks::known_by_name(&row.name).and_then(baylee_cards::known)
            else {
                unresolved += u64::from(row.count);
                continue;
            };
            if card
                .faces
                .first()
                .is_none_or(|face| face.types.contains(TypeSet::LAND))
            {
                continue;
            }
            if !matches!(card.coverage, Coverage::Implemented | Coverage::Generated) {
                unresolved += u64::from(row.count);
                continue;
            }
            let candidate = spells.entry(card.index).or_insert_with(|| Spell {
                profile: CardProfile::from_def(card),
                copies: 0,
                printings: BTreeMap::new(),
            });
            candidate.add(row, card.scryfall_id);
        }
        let sample = Sample::collect(spells.values());
        let style = sample.style(unresolved);
        if commanders.is_empty()
            && let Some(spell) = spells
                .values()
                .max_by_key(|s| (s.score(&sample, style), Reverse(s.profile.card)))
        {
            digest.signature = spell.picture().or(digest.signature);
        }
        let legality = crate::deckcheck::saved_legality(format, cards, sideboard, commanders, None);
        Self {
            digest,
            style,
            legality,
        }
    }

    /// Enrich a summary without touching its revision or ranking.
    pub fn apply(self, deck: &mut DeckSummary) {
        deck.style = Some(self.style);
        deck.legality = self.legality;
        deck.identity = self.digest.identity;
        deck.unplayable = self.digest.unplayable;
        deck.missing = self.digest.missing;
        deck.copies = self.digest.copies;
        deck.side_copies = self.digest.side_copies;
        deck.leaders = self.digest.leaders;
        deck.signature = self.digest.signature;
    }
}

impl super::super::Lobby {
    /// Attach finished work only to the same still-unenriched summary.
    pub fn finish_portrait(&mut self, id: &str, portrait: Portrait) {
        if let Some(deck) = self
            .decks
            .iter_mut()
            .find(|deck| deck.id == id && deck.style.is_none())
        {
            portrait.apply(deck);
        }
    }
}

struct Spell {
    profile: CardProfile,
    copies: u64,
    printings: BTreeMap<String, (u64, Row)>,
}

impl Spell {
    fn add(&mut self, row: Row, reference: &str) {
        let copies = u64::from(row.count);
        self.copies += copies;
        let id = row.print.scryfall_id.as_deref().unwrap_or(reference);
        let entry = self.printings.entry(id.to_owned()).or_insert((0, row));
        entry.0 += copies;
    }

    fn picture(&self) -> Option<Leader> {
        let (id, (_, row)) = self
            .printings
            .iter()
            .max_by_key(|(id, (n, _))| (*n, Reverse(*id)))?;
        Some(Leader {
            name: row.name.clone(),
            scryfall_id: id.clone(),
            lang: row.print.lang_or_default().into(),
            finish: row.print.finish_or_default(),
            has_back_image: baylee_cards::sides::has_back_image(self.profile.card),
            artist: String::new(),
        })
    }

    /// Prefer recurring, strongly supported cards to the single highest
    /// mana value. A theme bonus needs support from *other* cards.
    fn score(&self, sample: &Sample, style: Style) -> u64 {
        let p = &self.profile;
        let role = |mask| p.roles & mask != 0;
        let tribe = p
            .subtypes
            .iter()
            .filter_map(|sub| sample.tribes.get(sub))
            .max()
            .copied()
            .unwrap_or_default()
            .saturating_sub(self.copies);
        let named = p
            .named_partners
            .iter()
            .any(|key| sample.present.contains(key))
            || sample.linked.contains(&p.card);
        let fit = match style {
            Style::Aggro => p.creature && p.mana_value <= 3,
            Style::Midrange => p.creature && (3..=5).contains(&p.mana_value),
            Style::Control => p.is_card_advantage() || role(ROLE_FINISHER),
            Style::Ramp => p.mana_value >= 5 && !p.is_ramp(),
            Style::Tokens => role(ROLE_TOKENS | ROLE_LORD_ANTHEM),
            Style::Aristocrats => role(ROLE_DEATH_PAYOFF | ROLE_SAC_OUTLET),
            Style::Spellslinger => role(ROLE_SPELLSLINGER),
            Style::Unclear => false,
        };
        let score = self.copies.min(4) * 11
            + u64::from(p.mana_value.min(5)) * 4
            + u64::from(p.creature) * 9
            + u64::from(p.supertypes.contains(SupertypeSet::LEGENDARY)) * 15
            + u64::from(p.types.contains(TypeSet::PLANESWALKER)) * 18
            + u64::from(p.identity.len().min(3)) * 4
            + u64::from(fit) * 18
            + u64::from(named) * 26
            + tribe.min(10) * 2
            + u64::from(tribe >= 4 && role(ROLE_LORD_ANTHEM)) * 22;
        score.saturating_sub(u64::from(p.is_ramp() && !fit) * 15)
    }
}

#[derive(Default)]
struct Sample {
    total: u64,
    creatures: u64,
    cheap: u64,
    burn: u64,
    answers: u64,
    value: u64,
    ramp: u64,
    big: u64,
    tokens: u64,
    spells: u64,
    slingers: u64,
    sac: u64,
    death: u64,
    tribes: BTreeMap<u16, u64>,
    present: BTreeSet<CardIndex>,
    linked: BTreeSet<CardIndex>,
}

impl Sample {
    fn collect<'a>(spells: impl Iterator<Item = &'a Spell>) -> Self {
        let mut sample = Self::default();
        for spell in spells {
            let p = &spell.profile;
            let n = spell.copies;
            let role = |mask| u64::from(p.roles & mask != 0) * n;
            sample.total += n;
            sample.creatures += u64::from(p.creature) * n;
            sample.cheap += u64::from(p.mana_value <= 2) * n;
            sample.big += u64::from(p.mana_value >= 5) * n;
            sample.ramp += u64::from(p.is_ramp()) * n;
            sample.answers += u64::from(p.is_interaction()) * n;
            sample.value += u64::from(p.is_card_advantage()) * n;
            sample.burn += role(ROLE_BURN_DRAIN);
            sample.tokens += role(ROLE_TOKENS);
            sample.slingers += role(ROLE_SPELLSLINGER);
            sample.sac += role(ROLE_SAC_OUTLET);
            sample.death += role(ROLE_DEATH_PAYOFF);
            sample.spells +=
                u64::from(p.types.intersects(TypeSet::INSTANT.union(TypeSet::SORCERY))) * n;
            sample.present.insert(p.card);
            for id in &p.named_partners {
                sample.linked.insert(*id);
            }
            if p.creature {
                for id in &p.subtypes {
                    *sample.tribes.entry(*id).or_default() += n;
                }
            }
        }
        sample
    }

    fn style(&self, unknown: u64) -> Style {
        let share = |copies: u64, percent: u64| copies * 100 >= self.total * percent;
        if self.total < 12 || unknown * 4 > self.total {
            Style::Unclear
        } else if share(self.death, 8) && share(self.sac, 8) {
            Style::Aristocrats
        } else if share(self.slingers, 7) && share(self.spells, 42) {
            Style::Spellslinger
        } else if share(self.tokens, 27) {
            Style::Tokens
        } else if share(self.ramp, 18) && share(self.big, 22) {
            Style::Ramp
        } else if share(self.cheap, 52) && (share(self.creatures, 50) || share(self.burn, 35)) {
            Style::Aggro
        } else if !share(self.creatures, 38) && share(self.answers, 26) && share(self.value, 12) {
            Style::Control
        } else {
            Style::Midrange
        }
    }
}
