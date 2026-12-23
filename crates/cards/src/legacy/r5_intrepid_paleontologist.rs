//! Intrepid Paleontologist as rules revision 5 holds it: it takes in objects
//! with the type that are no creatures, or creatures of a teammate. Fixed in
//! revision 6 (`COMPAT(rules_revision 6)`). A verbatim copy of the definition
//! from before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::INTREPID_PALEONTOLOGIST,
    oracle_id = "d6026309-aae9-43e7-938b-69db7af7139c",
    scryfall_id = "871a164a-0fe6-480e-a1be-cbffce884bd3",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Intrepid Paleontologist",
        mana_cost = mana!("{1}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::DRUID],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[
        mana_ability!(&[Effect::mana_of_any_color()]),
        activated!(
            cost!("{2}"),
            &[Effect::exile_linked(TargetSpec::CardInGraveyard(
                &Filter::Any,
                PlayerRel::EachPlayer
            ))],
            target = Some(TargetSpec::CardInGraveyard(
                &Filter::Any,
                PlayerRel::EachPlayer
            ))
        ),
        static_ability!(
            Filter::And(&[
                Filter::HasSubtype(subtypes::creature::DINOSAUR),
                Filter::OwnedByYou
            ]),
            Modifier::ZonePlayGrant(ZonePlayGrant {
                who: PlayerRel::You,
                zones: AltCastZones::LinkedExile,
                grant_zone_permission: true,
                allow_lands: false,
                with_flash: false,
                max_mana_value: None,
                once_per_turn: false,
                price: AltCastPrice::Normal,
                mana_spending: ZonePlayManaSpending::Exact,
                rider: ZonePlayCastRider::EntryFinality,
                your_turn_only: false,
                as_sorcery_only: false,
                mana_cost_must_contain: None
            })
        ),
    ],
);
