//! Verity Circle — {2}{U} — Enchantment
//! Oracle: Whenever a creature an opponent controls becomes tapped, if it isn't being declared as an attacker, you may draw a card.
//! Oracle: {4}{U}: Tap target creature without flying.
//! Set: VOC #116 — Crimson Vow Commander | Scryfall ID: 58b0d8be-f2e7-4bc9-a700-ed4c06785ecf | Oracle ID: 1b80b910-c0e6-42e3-929c-2b4c85c850fe
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static WITHOUT_FLYING: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::Not(&Filter::HasKeyword(KeywordSet::FLYING)),
]);

card!(
    index = index::VERITY_CIRCLE,
    oracle_id = "1b80b910-c0e6-42e3-929c-2b4c85c850fe",
    scryfall_id = "58b0d8be-f2e7-4bc9-a700-ed4c06785ecf",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Verity Circle",
        mana_cost = mana!("{2}{U}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[
        triggered!(
            Trigger::BecomesTappedNotAttacking(&Filter::OPPONENT_CREATURE),
            &[Effect::MayDo {
                effects: &[Effect::draw(1)]
            }]
        ),
        activated!(
            cost!("{4}{U}"),
            &[Effect::TapTarget],
            targets = Some(TargetReq::one(TargetSpec::Object(&WITHOUT_FLYING)))
        ),
    ],
);
