//! Early Harvest as rules revision 5 holds it: only in part. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::EARLY_HARVEST,
    oracle_id = "32001382-3079-4bbe-8d86-05da654c0d1a",
    scryfall_id = "22113d08-ecc9-4efd-90f1-00d699582ec3",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Partial(
        "Target yourself to untap all basic lands you control; filtering basic lands controlled by another targeted player is unsupported."
    ),
    faces = &[face!(
        name = "Early Harvest",
        mana_cost = mana!("{1}{G}{G}"),
        types = TypeSet::INSTANT,
    ),],
    // NOT SUPPORTED: Basic lands controlled by another targeted player cannot be selected by a filter.
    abilities = &[spell!(
        &[Effect::UntapAll {
            filter: &Filter::YOUR_BASIC_LAND
        }],
        targets = Some(TargetReq::one(TargetSpec::Player(PlayerRel::You))),
    )],
);
