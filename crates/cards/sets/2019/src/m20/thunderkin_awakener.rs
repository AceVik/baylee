//! Thunderkin Awakener — {1}{R} — Creature — Elemental Shaman
//! Oracle: Haste
//! Oracle: Whenever this creature attacks, choose target Elemental creature card in your graveyard with toughness less than this creature's toughness. Return that card to the battlefield tapped and attacking. Sacrifice it at the beginning of the next end step.
//! Set: M20 #162 — Core Set 2020 | Scryfall ID: 289b649b-c93a-44ad-bdd6-866f8b2f1bc2 | Oracle ID: c0171343-9c0f-4001-8f4e-a5af9256c4d2
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static A_FRAILER_ELEMENTAL: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::ELEMENTAL),
    Filter::CREATURE,
    Filter::Not(&Filter::ToughnessAtLeastAmount(&Amount::SourceToughness)),
]);

card!(
    index = index::THUNDERKIN_AWAKENER,
    oracle_id = "c0171343-9c0f-4001-8f4e-a5af9256c4d2",
    scryfall_id = "289b649b-c93a-44ad-bdd6-866f8b2f1bc2",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    keywords = KeywordSet::HASTE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Thunderkin Awakener",
        mana_cost = mana!("{1}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ELEMENTAL, subtypes::creature::SHAMAN],
        power = Some(1),
        toughness = Some(2),
    ),],
    abilities = &[triggered!(
        Trigger::Attacks(&Filter::This),
        &[
            Effect::PutOntoBattlefieldAttacking {
                subject: DefinedObjects::Spec(TargetSpec::CardInGraveyard(
                    &A_FRAILER_ELEMENTAL,
                    PlayerRel::You
                )),
                owner_control: false,
                tapped: true
            },
            Effect::AtNextEndStep {
                effects: &[Effect::IfEventObjectMatches {
                    filter: &Filter::ControlledByYou,
                    then: &[Effect::SacrificeEvent]
                }]
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::CardInGraveyard(
            &A_FRAILER_ELEMENTAL,
            PlayerRel::You
        )))
    ),],
);
