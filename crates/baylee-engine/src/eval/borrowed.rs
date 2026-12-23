//! Protection, landwalk and "hexproof from" whose quality stands on another
//! object, and the loss of those abilities (`baylee_cards_dsl::borrowed`).

use super::matches_with_context;
use crate::effects::{ContinuousEffect, applies_to};
use crate::object::{GameObject, Status};
use crate::state::GameState;
use crate::text_changes::{RuleContext, TextChangeMap};
use crate::zone::ZoneLocation;
use baylee_cards_dsl::{AbilityDef, Donors, Filter, LostKind, Modifier, ProtectionBy};
use baylee_core::color::{Color, ColorSet};
use baylee_core::ids::{ObjectId, PlayerId};
use baylee_core::types::TypeSet;

/// How a quality is asked of an object: as it is, or as the source of a
/// happening last was (`matches_damage_source_with_context`).
pub(crate) type Judge = fn(&Filter, &GameState, &GameObject, PlayerId, RuleContext) -> bool;

/// Why protection is asked for.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Asked {
    /// Damage, blocking, targeting, becoming attached.
    InGeneral,
    /// Whether an attachment that is on the permanent stays there.
    ToStayAttached,
}

/// The card types a quality can name, each as a filter that lives as long as
/// an effect does.
static TYPES: [(TypeSet, Filter); 9] = [
    (TypeSet::ARTIFACT, Filter::HasType(TypeSet::ARTIFACT)),
    (TypeSet::BATTLE, Filter::HasType(TypeSet::BATTLE)),
    (TypeSet::CREATURE, Filter::HasType(TypeSet::CREATURE)),
    (TypeSet::ENCHANTMENT, Filter::HasType(TypeSet::ENCHANTMENT)),
    (TypeSet::INSTANT, Filter::HasType(TypeSet::INSTANT)),
    (TypeSet::KINDRED, Filter::HasType(TypeSet::KINDRED)),
    (TypeSet::LAND, Filter::HasType(TypeSet::LAND)),
    (
        TypeSet::PLANESWALKER,
        Filter::HasType(TypeSet::PLANESWALKER),
    ),
    (TypeSet::SORCERY, Filter::HasType(TypeSet::SORCERY)),
];

/// "Of this color", one filter for each.
static COLORS: [(Color, Filter); 5] = [
    (Color::White, Filter::HasColor(ColorSet::of(Color::White))),
    (Color::Blue, Filter::HasColor(ColorSet::of(Color::Blue))),
    (Color::Black, Filter::HasColor(ColorSet::of(Color::Black))),
    (Color::Red, Filter::HasColor(ColorSet::of(Color::Red))),
    (Color::Green, Filter::HasColor(ColorSet::of(Color::Green))),
];

/// One ability a donor has, with what its words are read against.
pub(crate) struct Donated {
    /// The ability.
    pub(crate) modifier: Modifier,
    /// "You" in it.
    pub(crate) you: PlayerId,
    /// Its source and text.
    pub(crate) context: RuleContext,
    /// The object that has it.
    pub(crate) donor: ObjectId,
}

fn plain_context(source: ObjectId, text: TextChangeMap) -> RuleContext {
    RuleContext {
        source,
        text,
        resolved_name: None,
        resolved_subtype: None,
        reference: None,
        event_mana_value: None,
    }
}

/// The objects `who` names, in a fixed order.
fn donors<'a>(
    state: &'a GameState,
    who: Donors,
    you: PlayerId,
    context: RuleContext,
) -> Vec<&'a GameObject> {
    let of_cards = |filter: &'static Filter, zone: fn(PlayerId) -> ZoneLocation| {
        state
            .players
            .iter()
            .flat_map(|player| state.zones.list(zone(player.id)).iter())
            .filter_map(|&id| state.object(id))
            .filter(|card| {
                card.is_card()
                    && !card.status.contains(Status::FACE_DOWN)
                    && matches_with_context(filter, state, card, you, context)
            })
            .collect()
    };
    match who {
        Donors::Permanents(filter) => state
            .battlefield_seen()
            .filter_map(|id| state.object(id))
            .filter(|object| matches_with_context(filter, state, object, you, context))
            .collect(),
        Donors::InGraveyards(filter) => of_cards(filter, ZoneLocation::Graveyard),
        Donors::InExile(filter) => of_cards(filter, ZoneLocation::Exile),
        Donors::ExiledWithSource(filter) => {
            super::linked_exile_cards(state, you, context, None, filter)
                .into_iter()
                .filter_map(|id| state.object(id))
                .filter(|card| !card.status.contains(Status::FACE_DOWN))
                .collect()
        }
    }
}

