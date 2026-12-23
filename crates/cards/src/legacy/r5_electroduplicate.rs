//! Electroduplicate as rules revision 5 holds it: the token had no ability of
//! its own to sacrifice it; whoever made it did that, if they still controlled
//! it. Fixed in revision 6 (`COMPAT(rules_revision 6)`). A verbatim copy of the
//! definition from before the fix, so a record from before it replays with the
//! hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::ELECTRODUPLICATE,
    oracle_id = "112f2b3f-32e7-40b1-b80e-0b99184a840c",
    scryfall_id = "abb06b1c-5d4e-49b9-9c4a-e60ab656a257",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Electroduplicate",
        mana_cost = mana!("{2}{R}"),
        types = TypeSet::SORCERY,
        flashback = Some(mana!("{2}{R}{R}")),
    ),],
    abilities = &[spell!(
        &[Effect::CreateTokenCopy {
            target: TargetSpec::Object(&Filter::YOUR_CREATURE),
            controller: PlayerRel::You,
            amount: Amount::Fixed(1),
            mods: &[CopyMod::AddKeyword(KeywordSet::HASTE)],
            tapped: false,
            attacking: false,
            haste_until_eot: false,
            cleanup: CopyCleanup::SacrificeAtNextEndStep
        }],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::YOUR_CREATURE)))
    ),],
);
