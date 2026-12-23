//! Worldsoul's Rage — {X}{R}{G} — Sorcery
//! Oracle: Worldsoul's Rage deals X damage to any target. Put up to X land cards from your hand and/or graveyard onto the battlefield tapped.
//! Set: EOC #130 — Edge of Eternities Commander | Scryfall ID: 1a54246e-1e22-4660-b2c8-fdfa2110b4fe | Oracle ID: 3b6ef144-bb98-4686-9718-204f1c3cf020
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::WORLDSOUL_S_RAGE,
    oracle_id = "3b6ef144-bb98-4686-9718-204f1c3cf020",
    scryfall_id = "1a54246e-1e22-4660-b2c8-fdfa2110b4fe",
    color_identity = ColorSet::from_slice(&[Color::Red, Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Worldsoul's Rage",
        mana_cost = mana!("{X}{R}{G}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[
            Effect::DealDamage {
                amount: Amount::X,
                target: TargetSpec::AnyTarget
            },
            Effect::ChooseCardEx {
                chooser: PlayerRel::You,
                zone: ChooseZone::AnyOf(&[
                    ChooseZone::Hand(PlayerRel::You),
                    ChooseZone::Graveyard(PlayerRel::You)
                ]),
                filter: &Filter::LAND,
                min: 0,
                max: Amount::X,
                reveal_chosen: false,
                movement: ChooseMove::Battlefield { tapped: true },
                not_chosen_movement: ChooseMove::None,
                then: &[],
                for_unchosen: &[]
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::AnyTarget))
    ),],
);