/// Each ability among `wanted` the donors have.
///
/// A permanent has what continuous effects give it now, its own static
/// abilities among them. A card in another zone has what it prints without a
/// condition: no effect reaches it there and "as long as" is not judged for a
/// card that is no permanent.
pub(crate) fn donated(
    state: &GameState,
    who: Donors,
    you: PlayerId,
    context: RuleContext,
    wanted: fn(&Modifier) -> bool,
) -> Vec<Donated> {
    let mut found = Vec::new();
    for donor in donors(state, who, you, context) {
        if matches!(who, Donors::Permanents(_)) {
            found.extend(
                state
                    .effects
                    .iter()
                    .filter(|fx| wanted(&fx.modifier) && applies_to(state, fx, donor))
                    .filter(|fx| !is_lost(state, donor, fx))
                    .map(|fx| Donated {
                        modifier: fx.modifier,
                        you: fx.controller,
                        context: plain_context(
                            fx.source.unwrap_or(donor.id),
                            state.effect_text(fx),
                        ),
                        donor: donor.id,
                    }),
            );
            continue;
        }
        for ability in donor.printed_abilities(state.bases.as_ref()).iter() {
            if let AbilityDef::Static(printed) = ability
                && printed.condition.is_none()
                && matches!(printed.filter, Filter::This)
                && wanted(&printed.modifier)
            {
                found.push(Donated {
                    modifier: printed.modifier,
                    you: donor.owner,
                    context: plain_context(donor.id, TextChangeMap::IDENTITY),
                    donor: donor.id,
                });
            }
        }
    }
    found
}

/// Whether a loss of its kind took `fx`'s ability from `object`.
fn is_lost(state: &GameState, object: &GameObject, fx: &ContinuousEffect) -> bool {
    match fx.modifier {
        Modifier::ProtectionFrom(_) | Modifier::ProtectionBy(_) => {
            kind_is_lost(state, object, fx.timestamp, LostKind::Protection)
        }
        Modifier::HexproofFrom(_) | Modifier::HexproofFromOwnColors => {
            kind_is_lost(state, object, fx.timestamp, LostKind::HexproofFrom)
        }
        _ => false,
    }
}

/// Whether `object` lost abilities of this kind it has had since `since`. One
/// it gained after the loss stays (CR 613.7).
pub(crate) fn kind_is_lost(
    state: &GameState,
    object: &GameObject,
    since: u64,
    kind: LostKind,
) -> bool {
    state.effects.iter().any(|loss| {
        loss.modifier == Modifier::LoseKind(kind)
            && loss.timestamp >= since
            && applies_to(state, loss, object)
    })
}

/// The colors "protection from [color]" abilities older than a loss are gone
/// for.
fn lost_colors(state: &GameState, object: &GameObject, since: u64) -> ColorSet {
    state.effects.iter().fold(ColorSet::EMPTY, |lost, loss| {
        if let Modifier::LoseKind(LostKind::ProtectionFrom(color)) = loss.modifier
            && loss.timestamp >= since
            && applies_to(state, loss, object)
        {
            lost.union(ColorSet::of(color))
        } else {
            lost
        }
    })
}

/// The colors a quality names, when it names colors: "protection from white
/// and from black", "from the chosen color", "from the colors of permanents
/// you control". `None` for every other quality, "multicolored" and
/// "colored spells" among them, which are no protection from a color.
pub(crate) fn quality_colors(
    state: &GameState,
    filter: &Filter,
    you: PlayerId,
    context: RuleContext,
) -> Option<ColorSet> {
    match filter {
        Filter::HasColor(colors) => Some(*colors),
        Filter::OfSourceChosenColor | Filter::ChosenColor => state
            .object(context.source)
            .and_then(|source| source.chosen_color)
            .and_then(super::color_of_mana)
            .map(ColorSet::of),
        Filter::SharesColorWithSource => state
            .object_or_departed(context.source)
            .map(|source| source.characteristics().colors),
        Filter::SharesAColorWith(inner) => Some(
            state
                .battlefield_seen()
                .filter_map(|id| state.object(id))
                .filter(|other| matches_with_context(inner, state, other, you, context))
                .fold(ColorSet::EMPTY, |all, other| {
                    all.union(other.characteristics().colors)
                }),
        ),
        Filter::And(parts) => parts
            .iter()
            .find_map(|part| quality_colors(state, part, you, context)),
        Filter::Or(parts) => parts.iter().try_fold(ColorSet::EMPTY, |all, part| {
            quality_colors(state, part, you, context).map(|colors| all.union(colors))
        }),
        _ => None,
    }
}

