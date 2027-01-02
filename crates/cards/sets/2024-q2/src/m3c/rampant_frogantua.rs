//! Rampant Frogantua — {2}{G} — Creature — Frog
//! Oracle: Trample
//! Oracle: This creature gets +10/+10 for each player who has lost the game.
//! Oracle: Whenever this creature deals combat damage to a player, you may mill that many cards. Put any number of land cards from among them onto the battlefield tapped.
//! Set: M3C #66 — Modern Horizons 3 Commander | Scryfall ID: 8549b26f-f1fb-42d2-b20d-987e6461d191 | Oracle ID: a08393b5-603b-41c4-aa03-2ae9c74884a7
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::RAMPANT_FROGANTUA,
    oracle_id = "a08393b5-603b-41c4-aa03-2ae9c74884a7",
    scryfall_id = "8549b26f-f1fb-42d2-b20d-987e6461d191",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    keywords = KeywordSet::TRAMPLE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Rampant Frogantua",
        mana_cost = mana!("{2}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::FROG],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[
        static_ability!(
            Filter::This,
            Modifier::ModifyPTByCount(PtCount::Of(&Amount::Times {
                base: &Amount::PlayersWhoHaveLost,
                factor: 10
            }))
        ),
        triggered!(
            Trigger::DealsCombatDamageToPlayer(&Filter::This),
            &[Effect::MayDo {
                effects: &[Effect::CaptureAffected {
                    first: &[Effect::Mill {
                        amount: Amount::EventAmount,
                        target: PlayerRel::You
                    }],
                    then: &[Effect::CaptureAffected {
                        first: &[Effect::ChooseCard {
                            chooser: PlayerRel::You,
                            zone: ChooseZone::Remembered,
                            filter: &Filter::LAND,
                            min: 0,
                            // As many as were milled, which a replacement may
                            // have made more than the damage.
                            max: Amount::RememberedCount,
                            movement: ChooseMove::None,
                            then: &[]
                        }],
                        then: &[Effect::MoveRemembered(ChooseMove::Battlefield {
                            tapped: true
                        })]
                    }]
                }]
            }]
        ),
    ],
);
