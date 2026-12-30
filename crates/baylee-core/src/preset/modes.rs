//! Table modes: switches a host sets beside the game type (Planechase, five
//! basic lands in play, the same deck for everyone).
//!
//! One type stands in two places: in [`RoomSetup`](super::RoomSetup) it is
//! what the host switched, in [`HouseRules`](super::HouseRules) what the game
//! plays and its record says. The planar deck is resolved from the sets when
//! a table starts and lives in the house rules alone
//! ([`HouseRules::planar_deck`](super::HouseRules::planar_deck)), so a room
//! cannot name its cards.
//!
//! Nothing here refuses a field it does not know: the type also stands in
//! every row of a gateway's table list, which a client reads whole, and one
//! newer table there must not take the list away. A mode a gateway does not
//! know is missing from the setup it sends back, and the client says so.
use super::DeckEntry;
use serde::{Deserialize, Serialize};

/// Most cards a planar deck may hold; there are fewer planes than this.
pub const MAX_PLANAR_DECK: usize = 512;

/// The modes a table plays, each independent of the game type and of the
/// others. A table without one writes nothing of this.
///
/// @description Modes a table plays beside its game type. Every one may be
/// left out, and one the gateway does not know is left out of its answer.
/// @openapi
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TableModes {
    /// @description Planechase with one planar deck for the whole table;
    /// left out when it is not played.
    /// @internal
    /// CR 901, with the single planar deck option (CR 901.15).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub planechase: Option<Planechase>,
    /// @description Every player starts with one Plains, Island, Swamp,
    /// Mountain and Forest on the battlefield, apart from their deck.
    /// @internal
    /// The setup deals the lands; the engine reads no flag.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub five_lands: bool,
    /// @description Each chair plays its own copy of the host's public list.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub same_deck: bool,
}

impl std::hash::Hash for TableModes {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.planechase.hash(state);
        self.five_lands.hash(state);
        // COMPAT(same_deck): older presets ended after the five lands.
        if self.same_deck {
            self.same_deck.hash(state);
        }
    }
}

/// What a Planechase table plays with.
///
/// @description Which planes are in the planar deck.
/// @openapi
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(default)]
pub struct Planechase {
    /// @description The sets whose planes are shuffled together: at least
    /// one, each once.
    /// @internal
    /// Chosen by the host; see [`HouseRules::planar_deck`](super::HouseRules::planar_deck)
    /// for the cards.
    pub sets: Vec<PlanarSet>,
}

/// A set of plane cards. On the wire it is a word, so a later set may stand
/// anywhere before [`Self::Unknown`].
///
/// @description A set of plane cards: `First2009` (Planechase, 2009). A word
/// the gateway does not know reads as `Unknown`, which no table starts with.
/// @openapi
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PlanarSet {
    /// Planechase of 2009, forty planes.
    First2009,
    /// A set of a newer build. Last, because serde reads an unknown word as
    /// the last variant.
    #[serde(other)]
    Unknown,
}

/// One table mode, apart from what it is set to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TableMode {
    /// [`TableModes::planechase`].
    Planechase,
    /// [`TableModes::five_lands`].
    FiveLands,
    /// [`TableModes::same_deck`].
    SameDeck,
}

impl TableMode {
    /// Every mode, in the order a player is offered them.
    pub const ALL: [Self; 3] = [Self::Planechase, Self::FiveLands, Self::SameDeck];
}

impl TableModes {
    /// Whether the table plays `mode`.
    #[must_use]
    pub const fn has(&self, mode: TableMode) -> bool {
        match mode {
            TableMode::Planechase => self.planechase.is_some(),
            TableMode::FiveLands => self.five_lands,
            TableMode::SameDeck => self.same_deck,
        }
    }

    /// Switches `mode` on, set as a table plays it that says nothing more, or
    /// off. One that is on already keeps what it is set to.
    pub fn switch(&mut self, mode: TableMode, on: bool) {
        match mode {
            TableMode::Planechase if !on => self.planechase = None,
            TableMode::Planechase => {
                self.planechase.get_or_insert_with(|| Planechase {
                    sets: vec![PlanarSet::First2009],
                });
            }
            TableMode::FiveLands => self.five_lands = on,
            TableMode::SameDeck => self.same_deck = on,
        }
    }

