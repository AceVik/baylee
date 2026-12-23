//! Find // Finality — {B/G}{B/G} — Sorcery // Sorcery
//! Oracle: Return up to two target creature cards from your graveyard to your hand.
//! Oracle: You may put two +1/+1 counters on a creature you control. Then all creatures get -4/-4 until end of turn.
//! Set: RVR #245 — Ravnica Remastered | Scryfall ID: 1a359c9d-c7d8-4d57-bf32-f49eac65b8de | Oracle ID: 212af747-2ac1-4d33-9456-8b3cc8988f5d
//! Face: Find — {B/G}{B/G} — Sorcery
//! Face: Finality — {4}{B}{G} — Sorcery
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::FIND,
    oracle_id = "212af747-2ac1-4d33-9456-8b3cc8988f5d",
    scryfall_id = "1a359c9d-c7d8-4d57-bf32-f49eac65b8de",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[
        face!(
            name = "Find",
            mana_cost = mana!("{B/G}{B/G}"),
            types = TypeSet::SORCERY,
            abilities = &[spell!(
                &[Effect::GraveyardToHand {
                    target: TargetSpec::CardInGraveyard(&Filter::CREATURE, PlayerRel::You)
                }],
                targets = Some(TargetReq::up_to(
                    TargetSpec::CardInGraveyard(&Filter::CREATURE, PlayerRel::You),
                    2
                ))
            )]
        ),
        face!(
            name = "Finality",
            mana_cost = mana!("{4}{B}{G}"),
            types = TypeSet::SORCERY,
            abilities = &[spell!(&[
                Effect::ChooseCardEx {
                    chooser: PlayerRel::You,
                    zone: ChooseZone::Battlefield,
                    filter: &Filter::YOUR_CREATURE,
                    min: 0,
                    max: Amount::Fixed(1),
                    reveal_chosen: false,
                    movement: ChooseMove::None,
                    not_chosen_movement: ChooseMove::None,
                    then: &[Effect::AddCounterFilter {
                        filter: &Filter::Reference,
                        kind: CounterKind::P1P1,
                        amount: Amount::Fixed(2)
                    }],
                    for_unchosen: &[]
                },
                Effect::PumpFilter {
                    filter: &Filter::CREATURE,
                    controlled_by: None,
                    power: Amount::NegXFixed(4),
                    toughness: Amount::NegXFixed(4),
                    keywords: KeywordSet::EMPTY,
                    duration: Duration::UntilEndOfTurn
                }
            ])]
        )
    ],
);
