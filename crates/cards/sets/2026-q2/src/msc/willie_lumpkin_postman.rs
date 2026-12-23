//! Willie Lumpkin, Postman — {W}{U} — Legendary Creature — Human Citizen
//! Oracle: Willie Lumpkin can't be blocked.
//! Oracle: Whenever Willie Lumpkin deals combat damage to an opponent, you draw a card and that player may draw a card. If they do, that player can't attack you or permanents you control during their next turn.
//! Set: MSC #101 — Marvel Super Heroes Commander | Scryfall ID: 2021033b-ccad-4cb0-9528-357a3c726008 | Oracle ID: b08633e9-7b8f-4f69-a3b7-8d982b17574c
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::WILLIE_LUMPKIN_POSTMAN,
    oracle_id = "b08633e9-7b8f-4f69-a3b7-8d982b17574c",
    scryfall_id = "2021033b-ccad-4cb0-9528-357a3c726008",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Blue]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Willie Lumpkin, Postman",
        mana_cost = mana!("{W}{U}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::CITIZEN],
        power = Some(1),
        toughness = Some(3)
    )],
    abilities = &[
        static_ability!(Filter::This, Modifier::AddKeyword(KeywordSet::UNBLOCKABLE)),
        triggered!(
            Trigger::DealsCombatDamageToOpponent(&Filter::This),
            &[
                Effect::draw(1),
                Effect::CaptureAffected {
                    first: &[Effect::AskPlayers {
                        players: PlayerRel::DamagedPlayer,
                        needs: AskNeeds::Draw(1)
                    }],
                    then: &[
                        Effect::DrawCardsFor {
                            amount: Amount::Fixed(1),
                            who: PlayerRel::RememberedPlayer
                        },
                        Effect::CantAttackPlayer {
                            who: PlayerRel::RememberedPlayer,
                            player: PlayerRel::You,
                            permanents: true,
                            duration: Duration::UntilEndOfYourNextTurn
                        }
                    ]
                }
            ]
        )
    ],
);
