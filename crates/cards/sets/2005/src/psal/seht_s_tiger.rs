//! Seht's Tiger — {2}{W}{W} — Creature — Cat
//! Oracle: Flash (You may cast this spell any time you could cast an instant.)
//! Oracle: When this creature enters, you gain protection from the color of your choice until end of turn. (You can't be targeted, dealt damage, or enchanted by anything of the chosen color.)
//! Set: C17 #72 — Commander 2017 | Scryfall ID: 5970a4c8-0e1f-42cc-bd8e-7ba3946c6e41 | Oracle ID: 7d71a78d-fda8-424d-b343-b901a0df3acf
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::SEHT_S_TIGER,
    oracle_id = "7d71a78d-fda8-424d-b343-b901a0df3acf",
    scryfall_id = "5970a4c8-0e1f-42cc-bd8e-7ba3946c6e41",
    color_identity = ColorSet::from_slice(&[Color::White]),
    keywords = KeywordSet::FLASH,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Seht's Tiger",
        mana_cost = mana!("{2}{W}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::CAT],
        power = Some(3),
        toughness = Some(3)
    )],
    abilities = &[triggered!(
        Trigger::ETB,
        &[
            Effect::ChooseColor,
            Effect::continuous(
                &Filter::Any,
                Modifier::PlayerProtectionFrom {
                    who: PlayerRel::You,
                    from: &Filter::ChosenColor
                },
                Duration::UntilEndOfTurn
            )
        ]
    )],
);
