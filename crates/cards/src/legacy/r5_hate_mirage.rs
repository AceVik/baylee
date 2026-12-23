//! Hate Mirage as rules revision 5 holds it: a gain or a change without a
//! printed end ends with the turn. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

static TARGET1: Filter = Filter::And(&[Filter::CREATURE, Filter::Not(&Filter::ControlledByYou)]);

card!(
    index = index::HATE_MIRAGE,
    oracle_id = "2db23ceb-448b-45d6-a931-d72e8ccdb541",
    scryfall_id = "9e58b2ad-0c5e-468e-983a-45d412454a67",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Hate Mirage",
        mana_cost = mana!("{3}{R}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[Effect::CreateTokenCopy {
            target: TargetSpec::Object(&TARGET1),
            controller: PlayerRel::You,
            amount: Amount::Fixed(1),
            mods: &[],
            tapped: false,
            attacking: false,
            haste_until_eot: true,
            cleanup: CopyCleanup::ExileAtNextEndStep
        }],
        targets = Some(TargetReq::up_to(TargetSpec::Object(&TARGET1), 2))
    ),],
);
