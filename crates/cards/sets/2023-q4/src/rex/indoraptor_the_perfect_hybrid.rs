//! Indoraptor, the Perfect Hybrid — {1}{B/G}{R} — Legendary Creature — Dinosaur Mutant
//! Oracle: Bloodthirst X (This creature enters with X +1/+1 counters on it, where X is the damage dealt to your opponents this turn.)
//! Oracle: Menace
//! Oracle: Enrage — Whenever Indoraptor is dealt damage, choose an opponent at random. Indoraptor deals damage equal to its power to that player unless they sacrifice a nontoken creature of their choice.
//! Set: REX #15 — Jurassic World Collection | Scryfall ID: 3826e2af-c134-4dc1-98b5-574b1bda9a98 | Oracle ID: 0dd4bc7b-2ddf-4ca4-912c-59685c41c3b5
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::INDORAPTOR_THE_PERFECT_HYBRID,
    oracle_id = "0dd4bc7b-2ddf-4ca4-912c-59685c41c3b5",
    scryfall_id = "3826e2af-c134-4dc1-98b5-574b1bda9a98",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Red, Color::Green]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::BLOODTHIRST.union(KeywordSet::MENACE),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Indoraptor, the Perfect Hybrid",
        mana_cost = mana!("{1}{B/G}{R}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::DINOSAUR, subtypes::creature::MUTANT],
        power = Some(3),
        toughness = Some(1),
        enter_modifiers = &[EnterModifier::Bloodthirst(
            Amount::DamageDealtToOpponentsThisTurn
        )],
    ),],
    abilities = &[triggered!(
        Trigger::DealtDamage(&Filter::This),
        &[Effect::ChoosePlayerEx {
            chooser: PlayerRel::You,
            filter: PlayerFilter::Among(PlayerRel::EachOpponent),
            random: true,
            remember: false,
            if_none: &[],
            then: &[Effect::PlayerMaySacrificeNOr {
                player: PlayerRel::Chosen,
                filter: &Filter::NONTOKEN_CREATURE,
                count: 1,
                effect: &Effect::DealDamage {
                    amount: Amount::SourcePower,
                    target: TargetSpec::Player(PlayerRel::Chosen)
                }
            }]
        }]
    ),],
);
