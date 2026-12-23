//! Spark of Creativity — {R} — Sorcery
//! Oracle: Choose target creature. Exile the top card of your library. You may have Spark of Creativity deal damage to that creature equal to the exiled card's mana value. If you don't, you may play that card until end of turn.
//! Set: KLD #131 — Kaladesh | Scryfall ID: 718bf224-5e1b-439c-a998-ceec5c0a8903 | Oracle ID: 22504fd0-0353-4ef0-baf4-4b7be28d1a66
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::SPARK_OF_CREATIVITY,
    oracle_id = "22504fd0-0353-4ef0-baf4-4b7be28d1a66",
    scryfall_id = "718bf224-5e1b-439c-a998-ceec5c0a8903",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Spark of Creativity",
        mana_cost = mana!("{R}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[
        // The question is asked once the card lies in exile for everybody to see.
        spell!(
            &[Effect::CaptureAffected {
                first: &[
                    Effect::ExileTop {
                        who: PlayerRel::You,
                        count: Amount::Fixed(1)
                    },
                    Effect::AskPlayers {
                        players: PlayerRel::You,
                        hand: 0
                    }
                ],
                then: &[Effect::IfCondition {
                    condition: Condition::YouAreRememberedPlayer,
                    then: &[Effect::DealDamage {
                        amount: Amount::RememberedManaValue,
                        target: TargetSpec::Object(&Filter::CREATURE)
                    }],
                    otherwise: &[Effect::GrantRememberedExilePermission {
                        filter: &Filter::Any,
                        permission: ExilePermission::play(PlayWindow::ThisTurn)
                    }]
                }]
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
        ),
    ],
);
