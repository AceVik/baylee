//! Heat Shimmer as rules revision 5 holds it: the token had no ability of its
//! own to exile it, so a copy of the token stayed. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::HEAT_SHIMMER,
    oracle_id = "5c80d39e-f3af-4d24-bca0-19f0bd0f5082",
    scryfall_id = "86956f26-3761-4841-a9b5-f8205bf01f19",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Heat Shimmer",
        mana_cost = mana!("{2}{R}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[Effect::CreateTokenCopy {
            target: TargetSpec::Object(&Filter::CREATURE),
            controller: PlayerRel::You,
            amount: Amount::Fixed(1),
            mods: &[CopyMod::AddKeyword(KeywordSet::HASTE)],
            tapped: false,
            attacking: false,
            haste_until_eot: false,
            cleanup: CopyCleanup::ExileAtNextEndStep
        }],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    ),],
);
