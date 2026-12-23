//! Jirina Kudro as rules revision 5 holds it: its target, count or token takes
//! in what the card leaves out, or it does unasked what it may do. Fixed in
//! revision 6 (`COMPAT(rules_revision 6)`). A verbatim copy of the definition
//! from before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::JIRINA_KUDRO,
    oracle_id = "b122bf99-b003-452a-a854-b25597ff7ca2",
    scryfall_id = "6e660d42-f5d3-452a-9662-74e18a1ae9e4",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Red, Color::White]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Jirina Kudro",
        mana_cost = mana!("{1}{R}{W}{B}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::SOLDIER],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::CreateTokenN {
                token: &generated_tokens::HUMAN_1_1_WHITE,
                amount: Amount::CommanderCasts(PlayerRel::You)
            }]
        ),
        static_ability!(
            Filter::And(&[
                Filter::HasSubtype(subtypes::creature::HUMAN),
                Filter::Another,
                Filter::ControlledByYou
            ]),
            Modifier::ModifyPT(2, 0)
        ),
    ],
);
