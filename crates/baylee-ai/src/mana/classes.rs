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
                features: features(view, legal, sources, id, restricted.contains(&id)),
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

/// What one untapped member of `class` pours into the pool at `view`: the
/// planner's amount where the ability is fixed, and a fresh count of the
/// board where it is not (Harabaz Druid's Allies, Gaea's Cradle's creatures,
/// `baylee_ai::mana_poured`). At least one: a permanent the engine offers a
/// tap on makes mana, whatever the planner could not count.
///
/// Read off the view alone, so it answers on any table position, the
/// opponent's turn included, where the seat has no `LegalActions`.
#[must_use]
pub fn pours(view: &PlayerView, class: &Class, member: ObjectId) -> u8 {
    let base = class.features[12].max(1);
    let mut read: Option<u8> = None;
    for tap in &class.taps {
        let TapKind::Ability(index) = tap else {
            continue;
        };
        let Some(effects) = mana_effects(view, member, *index) else {
            continue;
        };
        if variable_amount(effects).is_some() {
            if let Some(now) = crate::mana_poured(view, member, effects) {
                read = Some(read.map_or(now, |best| best.max(now)));
            }
        }
    }
    read.map_or(base, |read| read.max(1))
}

/// What `member` pours into the pool the next time it is tapped, read off the
/// counters it holds now: [`pours`] where the counters allow a tap, 0 where a
/// counter cost can no longer be paid (a depletion land or Gemstone Mine with
/// its last counter used is already sacrificed, and a missing member counts
/// nothing at the caller), and for a storage land (Calciform Pools: "remove X
/// storage counters: add X mana") the larger of its plain tap and the counters
/// it holds. Not what the tap *now* pours: that is [`pours`].
#[must_use]
pub fn pours_next(view: &PlayerView, class: &Class, member: ObjectId) -> u8 {
    use baylee_cards_dsl::{AbilityDef, CostPart};
    let base = pours(view, class, member);
    let Some(object) = view.object(member) else {
        return base;
    };
    let held = |kind| object.counter_count(crate::worth::counter_view(kind));
    let mut best: Option<u8> = None;
    for tap in &class.taps {
        let TapKind::Ability(index) = tap else {
            best = best.max(Some(base));
            continue;
        };
        let cost = match crate::activate::printed(view, member, *index) {
            Some(
                AbilityDef::Activated { cost, .. } | AbilityDef::ActivatedConditional { cost, .. },
            ) => cost,
            _ => {
                best = best.max(Some(base));
                continue;
            }
        };
        let mut amount = base;
        for part in cost.parts {
            match part {
                CostPart::RemoveCounterSelf { kind, n } if held(*kind) < *n => amount = 0,
                CostPart::RemoveCounterSelfX { kind } => {
                    amount = amount.max(u8::try_from(held(*kind)).unwrap_or(u8::MAX));
                }
                _ => {}
            }
        }
        best = best.max(Some(amount));
    }
    best.unwrap_or(base)
}

/// The effects of the mana ability `index` of `member`, when it is a printed
/// activated one.
fn mana_effects(
    view: &PlayerView,
    member: ObjectId,
    index: u32,
) -> Option<&'static [baylee_cards_dsl::Effect]> {
    match crate::activate::printed(view, member, index)? {
        baylee_cards_dsl::AbilityDef::Activated { effects, .. }
        | baylee_cards_dsl::AbilityDef::ActivatedConditional { effects, .. } => Some(effects),
        _ => None,
    }
}

/// The amount of the one `AddMana` of `effects` when it is not a fixed number.
fn variable_amount(effects: &[baylee_cards_dsl::Effect]) -> Option<baylee_cards_dsl::Amount> {
    let mut amounts = effects.iter().filter_map(|effect| match effect {
        baylee_cards_dsl::Effect::AddMana { amount, .. } => Some(*amount),
        _ => None,
    });
    let amount = amounts.next()?;
    amounts.next().is_none().then_some(amount)?;
    (!matches!(amount, baylee_cards_dsl::Amount::Fixed(_))).then_some(amount)
}

