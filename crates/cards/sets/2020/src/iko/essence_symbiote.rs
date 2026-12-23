//! Essence Symbiote — {1}{G} — Creature — Beast
//! Oracle: Whenever a creature you control mutates, put a +1/+1 counter on that creature and you gain 2 life.
//! Set: IKO #149 — Ikoria: Lair of Behemoths | Scryfall ID: 8d09ddf0-91f0-4e76-809f-c39ca7418ed5 | Oracle ID: 9875cb1b-d67e-4ac4-8c16-164f28d4e4d4
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::ESSENCE_SYMBIOTE,
    oracle_id = "9875cb1b-d67e-4ac4-8c16-164f28d4e4d4",
    scryfall_id = "8d09ddf0-91f0-4e76-809f-c39ca7418ed5",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Essence Symbiote",
        mana_cost = mana!("{1}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::BEAST],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[triggered!(
        Trigger::Performs {
            action: KeywordAction::Mutate,
            who: PlayerRel::You,
            filter: &Filter::CREATURE
        },
        &[
            Effect::AddCounterFilter {
                filter: &Filter::Reference,
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(1)
            },
            Effect::gain_life(2),
        ]
    )],
);
