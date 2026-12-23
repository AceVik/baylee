//! Rise // Fall — {U}{B} // {B}{R} — Sorcery // Sorcery
//! Oracle: Return target creature card from a graveyard and target creature on the battlefield to their owners' hands.
//! Oracle: Target player reveals two cards at random from their hand, then discards each nonland card revealed this way.
//! Set: DDH #73 — Duel Decks: Ajani vs. Nicol Bolas | Scryfall ID: 37257329-5946-44df-9f5a-50bd38b6a151 | Oracle ID: 814f06aa-b48e-4c7f-b4cd-595d89176d0e
//! Face: Rise — {U}{B} — Sorcery
//! Face: Fall — {B}{R} — Sorcery
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

const A_DEAD_CREATURE: TargetSpec =
    TargetSpec::CardInGraveyard(&Filter::CREATURE, PlayerRel::EachPlayer);

card!(
    index = index::RISE,
    oracle_id = "814f06aa-b48e-4c7f-b4cd-595d89176d0e",
    scryfall_id = "37257329-5946-44df-9f5a-50bd38b6a151",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::Black, Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[
        face!(
            name = "Rise",
            mana_cost = mana!("{U}{B}"),
            types = TypeSet::SORCERY,
            abilities = &[spell!(
                &[
                    Effect::GraveyardToHand {
                        target: A_DEAD_CREATURE
                    },
                    Effect::WithSecondTarget(&[Effect::bounce(TargetSpec::Object(
                        &Filter::CREATURE
                    ))])
                ],
                targets = Some(TargetReq::one(A_DEAD_CREATURE)),
                second_targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
            ),],
        ),
        face!(
            name = "Fall",
            mana_cost = mana!("{B}{R}"),
            types = TypeSet::SORCERY,
            abilities = &[spell!(
                &[Effect::CaptureAffected {
                    first: &[Effect::RevealRandomFromHand {
                        who: PlayerRel::Chosen,
                        count: Amount::Fixed(2)
                    }],
                    // Nobody chooses here: every nonland card revealed is discarded.
                    then: &[Effect::ChooseCardEx {
                        chooser: PlayerRel::You,
                        zone: ChooseZone::Remembered,
                        filter: &Filter::NONLAND,
                        min: 0,
                        max: Amount::Fixed(0),
                        reveal_chosen: false,
                        movement: ChooseMove::None,
                        not_chosen_movement: ChooseMove::None,
                        then: &[],
                        for_unchosen: &[Effect::DiscardDefined {
                            cards: DefinedObjects::Found
                        }]
                    }]
                }],
                targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
            ),],
        ),
    ],
);
