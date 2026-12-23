//! Arcum Dagsson as rules revision 5 holds it: it searches without asking
//! whether to, and a search declined still counts as one. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::And(&[Filter::CREATURE, Filter::ARTIFACT]);

static SEARCH2: Filter = Filter::And(&[Filter::ARTIFACT, Filter::NONCREATURE]);

card!(
    index = index::ARCUM_DAGSSON,
    oracle_id = "0fdfe986-0216-468b-aac8-bbcf588fd894",
    scryfall_id = "f5ecf811-2efc-4fa6-9af8-ef09f559ec1a",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Arcum Dagsson",
        mana_cost = mana!("{3}{U}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::ARTIFICER],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[activated!(
        Cost::TAP,
        &[
            Effect::RememberTargetsThen {
                then: &[Effect::SacrificeAll {
                    filter: &Filter::IsRemembered
                }]
            },
            Effect::SearchLibraryOf {
                library: PlayerRel::ControllerOfTarget,
                owner_searches: true,
                filter: &SEARCH2,
                mana_value: None,
                finds: &[Find::BATTLEFIELD],
                optional: true
            }
        ],
        target = Some(TargetSpec::Object(&TARGET1))
    ),],
);
