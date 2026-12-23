//! Volatile Fault as rules revision 5 holds it: it searches without asking
//! whether to, and a search declined still counts as one. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use crate::tokens::TREASURE;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static OPPONENT_NONBASIC_LAND: Filter = f!(opponents NONBASIC_LAND);

card!(
    index = index::VOLATILE_FAULT,
    oracle_id = "95c44f28-f7fa-4785-83b9-0d81be0db0c8",
    scryfall_id = "9385abf3-b067-4586-bf3d-175526cf8f0a",
    faces = &[face!(
        name = "Volatile Fault",
        types = TypeSet::LAND,
        subtypes = &[subtypes::land::CAVE],
    ),],
    coverage = Coverage::Implemented,
    abilities = &[
        mana_ability!(&[Effect::mana(ManaColor::Colorless, 1)]),
        activated!(
            cost!("{1}", TapSelf, SacrificeSelf),
            &[
                Effect::destroy(TargetSpec::Object(&OPPONENT_NONBASIC_LAND)),
                Effect::SearchLibraryOf {
                    library: PlayerRel::ControllerOfTarget,
                    owner_searches: true,
                    filter: &Filter::BASIC_LAND,
                    mana_value: None,
                    finds: &[Find::BATTLEFIELD],
                    optional: true,
                },
                Effect::CreateToken { token: &TREASURE },
            ],
            target = Some(TargetSpec::Object(&OPPONENT_NONBASIC_LAND)),
        ),
    ],
);
