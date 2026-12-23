//! Avengers Disassembled as rules revision 5 holds it: it searches without
//! asking whether to, and a search declined still counts as one. Fixed in
//! revision 6 (`COMPAT(rules_revision 6)`). A verbatim copy of the definition
//! from before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

use baylee_cards_dsl::prelude::*;

static SEARCH1: Filter = Filter::And(&[Filter::LAND, Filter::HasSupertype(SupertypeSet::BASIC)]);

card!(
    index = index::AVENGERS_DISASSEMBLED,
    oracle_id = "34493cf5-7586-48ef-806d-57273b2ab034",
    scryfall_id = "72d3e750-870b-497d-80d7-e3df097db554",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Avengers Disassembled",
        mana_cost = mana!("{1}{R}{R}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[AbilityDef::ModalSpell {
        choose: ModeCount { min: 1, max: 2 },
        modes: &[
            mode!(&[Effect::DealDamageEach {
                amount: Amount::Fixed(3),
                filter: &Filter::CREATURE
            }]),
            mode!(
                &[
                    Effect::destroy(TargetSpec::Object(&Filter::LAND)),
                    Effect::SearchLibraryOf {
                        library: PlayerRel::ControllerOfTarget,
                        owner_searches: true,
                        filter: &SEARCH1,
                        mana_value: None,
                        finds: &[Find::BATTLEFIELD_TAPPED],
                        optional: true
                    }
                ],
                targets = Some(TargetReq::one(TargetSpec::Object(&Filter::LAND)))
            )
        ]
    },],
);
