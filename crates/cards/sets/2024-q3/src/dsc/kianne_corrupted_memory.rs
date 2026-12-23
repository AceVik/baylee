//! Kianne, Corrupted Memory — {2}{G}{U} — Legendary Creature — Illusion
//! Oracle: As long as Kianne's power is even, you may cast noncreature spells as though they had flash.
//! Oracle: As long as Kianne's power is odd, you may cast creature spells as though they had flash.
//! Oracle: Whenever you draw a card, put a +1/+1 counter on Kianne.
//! Set: DSC #2 — Duskmourn: House of Horror Commander | Scryfall ID: d970c966-9a89-4c4c-ac73-8cf8fffe7721 | Oracle ID: 7fc9e800-da66-4dda-a56d-79daec9e943e
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

const EVEN: Condition = Condition::SourceMatches(&Filter::Is(Trait::PowerParity { odd: false }));
const ODD: Condition = Condition::SourceMatches(&Filter::Is(Trait::PowerParity { odd: true }));

card!(
    index = index::KIANNE_CORRUPTED_MEMORY,
    oracle_id = "7fc9e800-da66-4dda-a56d-79daec9e943e",
    scryfall_id = "d970c966-9a89-4c4c-ac73-8cf8fffe7721",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::Green]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Kianne, Corrupted Memory",
        mana_cost = mana!("{2}{G}{U}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::ILLUSION],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[
        static_ability!(
            Filter::Any,
            Modifier::GrantFlash {
                who: PlayerRel::You,
                filter: &Filter::NONCREATURE
            },
            condition = Some(EVEN)
        ),
        static_ability!(
            Filter::Any,
            Modifier::GrantFlash {
                who: PlayerRel::You,
                filter: &Filter::CREATURE
            },
            condition = Some(ODD)
        ),
        triggered!(
            Trigger::Draws(PlayerRel::You),
            &[Effect::AddCounter {
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(1)
            }]
        ),
    ],
);
