//! Lim-Dûl's Vault — {U}{B} — Instant
//! Oracle: Look at the top five cards of your library. As many times as you choose, you may pay 1 life, put those cards on the bottom of your library in any order, then look at the top five cards of your library. Then shuffle and put the last cards you looked at this way on top in any order.
//! Set: C13 #197 — Commander 2013 | Scryfall ID: cec89c38-0b72-44b0-ac6c-7eb9503e1256 | Oracle ID: 3f8e7a45-4c6e-4ee6-93d0-b7de9715ec97
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::LIM_DUL_S_VAULT,
    oracle_id = "3f8e7a45-4c6e-4ee6-93d0-b7de9715ec97",
    scryfall_id = "cec89c38-0b72-44b0-ac6c-7eb9503e1256",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Lim-Dûl's Vault",
        mana_cost = mana!("{U}{B}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(&[
        Effect::RepeatProcess {
            effects: &[
                Effect::LookAtTopOf {
                    player: PlayerRel::You,
                    count: 5
                },
                Effect::PlayerMayPayLifeThen {
                    player: PlayerRel::You,
                    life: Amount::Fixed(1),
                    effects: &[Effect::TopToBottomInAnyOrder { count: 5 }]
                }
            ],
            max_times: None,
            pre_condition: None,
            // The life paid on this pass (CR 119.4): refused once, it is over.
            post_condition: Some(Condition::AmountAtLeast(
                Amount::ThisWay(ThisWay::LifeLost),
                1
            )),
            optional: false,
            optional_before_first: false,
            per_pass_this_way: true
        },
        Effect::ShuffleBelowTop { keep: 5 },
        Effect::ReorderTopLibrary { count: 5 }
    ])],
);