/// Whether what `src` is keeps being protected from once the losses are
/// counted: an ability that names colors still holds for a source that has
/// one it did not lose.
fn survives_losses(
    state: &GameState,
    protected: &GameObject,
    since: u64,
    named: impl FnOnce() -> Option<ColorSet>,
    src: &GameObject,
) -> bool {
    if kind_is_lost(state, protected, since, LostKind::Protection) {
        return false;
    }
    let lost = lost_colors(state, protected, since);
    lost.is_empty()
        || named().is_none_or(|colors| {
            src.characteristics()
                .colors
                .intersects(colors.difference(lost))
        })
}

/// Whether a "protection from [quality]" whose quality `src` has is still
/// there: [`LostKind::Protection`] and [`LostKind::ProtectionFrom`].
pub(crate) fn protection_remains(
    state: &GameState,
    fx: &ContinuousEffect,
    protected: &GameObject,
    filter: &Filter,
    src: &GameObject,
) -> bool {
    survives_losses(
        state,
        protected,
        fx.timestamp,
        || {
            let context = plain_context(fx.source.unwrap_or(protected.id), state.effect_text(fx));
            quality_colors(state, filter, fx.controller, context)
        },
        src,
    )
}

/// Whether `src` has a quality one donated protection ability names.
fn donated_protection_holds(
    state: &GameState,
    ability: &Donated,
    src: &GameObject,
    judge: Judge,
) -> bool {
    match ability.modifier {
        Modifier::ProtectionFrom(filter)
        | Modifier::ProtectionBy(ProtectionBy::Keeping { from: filter, .. }) => {
            judge(filter, state, src, ability.you, ability.context)
        }
        // "Each of its colors" is the donor's own, for the ability it has is
        // protection from those (CR 702.16h).
        Modifier::ProtectionBy(ProtectionBy::ItsOwn(filter)) => judge(
            filter,
            state,
            src,
            ability.you,
            plain_context(ability.donor, ability.context.text),
        ),
        Modifier::ProtectionBy(ProtectionBy::ManaValuesAmong(filter)) => {
            shares_mana_value(state, filter, ability.you, ability.context, src)
        }
        Modifier::ProtectionBy(ProtectionBy::OutsideCommanderIdentity) => src
            .characteristics()
            .colors
            .intersects(outside_identity(state, ability.you)),
        _ => false,
    }
}

/// The colors one donated protection ability names.
fn donated_colors(state: &GameState, ability: &Donated) -> ColorSet {
    match ability.modifier {
        Modifier::ProtectionFrom(filter)
        | Modifier::ProtectionBy(ProtectionBy::Keeping { from: filter, .. }) => {
            quality_colors(state, filter, ability.you, ability.context).unwrap_or(ColorSet::EMPTY)
        }
        Modifier::ProtectionBy(ProtectionBy::ItsOwn(filter)) => quality_colors(
            state,
            filter,
            ability.you,
            plain_context(ability.donor, ability.context.text),
        )
        .unwrap_or(ColorSet::EMPTY),
        Modifier::ProtectionBy(ProtectionBy::OutsideCommanderIdentity) => {
            outside_identity(state, ability.you)
        }
        _ => ColorSet::EMPTY,
    }
}

/// Protection abilities a donor can hand on. One that is itself handed on
/// from permanents is left out: two of them would ask each other for ever.
fn donates_protection(modifier: &Modifier) -> bool {
    matches!(
        modifier,
        Modifier::ProtectionFrom(_)
            | Modifier::ProtectionBy(
                ProtectionBy::ItsOwn(_)
                    | ProtectionBy::ManaValuesAmong(_)
                    | ProtectionBy::OutsideCommanderIdentity
                    | ProtectionBy::Keeping { .. }
            )
    )
}

/// The colors outside the color identity of `player`'s commanders. Without a
/// commander the quality is undefined and names no color (CR 903.4f).
fn outside_identity(state: &GameState, player: PlayerId) -> ColorSet {
    if state
        .commanders
        .get(usize::from(player.get()))
        .is_none_or(|commanders| commanders.is_empty())
    {
        return ColorSet::EMPTY;
    }
    ColorSet::ALL.difference(state.commander_colors(player))
}

