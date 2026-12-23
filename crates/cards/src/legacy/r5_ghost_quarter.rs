//! Ghost Quarter as rules revision 5 holds it: it searches without asking
//! whether to, and a search declined still counts as one. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::GHOST_QUARTER,
    oracle_id = "2ec4288e-34c6-4831-a2c0-ba1ca1d9d1dc",
    scryfall_id = "12f8071c-8955-4aa2-889c-6043df047223",
    faces = &[face!(name = "Ghost Quarter", types = TypeSet::LAND,),],
    coverage = Coverage::Implemented,
    abilities = &[
        mana_ability!(&[Effect::mana(ManaColor::Colorless, 1)]),
        activated!(
            cost!(TapSelf, SacrificeSelf),
            &[
                Effect::destroy(TargetSpec::Object(&Filter::LAND)),
                Effect::SearchLibraryOf {
                    library: PlayerRel::ControllerOfTarget,
                    owner_searches: true,
                    filter: &Filter::BASIC_LAND,
                    mana_value: None,
                    finds: &[Find::BATTLEFIELD],
                    optional: true,
                },
            ],
            target = Some(TargetSpec::Object(&Filter::LAND)),
        ),
    ],
);
