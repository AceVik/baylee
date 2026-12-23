//! The Creation of Avacyn — {1}{B}{B} — Enchantment — Saga
//! Oracle: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! Oracle: I — Search your library for a card, exile it face down, then shuffle.
//! Oracle: II — Turn the exiled card face up. If it's a creature card, you lose life equal to its mana value.
//! Oracle: III — You may put the exiled card onto the battlefield if it's a creature card. If you don't put it onto the battlefield, put it into its owner's hand.
//! Set: MH3 #86 — Modern Horizons 3 | Scryfall ID: 27d701aa-df93-4f0e-b1e3-d081487eb456 | Oracle ID: 7f32344f-06d8-4862-bfeb-f90a3e1d7fc2
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::THE_CREATION_OF_AVACYN,
    oracle_id = "7f32344f-06d8-4862-bfeb-f90a3e1d7fc2",
    scryfall_id = "27d701aa-df93-4f0e-b1e3-d081487eb456",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "The Creation of Avacyn",
        mana_cost = mana!("{1}{B}{B}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::SAGA],
    ),],
    abilities = &[
        chapter!(
            1,
            &[Effect::SearchLibrary {
                filter: &Filter::Any,
                finds: &[Find::EXILE_FACE_DOWN],
                optional: false
            }]
        ),
        chapter!(
            2,
            &[
                Effect::SetState {
                    subject: StateSubject::LinkedExile,
                    transition: StateTransition::TurnFaceUp,
                    if_cant: &[]
                },
                Effect::LoseLife {
                    amount: Amount::TotalManaValueInZone {
                        zone: ZoneSel::LinkedExile,
                        filter: &Filter::CREATURE
                    },
                    target: PlayerRel::You
                }
            ]
        ),
        chapter!(
            3,
            &[
                Effect::ChooseCardEx {
                    chooser: PlayerRel::You,
                    zone: ChooseZone::LinkedExile,
                    filter: &Filter::CREATURE,
                    min: 0,
                    max: Amount::Fixed(1),
                    reveal_chosen: false,
                    movement: ChooseMove::Battlefield { tapped: false },
                    not_chosen_movement: ChooseMove::None,
                    then: &[],
                    for_unchosen: &[]
                },
                Effect::ReturnLinkedExile { to: ZoneRef::Hand }
            ]
        ),
    ],
);
