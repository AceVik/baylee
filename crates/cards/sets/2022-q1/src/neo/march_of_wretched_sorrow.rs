//! March of Wretched Sorrow — {X}{B} — Instant
//! Oracle: As an additional cost to cast this spell, you may exile any number of black cards from your hand. This spell costs {2} less to cast for each card exiled this way.
//! Oracle: March of Wretched Sorrow deals X damage to target creature or planeswalker and you gain X life.
//! Set: NEO #111 — Kamigawa: Neon Dynasty | Scryfall ID: 050a604e-6146-4e2e-88a5-863ecb3dfa1f | Oracle ID: 6e638332-fba1-4e91-9237-fdff23826640
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

/// "Black cards from your hand".
static BLACK_CARD: Filter = Filter::HasColor(ColorSet::from_slice(&[Color::Black]));
/// "Target creature or planeswalker".
static CREATURE_OR_WALKER: Filter = Filter::HasType(TypeSet::CREATURE.union(TypeSet::PLANESWALKER));

card!(
    index = index::MARCH_OF_WRETCHED_SORROW,
    oracle_id = "6e638332-fba1-4e91-9237-fdff23826640",
    scryfall_id = "050a604e-6146-4e2e-88a5-863ecb3dfa1f",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "March of Wretched Sorrow",
        mana_cost = mana!("{X}{B}"),
        types = TypeSet::INSTANT,
        chosen_costs = &[ChosenCost::AnyNumber {
            each: CostPart::ExileFromHand(&BLACK_CARD),
            less: 2,
            copies: false,
        }],
    ),],
    abilities = &[spell!(
        &[
            Effect::DealDamage {
                amount: Amount::X,
                target: TargetSpec::Object(&CREATURE_OR_WALKER),
            },
            Effect::GainLife { amount: Amount::X },
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&CREATURE_OR_WALKER)))
    ),],
);
