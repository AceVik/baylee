//! Silent-Blade Oni — {3}{U}{U}{B}{B} — Creature — Demon Ninja
//! Oracle: Ninjutsu {4}{U}{B} ({4}{U}{B}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)
//! Oracle: Whenever this creature deals combat damage to a player, look at that player's hand. You may cast a spell from among those cards without paying its mana cost.
//! Set: OTC #241 — Outlaws of Thunder Junction Commander | Scryfall ID: 7ae71886-9e93-4d1c-b8f7-da7aafa83cf9 | Oracle ID: 4f515250-0f1f-4fb7-aa75-b703b81ccd4a
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::SILENT_BLADE_ONI,
    oracle_id = "4f515250-0f1f-4fb7-aa75-b703b81ccd4a",
    scryfall_id = "7ae71886-9e93-4d1c-b8f7-da7aafa83cf9",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Silent-Blade Oni",
        mana_cost = mana!("{3}{U}{U}{B}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::DEMON, subtypes::creature::NINJA],
        power = Some(6),
        toughness = Some(5),
    ),],
    abilities = &[
        activated!(
            cost!("{4}{U}{B}", ReturnUnblockedAttacker),
            &[Effect::PutNinjutsuOntoBattlefield],
            zone = ActivationZone::Hand,
            condition = Some(Condition::InCombatAfterBlockers)
        ),
        triggered!(
            Trigger::DealsCombatDamageToPlayer(&Filter::This),
            &[
                Effect::LookAtRandomFromHand {
                    who: PlayerRel::DamagedPlayer,
                    count: Amount::Fixed(255)
                },
                Effect::Play {
                    source: PlaySource::Zone {
                        zone: ZoneRef::Hand,
                        owner: PlayerRel::DamagedPlayer
                    },
                    filter: &Filter::NONLAND,
                    controller: PlayerRel::You,
                    count: PlayCount::One,
                    cost: PlayCostMode::WithoutPayingManaCost,
                    cast_only: true,
                    copy: false,
                    exile_instead_of_graveyard: false,
                    optional: true
                }
            ]
        ),
    ],
);
