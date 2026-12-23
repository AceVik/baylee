//! Collective Voyage — {G} — Sorcery
//! Oracle: Join forces — Starting with you, each player may pay any amount of mana. Each player searches their library for up to X basic land cards, where X is the total amount of mana paid this way, puts them onto the battlefield tapped, then shuffles.
//! Set: C16 #145 — Commander 2016 | Scryfall ID: 3f2d44f0-c71e-4061-bb7c-1f91fbce8f51 | Oracle ID: 00f82f84-81a5-45e5-9c35-9d627a180950
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::COLLECTIVE_VOYAGE,
    oracle_id = "00f82f84-81a5-45e5-9c35-9d627a180950",
    scryfall_id = "3f2d44f0-c71e-4061-bb7c-1f91fbce8f51",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Collective Voyage",
        mana_cost = mana!("{G}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(&[
        Effect::RepeatEach {
            domain: RepeatDomain::EachPlayerStartingWithYou,
            effects: &[Effect::ChooseNumberEx {
                chooser: PlayerRel::EventPlayer,
                min: Amount::Fixed(0),
                max: Amount::Fixed(u32::MAX),
                prompt: NumberChoiceKind::ManaPayment,
                pay_cost: Some(VariablePayKind::GenericMana),
                then: &[Effect::AccumulateChosenNumber]
            }]
        },
        Effect::PlayersSearch {
            players: PlayerRel::EachPlayer,
            filter: &Filter::BASIC_LAND,
            count: Amount::ResolutionAccumulatedNumber,
            find: &Find::BATTLEFIELD_TAPPED,
            shuffle: SearchShuffle::Named
        }
    ]),],
);
