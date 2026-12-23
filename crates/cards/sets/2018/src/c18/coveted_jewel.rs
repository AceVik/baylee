//! Coveted Jewel — {6} — Artifact
//! Oracle: When this artifact enters, draw three cards.
//! Oracle: {T}: Add three mana of any one color.
//! Oracle: Whenever one or more creatures an opponent controls attack you and aren't blocked, that player draws three cards and gains control of this artifact. Untap it.
//! Set: MSC #196 — Marvel Super Heroes Commander | Scryfall ID: 06a7ad3b-87d4-47f0-9450-facac00dfe97 | Oracle ID: 98492d7d-3b9e-4ae1-ac45-1b508d6d2670
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::COVETED_JEWEL,
    oracle_id = "98492d7d-3b9e-4ae1-ac45-1b508d6d2670",
    scryfall_id = "06a7ad3b-87d4-47f0-9450-facac00dfe97",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Coveted Jewel",
        mana_cost = mana!("{6}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::DrawCards {
                amount: Amount::Fixed(3)
            }]
        ),
        mana_ability!(&[Effect::mana_choice_dynamic(
            ALL_MANA_COLORS,
            Amount::Fixed(3)
        )]),
        triggered!(
            Trigger::AtOnce {
                what: AtOnce::AttackUnblocked(AttackedTargetKind::You),
                filter: &Filter::OPPONENT_CREATURE
            },
            &[
                Effect::DrawCardsFor {
                    amount: Amount::Fixed(3),
                    who: PlayerRel::EventPlayer
                },
                Effect::GainControlEx {
                    target: TargetSpec::ThisObject,
                    to: PlayerRel::EventPlayer,
                    duration: Duration::Indefinitely,
                    untap: false,
                    haste_until_eot: false
                },
                Effect::UntapSelf,
            ]
        ),
    ],
);
