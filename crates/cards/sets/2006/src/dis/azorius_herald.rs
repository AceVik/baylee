//! Azorius Herald — {2}{W} — Creature — Spirit
//! Oracle: This creature can't be blocked.
//! Oracle: When this creature enters, you gain 4 life.
//! Oracle: When this creature enters, sacrifice it unless {U} was spent to cast it.
//! Set: C13 #6 — Commander 2013 | Scryfall ID: 813cea4e-1e87-4d2f-a580-16805ff53ff0 | Oracle ID: a0476da9-51b1-4cd3-90c4-ad01d0e4c3d6
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::AZORIUS_HERALD,
    oracle_id = "a0476da9-51b1-4cd3-90c4-ad01d0e4c3d6",
    scryfall_id = "813cea4e-1e87-4d2f-a580-16805ff53ff0",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Blue]),
    coverage = Coverage::Implemented,
    keywords = KeywordSet::UNBLOCKABLE,
    faces = &[face!(
        name = "Azorius Herald",
        mana_cost = mana!("{2}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::SPIRIT],
        power = Some(2),
        toughness = Some(1),
    ),],
    abilities = &[
        triggered!(Trigger::ETB, &[Effect::gain_life(4)]),
        triggered!(
            Trigger::ETB,
            &[Effect::IfCondition {
                condition: Condition::Not(&Condition::AmountAtLeast(
                    Amount::ManaColorSpentToCast(ManaColor::Blue),
                    1
                )),
                then: &[Effect::SacrificeSelf],
                otherwise: &[]
            }]
        ),
    ],
);
