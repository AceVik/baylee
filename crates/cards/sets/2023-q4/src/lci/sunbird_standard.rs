//! Sunbird Standard // Sunbird Effigy — {3} — Artifact // Artifact Creature — Bird Construct
//! Oracle: {T}: Add one mana of any color.
//! Oracle: Craft with one or more {5} ({5}, Exile this artifact, Exile one or more other permanents you control and/or cards from your graveyard: Return this card transformed under its owner's control. Craft only as a sorcery.)
//! Oracle: Flying, vigilance, haste
//! Oracle: Sunbird Effigy's power and toughness are each equal to the number of colors among the exiled cards used to craft it.
//! Oracle: {T}: For each color among the exiled cards used to craft this creature, add one mana of that color.
//! Set: LCI #262 — The Lost Caverns of Ixalan | Scryfall ID: e0b6d40a-fded-4625-b03c-765c88d75766 | Oracle ID: c69742bf-f0f5-4216-a602-c21f9c5a6501
//! Face: Sunbird Standard — {3} — Artifact
//! Face: Sunbird Effigy — Artifact Creature — Bird Construct
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::SUNBIRD_STANDARD,
    oracle_id = "c69742bf-f0f5-4216-a602-c21f9c5a6501",
    scryfall_id = "e0b6d40a-fded-4625-b03c-765c88d75766",
    coverage = Coverage::Implemented,
    faces = &[
        face!(
            name = "Sunbird Standard",
            mana_cost = mana!("{3}"),
            types = TypeSet::ARTIFACT,
            abilities = &[
                mana_ability!(&[Effect::mana_of_any_color(1)]),
                activated!(
                    cost!(
                        "{5}",
                        ExileSelf,
                        CraftMaterials {
                            filter: &Filter::Another,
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
            name = "Sunbird Effigy",
            types = TypeSet::ARTIFACT.union(TypeSet::CREATURE),
            subtypes = &[subtypes::creature::BIRD, subtypes::creature::CONSTRUCT],
            power = Some(0),
            toughness = Some(0),
            keywords = KeywordSet::FLYING
                .union(KeywordSet::VIGILANCE)
                .union(KeywordSet::HASTE),
            abilities = &[
                static_ability!(
                    Filter::This,
                    Modifier::CharacteristicPT {
                        count: PtCount::Of(&Amount::OfCardsInZone {
                            what: CardsNumber::Colors,
                            zone: ZoneSel::LinkedExile,
                            filter: &Filter::Any,
                        }),
                        toughness_plus: 0,
                    }
                ),
                mana_ability!(&[Effect::AddMana {
                    source: ManaSource::ExiledWithSource,
                    amount: Amount::Fixed(1),
                    distribution: ManaDistribution::EachColor,
                    restriction: None,
                }]),
            ],
            castable_from_hand = false,
        ),
    ],
);
