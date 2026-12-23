//! Dominion Infiltration as rules revision 5 holds it: a gain or a change
//! without a printed end ends with the turn. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::DOMINION_INFILTRATION,
    oracle_id = "30597aff-ebb6-4927-b350-fe559fb92c8f",
    scryfall_id = "38b7cc7c-e6f0-4460-83c0-0bcd1ab5b4cf",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Dominion Infiltration",
        mana_cost = mana!("{X}{R}{R}{R}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[Effect::CreateTokenCopy {
            target: TargetSpec::Object(&Filter::OPPONENT_CREATURE),
            controller: PlayerRel::You,
            amount: Amount::Fixed(1),
            mods: &[CopyMod::AddKeyword(KeywordSet::CHANGELING)],
            tapped: false,
            attacking: false,
            haste_until_eot: true,
            cleanup: CopyCleanup::ExileAtNextEndStep
        }],
        targets = Some(TargetReq::x_targets(TargetSpec::Object(
            &Filter::OPPONENT_CREATURE
        )))
    ),],
);
