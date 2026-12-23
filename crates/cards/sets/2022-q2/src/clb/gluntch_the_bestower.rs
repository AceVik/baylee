//! Gluntch, the Bestower — {1}{G}{W} — Legendary Creature — Jellyfish
//! Oracle: Flying
//! Oracle: At the beginning of your end step, choose a player. They put two +1/+1 counters on a creature they control. Choose a second player to draw a card. Then choose a third player to create two Treasure tokens.
//! Set: CLB #275 — Commander Legends: Battle for Baldur's Gate | Scryfall ID: 3b3e889a-5865-4464-9923-bffa25c50cd2 | Oracle ID: 0222dc7c-459b-4909-a037-72b2eb248599
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

/// "Choose a [first, second, third] player to …", each one a different player.
const fn choose_player(gift: &'static [Effect]) -> Effect {
    Effect::ChoosePlayerEx {
        chooser: PlayerRel::You,
        filter: PlayerFilter::NotYetRemembered(PlayerRel::EachPlayer),
        random: false,
        remember: true,
        if_none: &[],
        then: gift,
    }
}

card!(
    index = index::GLUNTCH_THE_BESTOWER,
    oracle_id = "0222dc7c-459b-4909-a037-72b2eb248599",
    scryfall_id = "3b3e889a-5865-4464-9923-bffa25c50cd2",
    color_identity = ColorSet::from_slice(&[Color::Green, Color::White]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::FLYING,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Gluntch, the Bestower",
        mana_cost = mana!("{1}{G}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::JELLYFISH],
        power = Some(0),
        toughness = Some(5),
    ),],
    abilities = &[triggered!(
        Trigger::StepBegin {
            step: StepKind::End,
            whose: PlayerRel::You
        },
        &[
            choose_player(&[Effect::PutCountersOnChosenControlled {
                who: PlayerRel::Chosen,
                filter: &Filter::CREATURE,
                kind: CounterKind::P1P1,
                count: Amount::Fixed(2)
            }]),
            choose_player(&[Effect::DrawCardsFor {
                amount: Amount::Fixed(1),
                who: PlayerRel::Chosen
            }]),
            choose_player(&[Effect::CreateTokensFor {
                player: PlayerRel::Chosen,
                token: &generated_tokens::TREASURE,
                amount: Amount::Fixed(2)
            }])
        ]
    ),],
);
