//! Rambling Possum — {2}{G} — Creature — Possum Mount
//! Oracle: Whenever this creature attacks while saddled, it gets +1/+2 until end of turn. Then you may return any number of creatures that saddled it this turn to their owner's hand.
//! Oracle: Saddle 1 (Tap any number of other creatures you control with total power 1 or more: This Mount becomes saddled until end of turn. Saddle only as a sorcery.)
//! Set: OTJ #176 — Outlaws of Thunder Junction | Scryfall ID: 19d1e75f-0fee-4e07-9420-df771b696e85 | Oracle ID: 4b100e6f-6c19-49d2-b9c4-613d63d42151
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static SADDLED: Filter = Filter::And(&[Filter::This, Filter::Saddled]);
static ITS_RIDERS: Filter = Filter::And(&[Filter::CREATURE, Filter::TappedToPayForSourceThisTurn]);

card!(
    index = index::RAMBLING_POSSUM,
    oracle_id = "4b100e6f-6c19-49d2-b9c4-613d63d42151",
    scryfall_id = "19d1e75f-0fee-4e07-9420-df771b696e85",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Rambling Possum",
        mana_cost = mana!("{2}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::POSSUM, subtypes::creature::MOUNT],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[
        saddle!(1),
        triggered!(
            Trigger::Attacks(&SADDLED),
            &[
                Effect::PumpFilter {
                    filter: &Filter::This,
                    controlled_by: None,
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(2),
                    keywords: KeywordSet::EMPTY,
                    duration: Duration::UntilEndOfTurn
                },
                Effect::ChooseCardEx {
                    chooser: PlayerRel::You,
                    zone: ChooseZone::Battlefield,
                    filter: &ITS_RIDERS,
                    min: 0,
                    max: Amount::Fixed(255),
                    reveal_chosen: false,
                    movement: ChooseMove::Hand,
                    not_chosen_movement: ChooseMove::None,
                    then: &[],
                    for_unchosen: &[]
                }
            ]
        ),
    ],
);
