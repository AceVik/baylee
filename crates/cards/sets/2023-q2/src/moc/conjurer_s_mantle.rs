//! Conjurer's Mantle — {1}{W} — Artifact — Equipment
//! Oracle: Equipped creature gets +1/+1 and has vigilance.
//! Oracle: Whenever equipped creature attacks, look at the top six cards of your library. You may reveal a card that shares a creature type with that creature from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
//! Oracle: Equip {1}
//! Set: MOC #12 — March of the Machine Commander | Scryfall ID: 51ddebe2-aad6-4097-ac02-fa6c99f30de7 | Oracle ID: 21b520c6-c94a-475a-a824-dd96394ea55b
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static KIN: Filter = Filter::Shares(Shared::CreatureType, SharedWith::Reference);

card!(
    index = index::CONJURER_S_MANTLE,
    oracle_id = "21b520c6-c94a-475a-a824-dd96394ea55b",
    scryfall_id = "51ddebe2-aad6-4097-ac02-fa6c99f30de7",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Conjurer's Mantle",
        mana_cost = mana!("{1}{W}"),
        types = TypeSet::ARTIFACT,
        subtypes = &[subtypes::artifact::EQUIPMENT],
    ),],
    abilities = &[
        equip!(cost!("{1}")),
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]),
            Modifier::ModifyPT(1, 1)
        ),
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]),
            Modifier::AddKeyword(KeywordSet::VIGILANCE)
        ),
        triggered!(
            Trigger::Attacks(&Filter::AttachedToBySource),
            &[Effect::LookAtTopFind {
                found: Find::HAND,
                count: 6,
                filter: &KIN,
                random: true
            }]
        ),
    ],
);
