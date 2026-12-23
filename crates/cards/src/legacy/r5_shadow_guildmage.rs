//! Shadow Guildmage as rules revision 5 holds it: played in part, with a
//! printed sentence missing. Fixed in revision 6 (`COMPAT(rules_revision 6)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::SHADOW_GUILDMAGE,
    oracle_id = "cdda63d7-e3ea-455c-b7d4-c6cfdda2703c",
    scryfall_id = "960c2137-f2de-46c6-9b63-bbb208d3cfa8",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Red, Color::Blue]),
    coverage = Coverage::Partial(
        "the {U}, {T} ability (put target creature you control on top of its owner's library) is missing: the only effect that tucks a permanent, OwnerPutsOnTopOrBottom, lets the owner choose the bottom as well; the {R}, {T} ability deals 1 damage to any target and 1 damage to you as printed",
    ),
    faces = &[face!(
        name = "Shadow Guildmage",
        mana_cost = mana!("{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::WIZARD],
        power = Some(1),
        toughness = Some(1),
    ),],
    abilities = &[activated!(
        cost!("{R}", TapSelf),
        &[
            Effect::DealDamage {
                amount: Amount::Fixed(1),
                target: TargetSpec::AnyTarget,
            },
            Effect::DealDamage {
                amount: Amount::Fixed(1),
                target: TargetSpec::Player(PlayerRel::You),
            },
        ],
        target = Some(TargetSpec::AnyTarget),
    ),],
);
