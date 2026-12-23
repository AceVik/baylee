//! Saheeli's Lattice // Mastercraft Raptor — {1}{R} — Artifact // Artifact Creature — Dinosaur
//! Oracle: When this artifact enters, you may discard a card. If you do, draw two cards.
//! Oracle: Craft with one or more Dinosaurs {4}{R} ({4}{R}, Exile this artifact, Exile one or more Dinosaurs you control and/or Dinosaur cards from your graveyard: Return this card transformed under its owner's control. Craft only as a sorcery.)
//! Oracle: Mastercraft Raptor's power is equal to the total power of the exiled cards used to craft it.
//! Set: LCI #164 — The Lost Caverns of Ixalan | Scryfall ID: 0bdc79c6-1193-46bd-931d-2c2a0381e420 | Oracle ID: ef8df503-6160-4e40-a689-49e97fd56cd0
//! Face: Saheeli's Lattice — {1}{R} — Artifact
//! Face: Mastercraft Raptor — Artifact Creature — Dinosaur
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

/// "One or more Dinosaurs."
static DINOSAURS: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::DINOSAUR),
    Filter::Another,
]);

card!(
    index = index::SAHEELI_S_LATTICE,
    oracle_id = "ef8df503-6160-4e40-a689-49e97fd56cd0",
    scryfall_id = "0bdc79c6-1193-46bd-931d-2c2a0381e420",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[
        face!(
            name = "Saheeli's Lattice",
            mana_cost = mana!("{1}{R}"),
            types = TypeSet::ARTIFACT,
            abilities = &[
                triggered!(
                    Trigger::ETB,
                    &[Effect::PlayerMayPayCostThen {
                        player: PlayerRel::You,
                        cost: &CostPart::Discard(&Filter::Any),
                        effect: &Effect::draw(2),
                    }]
                ),
                activated!(
                    cost!(
                        "{4}{R}",
                        ExileSelf,
                        CraftMaterials {
                            filter: &DINOSAURS,
                            min: 1,
                            max: u8::MAX
                        }
                    ),
                    &[Effect::ReturnCraftedTransformed],
                    timing = ActivationTiming::SorcerySpeed
                ),
            ],
        ),
        face!(
            name = "Mastercraft Raptor",
            types = TypeSet::ARTIFACT.union(TypeSet::CREATURE),
            subtypes = &[subtypes::creature::DINOSAUR],
            power = Some(0),
            toughness = Some(4),
            abilities = &[static_ability!(
                Filter::This,
                Modifier::CharacteristicPTSeparate {
                    power: PtCount::Of(&Amount::OfCardsInZone {
                        what: CardsNumber::TotalPower,
                        zone: ZoneSel::LinkedExile,
                        filter: &Filter::Any,
                    }),
                    toughness: PtCount::Fixed(4),
                }
            ),],
            castable_from_hand = false,
            color_indicator = ColorSet::from_slice(&[Color::Red]),
        ),
    ],
);