fn shares_mana_value(
    state: &GameState,
    filter: &Filter,
    you: PlayerId,
    context: RuleContext,
    src: &GameObject,
) -> bool {
    let value = src.characteristics().mana_value();
    state.battlefield_seen().any(|id| {
        state.object(id).is_some_and(|object| {
            object.characteristics().mana_value() == value
                && matches_with_context(filter, state, object, you, context)
        })
    })
}

/// Whether `fx`, a [`Modifier::ProtectionBy`] on `protected`, protects it from
/// `src`. The caller asks whether `fx` applies to it at all.
pub(crate) fn protection_by_holds(
    state: &GameState,
    fx: &ContinuousEffect,
    by: ProtectionBy,
    protected: &GameObject,
    src: &GameObject,
    judge: Judge,
    asked: Asked,
) -> bool {
    let you = fx.controller;
    let text = state.effect_text(fx);
    let of_effect = plain_context(fx.source.unwrap_or(protected.id), text);
    let of_itself = plain_context(protected.id, text);
    match by {
        ProtectionBy::ItsOwn(filter) => {
            judge(filter, state, src, you, of_itself)
                && survives_losses(
                    state,
                    protected,
                    fx.timestamp,
                    || quality_colors(state, filter, you, of_itself),
                    src,
                )
        }
        ProtectionBy::ManaValuesAmong(filter) => {
            shares_mana_value(state, filter, you, of_effect, src)
                && !kind_is_lost(state, protected, fx.timestamp, LostKind::Protection)
        }
        ProtectionBy::OutsideCommanderIdentity => {
            let colors = outside_identity(state, you);
            src.characteristics().colors.intersects(colors)
                && survives_losses(state, protected, fx.timestamp, || Some(colors), src)
        }
        ProtectionBy::Of(who) => donated(state, who, you, of_effect, donates_protection)
            .iter()
            .any(|ability| {
                donated_protection_holds(state, ability, src, judge)
                    && survives_losses(
                        state,
                        protected,
                        fx.timestamp,
                        || Some(donated_colors(state, ability)).filter(|colors| !colors.is_empty()),
                        src,
                    )
            }),
        ProtectionBy::FromColorsOf(who) => {
            let colors = donated(state, who, you, of_effect, donates_protection)
                .iter()
                .fold(ColorSet::EMPTY, |all, ability| {
                    all.union(donated_colors(state, ability))
                });
            src.characteristics().colors.intersects(colors)
                && survives_losses(state, protected, fx.timestamp, || Some(colors), src)
        }
        ProtectionBy::Keeping { from, keeps } => {
            let kept = asked == Asked::ToStayAttached
                && src.attached_to == Some(protected.id)
                && matches_with_context(keeps, state, src, you, of_effect);
            !kept
                && judge(from, state, src, you, of_effect)
                && survives_losses(
                    state,
                    protected,
                    fx.timestamp,
                    || quality_colors(state, from, you, of_effect),
                    src,
                )
        }
    }
}

/// Landwalk abilities beside the five that are keyword bits.
fn donates_landwalk(modifier: &Modifier) -> bool {
    matches!(
        modifier,
        Modifier::LandwalkMatching(_) | Modifier::LandwalkOfSubtype { .. }
    )
}

/// Whether a landwalk ability the donors of `fx` have keeps creatures of
/// `defending` from blocking (CR 702.14c).
pub(crate) fn borrowed_landwalk_holds(
    state: &GameState,
    fx: &ContinuousEffect,
    who: Donors,
    attacker: ObjectId,
    defending: PlayerId,
) -> bool {
    let context = plain_context(fx.source.unwrap_or(attacker), state.effect_text(fx));
    donated(state, who, fx.controller, context, donates_landwalk)
        .iter()
        .any(|ability| {
            let (subtype, lands) = match ability.modifier {
                Modifier::LandwalkOfSubtype { subtype, lands } => (Some(subtype), lands),
                Modifier::LandwalkMatching(lands) => (None, lands),
                _ => return false,
            };
            state.battlefield_seen().any(|id| {
                state.object(id).is_some_and(|land| {
                    let chars = land.characteristics();
                    land.controller == defending
                        && chars.types.contains(TypeSet::LAND)
                        && subtype.is_none_or(|subtype| chars.subtypes.contains(subtype))
                        && matches_with_context(lands, state, land, ability.you, ability.context)
                })
            })
        })
}

