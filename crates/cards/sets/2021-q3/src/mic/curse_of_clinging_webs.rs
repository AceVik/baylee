//! Curse of Clinging Webs — {2}{G} — Enchantment — Aura Curse
//! Oracle: Enchant player
//! Oracle: Whenever a nontoken creature enchanted player controls dies, exile it and you create a 1/2 green Spider creature token with reach.
//! Set: MIC #25 — Midnight Hunt Commander | Scryfall ID: 5e2d349e-fe5f-4627-84b7-2f01982603d2 | Oracle ID: d063f1d4-eb6b-40fa-97b7-f15ea53397fb
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static THEIR_NONTOKEN_CREATURE: Filter = Filter::And(&[
    Filter::NONTOKEN_CREATURE,
    Filter::ControlledByEnchantedPlayer,
]);

card!(
    index = index::CURSE_OF_CLINGING_WEBS,
    oracle_id = "d063f1d4-eb6b-40fa-97b7-f15ea53397fb",
    scryfall_id = "5e2d349e-fe5f-4627-84b7-2f01982603d2",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Curse of Clinging Webs",
        mana_cost = mana!("{2}{G}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::AURA, subtypes::enchantment::CURSE],
    ),],
    abilities = &[
        spell!(
            &[Effect::AttachSelf {
                target: TargetSpec::AnyPlayer
            }],
            targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
        ),
        triggered!(
            Trigger::Dies(&THEIR_NONTOKEN_CREATURE),
            &[
                Effect::exile_linked(TargetSpec::EventObject),
                Effect::CreateToken {
                    token: &generated_tokens::SPIDER_1_2_GREEN_REACH
                },
            ]
        ),
    ],
);
