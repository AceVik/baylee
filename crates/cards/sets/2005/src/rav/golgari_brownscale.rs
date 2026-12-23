//! Golgari Brownscale — {1}{G}{G} — Creature — Lizard
//! Oracle: When this card is put into your hand from your graveyard, you gain 2 life.
//! Oracle: Dredge 2 (If you would draw a card, you may mill two cards instead. If you do, return this card from your graveyard to your hand.)
//! Set: UMA #166 — Ultimate Masters | Scryfall ID: e41f3323-f702-46a6-92db-33ec0afd75d2 | Oracle ID: 34242c44-a987-412c-9652-5242b9b5200c
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::GOLGARI_BROWNSCALE,
    oracle_id = "34242c44-a987-412c-9652-5242b9b5200c",
    scryfall_id = "e41f3323-f702-46a6-92db-33ec0afd75d2",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Golgari Brownscale",
        mana_cost = mana!("{1}{G}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::LIZARD],
        power = Some(2),
        toughness = Some(3),
    ),],
    abilities = &[
        triggered!(
            Trigger::ChangesZoneAll {
                origin: Some(ZoneRef::Graveyard),
                destination: Some(ZoneRef::Hand),
                filter: &Filter::This,
                exclude_self: false
            },
            &[Effect::GainLife {
                amount: Amount::Fixed(2)
            }],
            zone = TriggerZone::Graveyard
        ),
        AbilityDef::Replacement(ReplacementRule::Dredge(2)),
    ],
);
