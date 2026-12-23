//! Tablet of the Guilds — {2} — Artifact
//! Oracle: As this artifact enters, choose two colors.
//! Oracle: Whenever you cast a spell, if it's at least one of the chosen colors, you gain 1 life for each of the chosen colors it is.
//! Set: RTR #235 — Return to Ravnica | Scryfall ID: 6b006384-6fb6-4129-b1d2-7674d1141f8f | Oracle ID: 71ce7034-1400-4e7c-9ef3-37baed669faf
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static OF_BOTH: Filter = Filter::And(&[
    Filter::OfSourceChosenColor,
    Filter::Is(Trait::OfSourceSecondColor),
]);
static OF_EITHER: Filter = Filter::And(&[
    Filter::ControlledByYou,
    Filter::Or(&[
        Filter::OfSourceChosenColor,
        Filter::Is(Trait::OfSourceSecondColor),
    ]),
]);

card!(
    index = index::TABLET_OF_THE_GUILDS,
    oracle_id = "71ce7034-1400-4e7c-9ef3-37baed669faf",
    scryfall_id = "6b006384-6fb6-4129-b1d2-7674d1141f8f",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Tablet of the Guilds",
        mana_cost = mana!("{2}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[triggered!(
        Trigger::SpellCast(&OF_EITHER),
        &[Effect::IfCondition {
            condition: Condition::ObjectMatches {
                what: &TargetSpec::EventObject,
                filter: &OF_BOTH
            },
            then: &[Effect::GainLife {
                amount: Amount::Fixed(2)
            }],
            otherwise: &[Effect::GainLife {
                amount: Amount::Fixed(1)
            }]
        }]
    ),],
);
