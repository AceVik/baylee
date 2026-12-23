//! Academy Loremaster — {U}{U} — Creature — Human Wizard
//! Oracle: At the beginning of each player's draw step, that player may draw an additional card. If they do, spells they cast this turn cost {2} more to cast.
//! Set: DMU #40 — Dominaria United | Scryfall ID: 9fca4c4f-a77b-483e-9da4-574ba2e3d179 | Oracle ID: 7d540860-ae94-4773-a526-aaffca3eb057
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::ACADEMY_LOREMASTER,
    oracle_id = "7d540860-ae94-4773-a526-aaffca3eb057",
    scryfall_id = "9fca4c4f-a77b-483e-9da4-574ba2e3d179",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Academy Loremaster",
        mana_cost = mana!("{U}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::WIZARD],
        power = Some(2),
        toughness = Some(3),
    ),],
    abilities = &[triggered!(
        Trigger::StepBegin {
            step: StepKind::Draw,
            whose: PlayerRel::EachPlayer
        },
        &[Effect::MayDoFor {
            player: PlayerRel::EventPlayer,
            effects: &[
                Effect::DrawCardsFor {
                    amount: Amount::Fixed(1),
                    who: PlayerRel::EventPlayer
                },
                Effect::continuous(
                    &Filter::ControlledByActivePlayer,
                    Modifier::SpellsCostMore(2),
                    Duration::UntilEndOfTurn
                )
            ]
        }]
    ),],
);
