//! Unfinished Business — {3}{W}{W} — Sorcery
//! Oracle: Return target creature card from your graveyard to the battlefield, then return up to two target Aura and/or Equipment cards from your graveyard to the battlefield attached to that creature. (If the Auras can't enchant that creature, they remain in your graveyard.)
//! Set: FIC #259 — Final Fantasy Commander | Scryfall ID: 76c9b6c1-05de-4c16-8ebf-ea68aa110a69 | Oracle ID: 800cfd70-6a97-40eb-8dc0-40b762e4db76
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

const CREATURE_CARD: TargetSpec = TargetSpec::CardInGraveyard(&Filter::CREATURE, PlayerRel::You);

static AURA_OR_EQUIPMENT: Filter = Filter::Or(&[
    Filter::HasSubtype(subtypes::enchantment::AURA),
    Filter::HasSubtype(subtypes::artifact::EQUIPMENT),
]);

card!(
    index = index::UNFINISHED_BUSINESS,
    oracle_id = "800cfd70-6a97-40eb-8dc0-40b762e4db76",
    scryfall_id = "76c9b6c1-05de-4c16-8ebf-ea68aa110a69",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Unfinished Business",
        mana_cost = mana!("{3}{W}{W}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[
            Effect::reanimate(CREATURE_CARD),
            // The second group of targets, attached to the first target where it
            // now is. Where the creature did not come back, an Equipment enters
            // attached to nothing and an Aura stays where it is.
            Effect::PutOntoBattlefieldAttached {
                subject: DefinedObjects::Spec(TargetSpec::CardInFirstTargetsGraveyard(
                    &AURA_OR_EQUIPMENT
                )),
                host: AttachHost::Spec(CREATURE_CARD),
                owner_control: false,
                tapped: false
            }
        ],
        targets = Some(TargetReq::one(CREATURE_CARD)),
        second_targets = Some(TargetReq::up_to(
            TargetSpec::CardInGraveyard(&AURA_OR_EQUIPMENT, PlayerRel::You),
            2
        ))
    ),],
);
