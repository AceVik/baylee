//! Light of Judgment — {4}{R} — Instant
//! Oracle: Light of Judgment deals 6 damage to target creature. Destroy up to one Equipment attached to that creature.
//! Set: FIN #144 — Final Fantasy | Scryfall ID: 98bb716d-ca66-445f-9cb3-0fc656c8ebff | Oracle ID: 932177b8-70f8-4908-a48f-fe03204daddc
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::LIGHT_OF_JUDGMENT,
    oracle_id = "932177b8-70f8-4908-a48f-fe03204daddc",
    scryfall_id = "98bb716d-ca66-445f-9cb3-0fc656c8ebff",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Light of Judgment",
        mana_cost = mana!("{4}{R}"),
        types = TypeSet::INSTANT
    )],
    abilities = &[spell!(
        &[
            Effect::DealDamage {
                amount: Amount::Fixed(6),
                target: TargetSpec::Object(&Filter::CREATURE)
            },
            Effect::ChooseCardEx {
                chooser: PlayerRel::You,
                zone: ChooseZone::Battlefield,
                filter: &Filter::And(&[
                    Filter::HasSubtype(subtypes::artifact::EQUIPMENT),
                    Filter::AttachedTo(&Filter::Reference)
                ]),
                min: 0,
                max: Amount::Fixed(1),
                reveal_chosen: false,
                movement: ChooseMove::None,
                not_chosen_movement: ChooseMove::None,
                then: &[Effect::destroy(TargetSpec::EventObject)],
                for_unchosen: &[]
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    )],
);