fn donates_hexproof_from(modifier: &Modifier) -> bool {
    matches!(
        modifier,
        Modifier::HexproofFrom(_)
            | Modifier::HexproofFromOwnColors
            | Modifier::HexproofFromAbilities
    )
}

/// Whether a "hexproof from [quality]" ability the donors of `fx` have keeps
/// `src` from targeting. The caller has asked whether hexproof counts at all.
pub(crate) fn borrowed_hexproof_holds(
    state: &GameState,
    fx: &ContinuousEffect,
    who: Donors,
    object: ObjectId,
    src: &GameObject,
    is_spell: bool,
) -> bool {
    let context = plain_context(fx.source.unwrap_or(object), state.effect_text(fx));
    donated(state, who, fx.controller, context, donates_hexproof_from)
        .iter()
        .any(|ability| match ability.modifier {
            Modifier::HexproofFrom(filter) => {
                matches_with_context(filter, state, src, ability.you, ability.context)
            }
            Modifier::HexproofFromOwnColors => state.object(ability.donor).is_some_and(|donor| {
                src.characteristics()
                    .colors
                    .intersects(donor.characteristics().colors)
            }),
            Modifier::HexproofFromAbilities => !is_spell,
            _ => false,
        })
}

/// The toxic values effects give `object`, summed (CR 702.164b). Its own
/// printed ones are read with its abilities.
pub(crate) fn granted_toxic(state: &GameState, object: &GameObject) -> u16 {
    state
        .effects
        .iter()
        .filter_map(|fx| match fx.modifier {
            Modifier::GrantToxic(value) if applies_to(state, fx, object) => Some(u16::from(value)),
            _ => None,
        })
        .fold(0, u16::saturating_add)
}

/// "Protection from [each of these colors]", one ability for each
/// (CR 702.16g).
pub(crate) fn protections_from_colors(colors: ColorSet) -> Vec<Modifier> {
    COLORS
        .iter()
        .filter(|(color, _)| colors.contains(*color))
        .map(|(_, filter)| Modifier::ProtectionFrom(filter))
        .collect()
}

/// The protection abilities the donors have now, each as an ability of its
/// own that no longer looks at them (CR 608.2h).
pub(crate) fn protections_now(
    state: &GameState,
    who: Donors,
    you: PlayerId,
    context: RuleContext,
) -> Vec<Modifier> {
    let mut colors = ColorSet::EMPTY;
    let mut others: Vec<Modifier> = Vec::new();
    let mut add = |modifier: Modifier| {
        if !others.contains(&modifier) {
            others.push(modifier);
        }
    };
    let wanted = |modifier: &Modifier| {
        donates_protection(modifier)
            || matches!(modifier, Modifier::ProtectionFromExiledWithSourceTypes)
    };
    for ability in donated(state, who, you, context, wanted) {
        match ability.modifier {
            Modifier::ProtectionFrom(filter)
            | Modifier::ProtectionBy(
                ProtectionBy::Keeping { from: filter, .. } | ProtectionBy::ItsOwn(filter),
            ) => {
                let named = donated_colors(state, &ability);
                if named.is_empty() {
                    add(Modifier::ProtectionFrom(filter));
                } else {
                    colors = colors.union(named);
                }
            }
            Modifier::ProtectionBy(ProtectionBy::OutsideCommanderIdentity) => {
                colors = colors.union(donated_colors(state, &ability));
            }
            Modifier::ProtectionFromExiledWithSourceTypes => {
                let exiled = super::linked_exile_cards(
                    state,
                    ability.you,
                    ability.context,
                    None,
                    &Filter::Any,
                )
                .into_iter()
                .filter_map(|id| state.object(id))
                .fold(TypeSet::EMPTY, |all, card| {
                    all.union(card.characteristics().types)
                });
                for (kind, filter) in &TYPES {
                    if exiled.intersects(*kind) {
                        add(Modifier::ProtectionFrom(filter));
                    }
                }
            }
            other => add(other),
        }
    }
    others.extend(protections_from_colors(colors));
    others
}

/// The landwalk abilities beside the five basic ones the donors have now.
pub(crate) fn landwalks_now(
    state: &GameState,
    who: Donors,
    you: PlayerId,
    context: RuleContext,
) -> Vec<Modifier> {
    let mut found: Vec<Modifier> = Vec::new();
    for ability in donated(state, who, you, context, donates_landwalk) {
        if !found.contains(&ability.modifier) {
            found.push(ability.modifier);
        }
    }
    found
}
