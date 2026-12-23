//! Chemister's Trick — {U}{R} — Instant
//! Oracle: Target creature you don't control gets -2/-0 until end of turn and attacks this turn if able.
//! Oracle: Overload {3}{U}{R} (You may cast this spell for its overload cost. If you do, change "target" in its text to "each.")
//! Set: RTR #149 — Return to Ravnica | Scryfall ID: dbfc2748-351f-4b5d-8a7e-bc51851578bb | Oracle ID: daf22b20-3d87-429c-99fe-2f3d4c6fee24
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static NOT_YOURS: Filter = Filter::And(&[Filter::CREATURE, Filter::Not(&Filter::ControlledByYou)]);

card!(
    index = index::CHEMISTER_S_TRICK,
    oracle_id = "daf22b20-3d87-429c-99fe-2f3d4c6fee24",
    scryfall_id = "dbfc2748-351f-4b5d-8a7e-bc51851578bb",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Chemister's Trick",
        mana_cost = mana!("{U}{R}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[AbilityDef::ModalSpell {
        choose: ModeCount::ONE,
        modes: &[
            mode!(
                &[
                    Effect::PumpTarget {
                        power: Amount::NegXFixed(2),
                        toughness: Amount::Fixed(0),
                        keywords: KeywordSet::EMPTY,
                        duration: Duration::UntilEndOfTurn
                    },
                    Effect::ModifyTargets {
                        modifier: Modifier::AttacksEachCombat,
                        duration: Duration::UntilEndOfTurn
                    }
                ],
                targets = Some(TargetReq::one(TargetSpec::Object(&NOT_YOURS)))
            ),
            mode!(
                &[
                    Effect::PumpFilter {
                        filter: &NOT_YOURS,
                        controlled_by: None,
                        power: Amount::NegXFixed(2),
                        toughness: Amount::Fixed(0),
                        keywords: KeywordSet::EMPTY,
                        duration: Duration::UntilEndOfTurn
                    },
                    Effect::continuous(
                        &NOT_YOURS,
                        Modifier::AttacksEachCombat,
                        Duration::UntilEndOfTurn
                    )
                ],
                cost_override = Some(mana!("{3}{U}{R}"))
            )
        ]
    },],
);
