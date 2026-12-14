//! Named dependencies are stronger evidence than a possible pair of roles.
//! Never present either as a guaranteed rules interaction or infinite loop.

use super::{DeckBuilder, definition};
use baylee_cards::deckgen::profile::{
    CardProfile, ROLE_DEATH_PAYOFF, ROLE_GY_FILLER, ROLE_GY_PAYOFF, ROLE_LORD_ANTHEM,
    ROLE_SAC_OUTLET, ROLE_TOKENS,
};
use baylee_core::ids::CardIndex;
use std::collections::BTreeMap;

/// Why the player may want to inspect a pair.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Link {
    /// A rules ability explicitly refers to the other card.
    Named,
    /// Tokens and a possible anthem.
    Tokens,
    /// A sacrifice outlet and a death payoff.
    Sacrifice,
    /// A graveyard enabler and a payoff.
    Graveyard,
}

/// Candidate interactions in the main deck, including commanders.
#[derive(Clone, Default, PartialEq, Eq, Debug)]
pub struct Connections {
    /// Up to four distinct pairs of pool slots, with the reason.
    pub pairs: Vec<(Link, usize, usize)>,
    /// Cards with no named partner present, as pool slots.
    pub missing: Vec<usize>,
}

impl Connections {
    pub(super) fn read(deck: &DeckBuilder, profiles: &BTreeMap<usize, CardProfile>) -> Self {
        let mut out = Self::default();
        let indices: BTreeMap<_, _> = deck
            .entries(super::Zone::Main)
            .iter()
            .filter_map(|row| {
                deck.card(row.slot)
                    .map(|card| (CardIndex::new(card.index), row.slot))
            })
            .collect();
        for (&slot, profile) in profiles {
            if !profile.has_external_named_dependency || profile.named_partners.is_empty() {
                continue;
            }
            if let Some(&other) = profile
                .named_partners
                .iter()
                .find_map(|index| indices.get(index))
            {
                out.link(Link::Named, slot, other);
            } else if out.missing.len() < 3 {
                out.missing.push(slot);
            }
        }
        let find = |mask, except| {
            profiles.iter().find_map(|(&slot, profile)| {
                (slot != except && profile.roles & mask != 0).then_some(slot)
            })
        };
        for (reason, first, second) in [
            (Link::Sacrifice, ROLE_SAC_OUTLET, ROLE_DEATH_PAYOFF),
            (Link::Graveyard, ROLE_GY_FILLER, ROLE_GY_PAYOFF),
            (Link::Tokens, ROLE_TOKENS, ROLE_LORD_ANTHEM),
        ] {
            if let Some(a) = find(first, usize::MAX)
                && let Some(b) = find(second, a)
            {
                out.link(reason, a, b);
            }
        }
        out
    }

    fn link(&mut self, reason: Link, a: usize, b: usize) {
        if self.pairs.len() < 4
            && a != b
            && !self
                .pairs
                .iter()
                .any(|&(_, x, y)| (a, b) == (x, y) || (a, b) == (y, x))
        {
            self.pairs.push((reason, a, b));
        }
    }
}

pub(super) fn profiles(deck: &DeckBuilder) -> BTreeMap<usize, CardProfile> {
    let mut profiles = BTreeMap::new();
    for row in deck.entries(super::Zone::Main) {
        if let Some(def) = deck.card(row.slot).and_then(definition) {
            profiles
                .entry(row.slot)
                .or_insert_with(|| CardProfile::from_def(def));
        }
    }
    profiles
}
