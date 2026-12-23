//! All Good Things... — {3}{G}{U} — Enchantment — Saga
//! Oracle: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
//! Oracle: I, II, III — Draw two cards, then exile a card from your hand.
//! Oracle: IV — If all cards exiled with this Saga share a card type, you gain 10 life.
//! Set: TRK #226 — Star Trek | Scryfall ID: fe5dda31-159c-49c7-962e-a04b771256ea | Oracle ID: 61dc9770-1e29-49fa-a31b-b63b5f0496fb
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

/// No card exiled with this Saga is without the type: every one has it, and
/// where none is exiled they all have it (the card's own ruling).
macro_rules! all_are {
    ($type:ident) => {
        Condition::AmountCompare {
            left: &Amount::CountOf {
                filter: &Filter::LacksType(TypeSet::$type),
                zone: ZoneSel::LinkedExile,
            },
            op: AmountCmp::Equal,
            right: &Amount::Fixed(0),
        }
    };
}

/// The card types a card can have (CR 205.2a).
static SHARE_A_TYPE: &[Condition] = &[
    all_are!(ARTIFACT),
    all_are!(BATTLE),
    all_are!(CREATURE),
    all_are!(ENCHANTMENT),
    all_are!(INSTANT),
    all_are!(KINDRED),
    all_are!(LAND),
    all_are!(PLANESWALKER),
    all_are!(SORCERY),
];

card!(
    index = index::ALL_GOOD_THINGS,
    oracle_id = "61dc9770-1e29-49fa-a31b-b63b5f0496fb",
    scryfall_id = "fe5dda31-159c-49c7-962e-a04b771256ea",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "All Good Things...",
        mana_cost = mana!("{3}{G}{U}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::SAGA],
    ),],
    abilities = &[
        chapters!(
            &[1, 2, 3],
            &[
                Effect::draw(2),
                Effect::ExileChosenFromHandWithSource(&Filter::Any)
            ]
        ),
        chapter!(
            4,
            &[Effect::IfCondition {
                condition: Condition::Any(SHARE_A_TYPE),
                then: &[Effect::GainLife {
                    amount: Amount::Fixed(10)
                }],
                otherwise: &[]
            }]
        ),
    ],
);
