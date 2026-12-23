//! Luxurious Locomotive — {5} — Artifact — Vehicle
//! Oracle: Whenever this Vehicle attacks, create a Treasure token for each creature that crewed it this turn. (They're artifacts with "{T}, Sacrifice this token: Add one mana of any color.")
//! Oracle: Crew 1. Activate only once each turn. (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes an artifact creature until end of turn.)
//! Set: OTJ #244 — Outlaws of Thunder Junction | Scryfall ID: cc598338-eeba-4815-a0a6-ff2dc09790d2 | Oracle ID: c68c2a98-9a6d-4199-af3a-78eb92beda48
// IMPLEMENTED — "Each creature that crewed it" is counted on the battlefield (CR 109.2).

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static ITS_CREW: Filter = Filter::And(&[Filter::CREATURE, Filter::TappedToPayForSourceThisTurn]);

card!(
    index = index::LUXURIOUS_LOCOMOTIVE,
    oracle_id = "c68c2a98-9a6d-4199-af3a-78eb92beda48",
    scryfall_id = "cc598338-eeba-4815-a0a6-ff2dc09790d2",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Luxurious Locomotive",
        mana_cost = mana!("{5}"),
        types = TypeSet::ARTIFACT,
        subtypes = &[subtypes::artifact::VEHICLE],
        power = Some(6),
        toughness = Some(5),
    ),],
    abilities = &[
        activated!(
            cost!(Crew(1)),
            &[Effect::continuous(
                &Filter::This,
                Modifier::AddType(TypeSet::ARTIFACT.union(TypeSet::CREATURE)),
                Duration::UntilEndOfTurn
            )],
            limit = ActivationLimit::PerTurn(1)
        ),
        triggered!(
            Trigger::Attacks(&Filter::This),
            &[Effect::CreateTokenN {
                token: &generated_tokens::TREASURE,
                amount: Amount::CountOf {
                    filter: &ITS_CREW,
                    zone: ZoneSel::Battlefield
                }
            }]
        ),
    ],
);
