//! Duggan, Private Detective as rules revision 9 holds it: "activate only once"
//! is an exhaust ability, which other cards listen for. Fixed in revision 10
//! (`COMPAT(rules_revision 10)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::DUGGAN_PRIVATE_DETECTIVE,
    oracle_id = "0fbe3805-b59b-47fc-ab21-f05a4aa4cfe0",
    scryfall_id = "ad21aafe-c093-40db-830e-da4c87055254",
    color_identity = ColorSet::from_slice(&[Color::Green, Color::Blue]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Duggan, Private Detective",
        mana_cost = mana!("{2}{G}{U}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::DETECTIVE],
        power = Some(0),
        toughness = Some(0),
    ),],
    abilities = &[
        static_ability!(
            Filter::This,
            Modifier::CharacteristicPT {
                count: PtCount::CardsInHand(PlayerRel::You),
                toughness_plus: 0
            }
        ),
        triggered!(
            Trigger::ETB,
            &[Effect::CreateToken {
                token: &generated_tokens::CLUE
            }]
        ),
        triggered!(
            Trigger::Attacks(&Filter::This),
            &[Effect::CreateToken {
                token: &generated_tokens::CLUE
            }]
        ),
        activated!(
            cost!("{1}{G}", TapSelf),
            &[Effect::DealDamage {
                amount: Amount::Times {
                    base: &Amount::SourcePower,
                    factor: 2
                },
                target: TargetSpec::Object(&Filter::ANOTHER_CREATURE)
            }],
            target = Some(TargetSpec::Object(&Filter::ANOTHER_CREATURE)),
            limit = ActivationLimit::Exhaust
        ),
    ],
);
