//! Cry of the Carnarium — {1}{B}{B} — Sorcery
//! Oracle: All creatures get -2/-2 until end of turn. Exile all creature cards in all graveyards that were put there from the battlefield this turn. If a creature would die this turn, exile it instead.
//! Set: RNA #70 — Ravnica Allegiance | Scryfall ID: 715a14a3-046e-45ca-b943-dd630e5202b7 | Oracle ID: 1b9a5170-39c0-4cbf-a041-f3c15f1359ae
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static DIED_THIS_TURN: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::EnteredCurrentZoneThisTurn(Some(ZoneRef::Battlefield)),
]);

card!(
    index = index::CRY_OF_THE_CARNARIUM,
    oracle_id = "1b9a5170-39c0-4cbf-a041-f3c15f1359ae",
    scryfall_id = "715a14a3-046e-45ca-b943-dd630e5202b7",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Cry of the Carnarium",
        mana_cost = mana!("{1}{B}{B}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(&[
        Effect::PumpFilter {
            filter: &Filter::CREATURE,
            controlled_by: None,
            power: Amount::NegXFixed(2),
            toughness: Amount::NegXFixed(2),
            keywords: KeywordSet::EMPTY,
            duration: Duration::UntilEndOfTurn
        },
        // "Exile all": of every graveyard none is kept, and nobody is asked.
        Effect::ChooseCardEx {
            chooser: PlayerRel::You,
            zone: ChooseZone::Graveyard(PlayerRel::EachPlayer),
            filter: &DIED_THIS_TURN,
            min: 0,
            max: Amount::Fixed(0),
            reveal_chosen: false,
            movement: ChooseMove::None,
            not_chosen_movement: ChooseMove::Exile,
            then: &[],
            for_unchosen: &[]
        },
        Effect::AddGlobalTempModifier {
            filter: &Filter::Any,
            modifier: Modifier::ExileMatchingInsteadOfGraveyard {
                filter: &Filter::CREATURE,
                origin: Some(ZoneRef::Battlefield),
                controller_lki: None,
                rider: None
            },
            duration: Duration::UntilEndOfTurn
        }
    ]),],
);