    /// The modes it plays, in [`TableMode::ALL`]'s order.
    pub fn each(&self) -> impl Iterator<Item = TableMode> + '_ {
        TableMode::ALL.into_iter().filter(|mode| self.has(*mode))
    }

    /// What this build can host. A missing gateway advertisement means
    /// `TableModes::default()`, so a new client can use the same check there.
    #[must_use]
    pub fn supported() -> Self {
        Self {
            planechase: Some(Planechase {
                sets: vec![PlanarSet::First2009],
            }),
            five_lands: true,
            same_deck: true,
        }
    }

    /// Can a host advertising these modes play every requested switch and set?
    #[must_use]
    pub fn supports(&self, requested: &Self) -> bool {
        requested.is_valid()
            && (!requested.five_lands || self.five_lands)
            && (!requested.same_deck || self.same_deck)
            && requested.planechase.as_ref().is_none_or(|wanted| {
                self.planechase
                    .as_ref()
                    .is_some_and(|have| wanted.sets.iter().all(|set| have.sets.contains(set)))
            })
    }

    /// Whether the table plays no mode, which the wire leaves unsaid.
    #[must_use]
    pub const fn is_none(&self) -> bool {
        self.planechase.is_none() && !self.five_lands && !self.same_deck
    }

    /// Whether this build can play what is switched on: the planar sets are
    /// some, known and each named once.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        self.planechase.as_ref().is_none_or(|planechase| {
            let sets = &planechase.sets;
            !sets.is_empty()
                && !sets.contains(&PlanarSet::Unknown)
                && sets
                    .iter()
                    .enumerate()
                    .all(|(at, set)| !sets[..at].contains(set))
        })
    }

    /// Whether `deck` is a planar deck this table can play: none without
    /// Planechase, and with it at least one card, all drawn from the game's
    /// `prints` print references. Clients index their print table with those,
    /// as with every other list of a preset.
    pub(super) fn admits_deck(&self, deck: &[DeckEntry], prints: usize) -> bool {
        self.planechase.is_some() != deck.is_empty()
            && deck.len() <= MAX_PLANAR_DECK
            && deck.iter().all(|card| {
                usize::from(card.print.get()) < prints
                    && card.rule_print.is_none()
                    && card.choices == crate::card_metadata::DeckChoices::default()
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_deck_is_opt_in_and_does_not_change_old_modes() {
        use std::hash::{DefaultHasher, Hash, Hasher};

        let mut modes: TableModes = serde_json::from_str(r#"{"five_lands":true}"#).unwrap();
        assert!(!modes.same_deck);
        let mut old_hash = DefaultHasher::new();
        modes.planechase.hash(&mut old_hash);
        modes.five_lands.hash(&mut old_hash);
        let mut current = DefaultHasher::new();
        modes.hash(&mut current);
        assert_eq!(old_hash.finish(), current.finish());
        assert_eq!(
            serde_json::to_string(&modes).unwrap(),
            r#"{"five_lands":true}"#
        );
        let old = modes.clone();
        modes.same_deck = true;
        assert!(!old.supports(&modes));
        assert!(TableModes::supported().supports(&modes));
        modes.five_lands = false;
        assert!(!modes.is_none());
    }

    #[test]
    fn a_gateway_must_advertise_every_switch_and_set() {
        let mut requested = TableModes::supported();
        let older = TableModes::default();
        assert!(older.supports(&older));
        assert!(!older.supports(&requested));
        assert!(TableModes::supported().supports(&requested));
        requested.five_lands = false;
        assert!(!requested.supports(&TableModes::supported()));
        requested
            .planechase
            .as_mut()
            .unwrap()
            .sets
            .push(PlanarSet::Unknown);
        assert!(!TableModes::supported().supports(&requested));
    }
}
