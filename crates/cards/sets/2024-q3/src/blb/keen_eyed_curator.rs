//! Keen-Eyed Curator — {G}{G} — Creature — Raccoon Scout
//! Oracle: As long as there are four or more card types among cards exiled with this creature, it gets +4/+4 and has trample.
//! Oracle: {1}: Exile target card from a graveyard.
//! Set: BLB #181 — Bloomburrow | Scryfall ID: 8cf33d80-0704-4dc4-8e8d-1dcbcbc35add | Oracle ID: 46ce3698-e4e6-44e9-8b99-2b12a703e91e
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

const FOUR_TYPES_EXILED: Condition = Condition::AmountAtLeast(
    Amount::DistinctCardTypesInZone {
        zone: ZoneSel::LinkedExile,
        filter: &Filter::Any,
    },
    4,
);

card!(
    index = index::KEEN_EYED_CURATOR,
    oracle_id = "46ce3698-e4e6-44e9-8b99-2b12a703e91e",
    scryfall_id = "8cf33d80-0704-4dc4-8e8d-1dcbcbc35add",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Keen-Eyed Curator",
        mana_cost = mana!("{G}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::RACCOON, subtypes::creature::SCOUT],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[
        static_ability!(
            Filter::This,
            Modifier::ModifyPT(4, 4),
            condition = Some(FOUR_TYPES_EXILED)
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::TRAMPLE),
            condition = Some(FOUR_TYPES_EXILED)
        ),
        activated!(
            cost!("{1}"),
            &[Effect::exile_linked(TargetSpec::CardInGraveyard(
                &Filter::Any,
                PlayerRel::EachPlayer
            ))],
            target = Some(TargetSpec::CardInGraveyard(
                &Filter::Any,
                PlayerRel::EachPlayer
            ))
        ),
    ],
);
