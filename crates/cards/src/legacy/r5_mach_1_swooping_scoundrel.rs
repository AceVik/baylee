//! MACH-1, Swooping Scoundrel as rules revision 5 holds it:
//! "when MACH-1 enters and whenever you gain life" was one ability
//! for each event, each with a limit of its own. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from
//! before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::MACH_1_SWOOPING_SCOUNDREL,
    oracle_id = "75810ce7-328c-4512-8e36-fd3badbd3997",
    scryfall_id = "f3933900-a6f7-411c-be2a-96fe7c28f972",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::FLYING,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "MACH-1, Swooping Scoundrel",
        mana_cost = mana!("{1}{B}"),
        types = TypeSet::ARTIFACT.union(TypeSet::CREATURE),
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::VILLAIN],
        power = Some(1),
        toughness = Some(3),
    ),],
    abilities = &[
        triggered!(Trigger::ETB, &[Effect::surveil(1)], once_per_turn = true),
        triggered!(
            Trigger::GainsLife(PlayerRel::You),
            &[Effect::surveil(1)],
            once_per_turn = true
        ),
    ],
);
