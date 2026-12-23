//! March of Otherworldly Light — {X}{W} — Instant
//! Oracle: As an additional cost to cast this spell, you may exile any number of white cards from your hand. This spell costs {2} less to cast for each card exiled this way.
//! Oracle: Exile target artifact, creature, or enchantment with mana value X or less.
//! Set: NEO #28 — Kamigawa: Neon Dynasty | Scryfall ID: 553fb946-2706-475b-89f9-e4355ec9ea2b | Oracle ID: ed06e421-480c-40c8-8c3e-1e466e5327b2
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

/// "White cards from your hand".
static WHITE_CARD: Filter = Filter::HasColor(ColorSet::from_slice(&[Color::White]));
/// "Artifact, creature, or enchantment with mana value X or less".
static WITHIN_X: Filter = Filter::And(&[
    Filter::HasType(
        TypeSet::ARTIFACT
            .union(TypeSet::CREATURE)
            .union(TypeSet::ENCHANTMENT),
    ),
    Filter::CmcAtMostX,
]);

card!(
    index = index::MARCH_OF_OTHERWORLDLY_LIGHT,
    oracle_id = "ed06e421-480c-40c8-8c3e-1e466e5327b2",
    scryfall_id = "553fb946-2706-475b-89f9-e4355ec9ea2b",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "March of Otherworldly Light",
        mana_cost = mana!("{X}{W}"),
        types = TypeSet::INSTANT,
        chosen_costs = &[ChosenCost::AnyNumber {
            each: CostPart::ExileFromHand(&WHITE_CARD),
            less: 2,
            copies: false,
        }],
    ),],
    abilities = &[spell!(
        &[Effect::exile(TargetSpec::Object(&WITHIN_X))],
        targets = Some(TargetReq::one(TargetSpec::Object(&WITHIN_X)))
    ),],
);
