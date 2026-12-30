//! Padeem, Consul of Innovation as rules revision 8 holds it: The upkeep
//! ability checked the greatest mana value only on resolution. Fixed in
//! revision 9 (`COMPAT(rules_revision 9)`). A verbatim copy of the definition
//! from before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes::creature;

card!(
    index = index::PADEEM_CONSUL_OF_INNOVATION,
    oracle_id = "0c7ba712-6a99-4d2f-9242-a2163a11f69c",
    scryfall_id = "00a4aef8-64fc-4e9d-adac-ef4c85d40b4a",
    faces = &[face!(
        name = "Padeem, Consul of Innovation",
        mana_cost = mana!("{3}{U}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[creature::VEDALKEN, creature::ARTIFICER],
        power = Some(1),
        toughness = Some(4),
    )],
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    abilities = &[
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::You,
            },
            &[Effect::IfControlGreatestCmc {
                filter: &Filter::ARTIFACT,
                then: &[Effect::draw(1)],
            }]
        ),
        static_ability!(
            Filter::YOUR_ARTIFACT,
            Modifier::AddKeyword(KeywordSet::HEXPROOF)
        ),
    ],
);
