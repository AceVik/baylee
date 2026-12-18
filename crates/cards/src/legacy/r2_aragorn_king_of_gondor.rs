//! Aragorn, King of Gondor as rules revision 2 holds it: the definition the
//! reader wrote before reader rules this file had not been regenerated through,
//! until the full run of 17.12.2026. Fixed in revision 3
//! (`COMPAT(rules_revision 3)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::ARAGORN_KING_OF_GONDOR,
    oracle_id = "be97c400-c690-426d-a39e-4082080a3823",
    scryfall_id = "1c7ac04c-8510-468b-aa6f-f249bde9ff87",
    color_identity = ColorSet::from_slice(&[Color::Red, Color::Blue, Color::White]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::VIGILANCE.union(KeywordSet::LIFELINK),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Aragorn, King of Gondor",
        mana_cost = mana!("{1}{U}{R}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::NOBLE],
        power = Some(4),
        toughness = Some(4),
    ),],
    abilities = &[
        triggered!(Trigger::ETB, &[Effect::BecomeMonarch(PlayerRel::You)]),
        triggered!(
            Trigger::Attacks(&Filter::This),
            &[
                Effect::PumpTarget {
                    power: Amount::Fixed(0),
                    toughness: Amount::Fixed(0),
                    keywords: KeywordSet::CANT_BLOCK,
                    duration: Duration::UntilEndOfTurn
                },
                Effect::IfCondition {
                    condition: Condition::IsMonarch(PlayerRel::You),
                    then: &[Effect::continuous(
                        &Filter::CREATURE,
                        Modifier::AddKeyword(KeywordSet::CANT_BLOCK),
                        Duration::UntilEndOfTurn
                    )],
                    otherwise: &[]
                }
            ],
            targets = Some(TargetReq::up_to_one(TargetSpec::Object(&Filter::CREATURE)))
        ),
    ],
);
