//! Oath of Lieges as rules revision 5 holds it: it searches without asking
//! whether to, and a search declined still counts as one. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::OATH_OF_LIEGES,
    oracle_id = "87038354-6762-4069-be34-7d40ae308a8d",
    scryfall_id = "470a2092-eeda-4557-8cee-ac401b61a225",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Oath of Lieges",
        mana_cost = mana!("{1}{W}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[triggered!(
        Trigger::StepBegin {
            step: StepKind::Upkeep,
            whose: PlayerRel::EachPlayer
        },
        &[Effect::SearchLibraryOf {
            library: PlayerRel::EventPlayer,
            owner_searches: true,
            filter: &Filter::BASIC_LAND,
            mana_value: None,
            finds: &[Find::BATTLEFIELD],
            optional: true
        }],
        targets = Some(
            TargetReq::one(TargetSpec::OpponentWithMoreThanActivePlayer(&Filter::LAND))
                .chosen_by_event_player()
        )
    ),],
);
