//! Mistbind Clique — {3}{U} — Creature — Faerie Wizard
//! Oracle: Flash
//! Oracle: Flying
//! Oracle: Champion a Faerie (When this enters, sacrifice it unless you exile another Faerie you control. When this leaves the battlefield, that card returns to the battlefield.)
//! Oracle: When a Faerie is championed with this creature, tap all lands target player controls.
//! Set: LRW #75 — Lorwyn | Scryfall ID: cfc421e2-0dd4-4bdf-b5f5-a60c4b0df63b | Oracle ID: d1946f91-0653-4647-b3de-95d78b9597c4
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static FAERIES: Filter = Filter::HasSubtype(subtypes::creature::FAERIE);

card!(
    index = index::MISTBIND_CLIQUE,
    oracle_id = "d1946f91-0653-4647-b3de-95d78b9597c4",
    scryfall_id = "cfc421e2-0dd4-4bdf-b5f5-a60c4b0df63b",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    keywords = KeywordSet::FLASH.union(KeywordSet::FLYING),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Mistbind Clique",
        mana_cost = mana!("{3}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::FAERIE, subtypes::creature::WIZARD],
        power = Some(4),
        toughness = Some(4),
    ),],
    abilities = &[
        AbilityDef::champion(&FAERIES),
        triggered!(
            Trigger::Performs {
                action: KeywordAction::Champion,
                who: PlayerRel::You,
                filter: &Filter::This
            },
            &[Effect::TapAllOf {
                who: PlayerRel::Chosen,
                filter: &Filter::LAND
            }],
            targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
        ),
    ],
);
