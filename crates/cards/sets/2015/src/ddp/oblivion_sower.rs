//! Oblivion Sower — {6} — Creature — Eldrazi
//! Oracle: When you cast this spell, target opponent exiles the top four cards of their library, then you may put any number of land cards that player owns from exile onto the battlefield under your control.
//! Set: OTC #77 — Outlaws of Thunder Junction Commander | Scryfall ID: 82bc94b5-8c22-4120-87ba-6125c62b271b | Oracle ID: d39b9f64-dc9b-413f-8d05-e21ef46d6756
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::OBLIVION_SOWER,
    oracle_id = "d39b9f64-dc9b-413f-8d05-e21ef46d6756",
    scryfall_id = "82bc94b5-8c22-4120-87ba-6125c62b271b",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Oblivion Sower",
        mana_cost = mana!("{6}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ELDRAZI],
        power = Some(5),
        toughness = Some(8),
    ),],
    abilities = &[triggered!(
        Trigger::SpellCast(&Filter::This),
        &[
            Effect::ExileTop {
                who: PlayerRel::Chosen,
                count: Amount::Fixed(4)
            },
            // From all that player owns in exile, not from the four alone.
            Effect::ChooseCardEx {
                chooser: PlayerRel::You,
                zone: ChooseZone::Exile(PlayerRel::Chosen),
                filter: &Filter::LAND,
                min: 0,
                max: Amount::Fixed(255),
                reveal_chosen: false,
                movement: ChooseMove::Battlefield { tapped: false },
                not_chosen_movement: ChooseMove::None,
                then: &[],
                for_unchosen: &[]
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::AnyOpponent))
    ),],
);
