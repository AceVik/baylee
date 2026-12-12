//! The classes of a seat's mana permanents and their tokens: what the
//! labeler walks over (`baylee_train::mana4::explore`) and what the runtime
//! lists its candidate payments over ([`super::Engine`]). One reader for both,
//! so that a row means the same thing where it is trained on and where it is
//! played from.
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use baylee_client_core::manaplan::Tap;
use baylee_core::ids::ObjectId;
use baylee_core::types::TypeSet;
use baylee_engine::choice::{LegalActions, PlayerAction};
use baylee_mana_net::shape2::CLASS_FEATURES;
use baylee_view::PlayerView;

/// One way of tapping a permanent for mana.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum TapKind {
    /// A basic land type's own ability (`ActivateManaAbility`).
    Intrinsic,
    /// A printed mana ability, by index (`ActivateAbility`).
    Ability(u32),
}

impl TapKind {
    /// The way `tap` taps a permanent.
    #[must_use]
    pub const fn of(tap: Tap) -> Self {
        match tap {
            Tap::Intrinsic => Self::Intrinsic,
            Tap::Ability(index) => Self::Ability(index),
        }
    }

    /// The permanent and the way of a tap action; `None` for any other.
    #[must_use]
    pub const fn of_action(action: &PlayerAction) -> Option<(ObjectId, Self)> {
        match action {
            PlayerAction::ActivateManaAbility { source } => Some((*source, Self::Intrinsic)),
            PlayerAction::ActivateAbility {
                source,
                ability_index,
            } => Some((*source, Self::Ability(*ability_index))),
            _ => None,
        }
    }

    /// The action that taps `source` this way.
    #[must_use]
    pub const fn action(self, source: ObjectId) -> PlayerAction {
        match self {
            Self::Intrinsic => PlayerAction::ActivateManaAbility { source },
            Self::Ability(ability_index) => PlayerAction::ActivateAbility {
                source,
                ability_index,
            },
        }
    }

    /// Whether `legal` offers this tap of `source`.
    #[must_use]
    pub fn offered(self, legal: &LegalActions, source: ObjectId) -> bool {
        match self {
            Self::Intrinsic => legal.mana_abilities.contains(&source),
            Self::Ability(index) => legal.abilities.contains(&(source, index)),
        }
    }
}

/// Permanents no payment can tell apart: the same card, the same body, the
/// same ways of tapping it.
#[derive(Clone, Debug)]
pub struct Class {
    /// The card's name, for a reader.
    pub name: String,
    /// Its permanents, in id order.
    pub members: Vec<ObjectId>,
    /// The ways the planner's reading of the offer taps one.
    pub taps: Vec<TapKind>,
    /// Those of them the planner reads as costing something beyond the tap
    /// (a life, a counter, energy, a sacrifice, damage dealt by a trigger).
    pub priced: Vec<TapKind>,
    /// Those of them that spend mana first (a Signet, a filter land): they
    /// can only follow the taps that make the mana, whatever their class.
    pub converting: Vec<TapKind>,
    /// Its token (`encode::layout`, `class_columns`), the member count left
    /// for [`classes`] to fill in.
    pub features: [u8; CLASS_FEATURES],
    /// Whether they are creatures.
    pub creature: bool,
    /// A creature's power, never negative.
    pub power: i32,
}

/// The classes of the permanents `legal` offers a mana tap on, by the
/// planner's reading of a source and every mana ability the engine offers.
#[must_use]
pub fn classes(view: &PlayerView, legal: &LegalActions) -> Vec<Class> {
    classes_of(view, legal, &crate::seat_mana_sources(view, legal))
}

