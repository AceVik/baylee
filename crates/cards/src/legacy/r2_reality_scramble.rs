//! Reality Scramble as rules revision 2 holds it: the definition the reader
//! wrote from the Card-Forge script before upstream respelled it. From revision
//! 3 the reader no longer reads the card, and it is a stub until it does. Fixed
//! in revision 3 (`COMPAT(rules_revision 3)`). A verbatim copy of the
//! definition from before the fix, so a record from before it replays with the
//! hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::REALITY_SCRAMBLE,
    oracle_id = "afad2e76-4b53-4884-8f96-ba68b0808990",
    scryfall_id = "34337c23-5dad-4ea3-84e9-aae7e34b2b17",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    keywords = KeywordSet::RETRACE,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Reality Scramble",
        mana_cost = mana!("{2}{R}{R}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[Effect::CaptureAffected {
            first: &[Effect::PutTargetOnBottomOfLibrary],
            then: &[Effect::RevealUntil {
                filter: &Filter::SharesCardTypeWithRemembered,
                found: SearchDest::Battlefield
            }]
        }],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::OwnedByYou)))
    ),],
);