/// The hand card `id` as the permanent it becomes once it resolves, for the
/// filters a count-scaling mana ability reads (types, subtypes, colours,
/// supertypes, power). `None` for a card the catalogue does not know.
fn as_permanent(view: &PlayerView, id: ObjectId) -> Option<baylee_view::PublicObject> {
    use baylee_core::types::{SubtypeSet, SupertypeSet};
    let hand = view.hand.iter().find(|hand| hand.id == id)?;
    let def = baylee_cards::by_index(hand.card.index)?;
    let face = def
        .faces
        .get(usize::from(hand.card.face))
        .or(def.faces.first())?;
    let controller = view.decision_player.unwrap_or(view.seat);
    let mut subtypes = SubtypeSet::EMPTY;
    for &subtype in face.subtypes {
        subtypes.insert(subtype);
    }
    Some(baylee_view::PublicObject {
        battle_protector: None,
        id,
        card: Some(hand.card),
        rules: None,
        prepared_spell: None,
        name: hand.name.as_str().into(),
        controller,
        owner: controller,
        commander: false,
        status: baylee_view::ObjectStatus::default(),
        types: hand.types,
        supertypes: SupertypeSet::from(face.supertypes),
        subtypes,
        chosen_subtype: None,
        second_chosen_subtype: None,
        chosen_card_type: None,
        chosen_number: None,
        chosen_name: None,
        chosen_opponent: None,
        chosen_color: None,
        chosen_x: None,
        linked_exile: Vec::new(),
        unlocked_doors: None,
        suspended: false,
        plotted: false,
        warped: false,
        suspected: false,
        class_level: None,
        token: None,
        colors: hand.colors,
        mana_value: hand.mana_value,
        keywords: 0,
        power: face.power,
        toughness: face.toughness,
        base_power: face.power,
        base_toughness: face.toughness,
        loyalty: None,
        damage: 0,
        counters: Vec::new(),
        attached_to: None,
        targets: Vec::new(),
        stack_item: None,
        times_kicked: 0,
        bought_back: false,
        summoning_sick: true,
        does_not_untap: false,
        ability_mana_spending: baylee_core::mana::ManaSpending::EXACT,
        granted_mana: None,
        board_mana: None,
        flashback: None,
        grants: Vec::new(),
        ability_sources: Vec::new(),
        word_changes: Vec::new(),
    })
}

/// Per class: what one untapped member pours once the permanent spell `spell`
/// of the hand has resolved. [`pours`] now, plus one where the ability counts
/// the battlefield by a filter the spell's own types and subtypes match.
///
/// Exact for exactly that: not for tokens or permanents an enter trigger
/// makes, not for a count that is not a plain `CountOf` of the battlefield
/// (a devotion, a `Times`), and not for a spell that is no permanent (it
/// leaves the count as it is, which is also what it does).
#[must_use]
pub fn amounts_after(view: &PlayerView, classes: &[Class], spell: ObjectId) -> Vec<u8> {
    let object = as_permanent(view, spell).filter(|object| {
        object.types.intersects(
            TypeSet::CREATURE
                .union(TypeSet::ARTIFACT)
                .union(TypeSet::ENCHANTMENT)
                .union(TypeSet::LAND)
                .union(TypeSet::PLANESWALKER)
                .union(TypeSet::BATTLE),
        )
    });
    let agent = crate::HeuristicAgent::new(crate::AIProfile::STEADY);
    classes
        .iter()
        .map(|class| {
            let Some(&member) = class.members.first() else {
                return 0;
            };
            let now = pours(view, class, member);
            let Some(object) = &object else {
                return now;
            };
            let mut after = now;
            for tap in &class.taps {
                let TapKind::Ability(index) = tap else {
                    continue;
                };
                let Some(effects) = mana_effects(view, member, *index) else {
                    continue;
                };
                if let Some(baylee_cards_dsl::Amount::CountOf { filter, zone }) =
                    variable_amount(effects)
                    && matches!(zone, baylee_cards_dsl::ZoneSel::Battlefield)
                    && agent.filter_matches(
                        filter,
                        view,
                        object,
                        baylee_cards_dsl::ZoneRef::Battlefield,
                        Some(member),
                    ) == Some(true)
                {
                    after = after.max(now.saturating_add(1));
                }
            }
            after
        })
        .collect()
}

/// The static estimate of the mana a payment leaves once the spell has
/// resolved: every untapped member of every class at its amount after
/// (`after`, as [`amounts_after`] reads it). From the classes alone, so the
/// runtime reads the same number the labeler's input holds; the labeler's own
/// answer is the engine's (`baylee_train::mana4::resolve`). Mana the taps made
/// beyond the cost floats and is not counted, as in the labeler.
#[must_use]
pub fn static_left(classes: &[Class], after: &[u8], used: &[u16]) -> i32 {
    let mut left = 0_i64;
    for ((class, &grown), &used) in classes.iter().zip(after).zip(used) {
        let members = i64::try_from(class.members.len()).unwrap_or(i64::MAX);
        left += (members - i64::from(used)).max(0) * i64::from(grown.max(1));
    }
    i32::try_from(left).unwrap_or(i32::MAX)
}
