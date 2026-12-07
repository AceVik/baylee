//! Stature, Size Shifter as rules revision 0 plays it: "can't be blocked if
//! her power is 1 or less" is a keyword granted in layer 6, so her power is
//! read before her +1/+1 counters and she stays unblockable after a power-up
//! (report 01a23c74, Tetsuko Umezawa's reading; fixed in revision 1). A
//! verbatim copy of the definition from before the fix, so a record from
//! before it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::STATURE_SIZE_SHIFTER,
    oracle_id = "bd49a05c-ed51-4d69-ab9b-11192442ec17",
    scryfall_id = "fe692959-64ca-4065-9f9e-1abe590e3d0f",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Stature, Size Shifter",
        mana_cost = mana!("{U}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::HERO],
        power = Some(1),
        toughness = Some(1),
    ),],
    abilities = &[
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::This, Filter::PowerAtMost(1)]),
            Modifier::AddKeyword(KeywordSet::UNBLOCKABLE)
        ),
        activated!(
            cost!("{X}{U}{U}"),
            &[Effect::AddCounter {
                kind: CounterKind::P1P1,
                amount: Amount::X
            }],
            limit = ActivationLimit::OncePerPermanent,
            cost_reduction = Some(CostReduction::OwnManaCostIfEnteredThisTurn)
        ),
    ],
);
