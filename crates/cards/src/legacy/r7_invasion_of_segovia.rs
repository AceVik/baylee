//! Invasion of Segovia // Caetus, Sea Tyrant of Segovia as rules revision 7
//! holds it: its target had to be the player's own, though the card does not
//! say whose. Fixed in revision 8 (`COMPAT(rules_revision 8)`). A verbatim copy
//! of the definition from before the fix, so a record from before it replays
//! with the hashes it holds. Never edit.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::INVASION_OF_SEGOVIA,
    oracle_id = "7b3c0d89-55ed-43d7-a00a-7b060857ec4e",
    scryfall_id = "9df3e743-7bb8-482a-afd1-4d51119d416c",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Generated,
    faces = &[
        face!(
            name = "Invasion of Segovia",
            mana_cost = mana!("{2}{U}"),
            types = TypeSet::BATTLE,
            subtypes = &[subtypes::battle::SIEGE],
            defense = Some(4),
            abilities = &[triggered!(
                Trigger::ETB,
                &[Effect::CreateTokenN {
                    token: &generated_tokens::KRAKEN_1_1_BLUE_TRAMPLE,
                    amount: Amount::Fixed(2)
                }]
            ),],
        ),
        face!(
            name = "Caetus, Sea Tyrant of Segovia",
            types = TypeSet::CREATURE,
            supertypes = SupertypeSet::LEGENDARY,
            subtypes = &[subtypes::creature::SERPENT],
            power = Some(3),
            toughness = Some(3),
            color_indicator = ColorSet::from_slice(&[Color::Blue]),
            abilities = &[
                static_ability!(
                    Filter::And(&[
                        Filter::And(&[
                            Filter::NONCREATURE,
                            Filter::ControlledByYou,
                            Filter::WasCast
                        ]),
                        Filter::InZone(ZoneRef::Stack)
                    ]),
                    Modifier::AddKeyword(KeywordSet::CONVOKE)
                ),
                triggered!(
                    Trigger::StepBegin {
                        step: StepKind::End,
                        whose: PlayerRel::You
                    },
                    &[Effect::UntapTarget],
                    targets = Some(TargetReq::up_to(
                        TargetSpec::Object(&Filter::YOUR_CREATURE),
                        4
                    ))
                ),
            ],
            castable_from_hand = false,
        ),
    ],
);