/// [`classes`] for a caller that has read the seat's sources already
/// ([`crate::seat_mana_sources`]): reading them is a good part of the work.
#[must_use]
pub fn classes_of(
    view: &PlayerView,
    legal: &LegalActions,
    sources: &[baylee_client_core::manaplan::Source],
) -> Vec<Class> {
    let mut taps: BTreeMap<ObjectId, BTreeSet<TapKind>> = BTreeMap::new();
    let mut reading: BTreeMap<ObjectId, String> = BTreeMap::new();
    let mut priced: BTreeMap<ObjectId, BTreeSet<TapKind>> = BTreeMap::new();
    let mut converting: BTreeMap<ObjectId, BTreeSet<TapKind>> = BTreeMap::new();
    for source in sources {
        let entry = taps.entry(source.id).or_default();
        entry.insert(TapKind::of(source.tap));
        if let Some(dear) = &source.dear {
            entry.insert(TapKind::of(dear.tap));
            priced
                .entry(source.id)
                .or_default()
                .insert(TapKind::of(dear.tap));
        }
        if source.priced {
            priced
                .entry(source.id)
                .or_default()
                .insert(TapKind::of(source.tap));
        }
        if let Some(converter) = &source.converter {
            entry.insert(TapKind::of(converter.tap));
            converting
                .entry(source.id)
                .or_default()
                .insert(TapKind::of(converter.tap));
        }
        let _ = write!(
            reading.entry(source.id).or_default(),
            "|{:?}{}{}{}{}{:?}{:?}{:?}",
            source.colors,
            source.amount,
            source.bundle,
            source.priced,
            source.snow,
            source.dear,
            source.converter,
            source.bonus
        );
    }
    for named in &legal.restricted_taps {
        for &(id, index) in &named.taps {
            taps.entry(id).or_default().insert(TapKind::Ability(index));
            let _ = write!(reading.entry(id).or_default(), "|r{:?}", named.spends);
        }
    }
    // Every mana ability the engine offers, not only the one a planner keeps
    // per permanent.
    for &(id, index) in &legal.abilities {
        if crate::is_mana_ability(view, id, index) {
            taps.entry(id).or_default().insert(TapKind::Ability(index));
        }
    }
    let restricted: BTreeSet<ObjectId> = legal
        .restricted_taps
        .iter()
        .flat_map(|named| named.taps.iter().map(|&(id, _)| id))
        .collect();
    let mut by_key: BTreeMap<String, Class> = BTreeMap::new();
    for (id, kinds) in taps {
        let object = view.object(id);
        let creature = object.is_some_and(|o| o.types.contains(TypeSet::CREATURE));
        let power = object
            .and_then(|o| o.power)
            .map_or(0, |power| i32::from(power).max(0));
        let key = format!(
            "{}|{:?}|{:?}|{:?}{}",
            object.map_or("", |o| &*o.name),
            object.and_then(|o| o.power),
            object.and_then(|o| o.toughness),
            kinds,
            reading.get(&id).map_or("", String::as_str),
        );
        by_key
            .entry(key)
            .or_insert_with(|| Class {
                name: object.map_or_else(String::new, |o| o.name.to_string()),
                members: Vec::new(),
                taps: kinds.into_iter().collect(),
                priced: priced.get(&id).into_iter().flatten().copied().collect(),
                converting: converting.get(&id).into_iter().flatten().copied().collect(),
                creature,
                power,
                features: features(view, legal, &sources, id, restricted.contains(&id)),
            })
            .members
            .push(id);
    }
    by_key
        .into_values()
        .map(|mut class| {
            class.features[0] = u8::try_from(class.members.len()).unwrap_or(u8::MAX);
            class
        })
        .collect()
}

/// The token of the class of `id` (`encode::layout`, `class_columns`), its
/// member count aside.
pub(crate) fn features(
    view: &PlayerView,
    legal: &LegalActions,
    sources: &[baylee_client_core::manaplan::Source],
    id: ObjectId,
    restricted: bool,
) -> [u8; CLASS_FEATURES] {
    let byte = |value: usize| u8::try_from(value).unwrap_or(u8::MAX);
    let mut out = [0; CLASS_FEATURES];
    if let Some(object) = view.object(id) {
        out[1] = u8::from(object.types.contains(TypeSet::CREATURE));
        out[2] = byte(usize::try_from(object.power.unwrap_or(0).max(0)).unwrap_or(0));
        out[3] = byte(usize::try_from(object.toughness.unwrap_or(0).max(0)).unwrap_or(0));
        out[4] = u8::from(object.types.contains(TypeSet::LAND));
        out[5] = u8::from(object.types.contains(TypeSet::ARTIFACT));
        out[23] = u8::from(object.summoning_sick);
    }
    let mut ways = 0;
    for source in sources.iter().filter(|source| source.id == id) {
        ways += 1 + usize::from(source.dear.is_some()) + usize::from(source.converter.is_some());
        let dear = source.dear.iter().flat_map(|dear| dear.colors.iter());
        let converted = source.converter.iter().flat_map(|c| c.colors.iter());
        for &color in source.colors.iter().chain(dear).chain(converted) {
            out[6 + color as usize] = 1;
        }
        out[12] = out[12].max(source.amount);
        out[13] |= u8::from(source.bundle);
        out[14] |= u8::from(source.snow);
        out[15] |= u8::from(source.priced);
        out[16] |= u8::from(source.dear.is_some());
        out[17] |= u8::from(source.converter.is_some());
        out[19] = out[19].max(byte(source.bonus.len()));
    }
    out[18] = u8::from(restricted);
    out[20] = byte(ways);
    out[21] = u8::from(
        legal
            .abilities
            .iter()
            .any(|&(of, index)| of == id && !crate::is_mana_ability(view, of, index)),
    );
    out[22] = u8::from(legal.unpaid_abilities.iter().any(|(of, ..)| *of == id));
    out
}

