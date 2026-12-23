//! Jade Seedstones // Jadeheart Attendant — {3}{G} — Artifact // Artifact Creature — Golem
//! Oracle: When this artifact enters, distribute three +1/+1 counters among one, two, or three target creatures you control.
//! Oracle: Craft with creature {5}{G}{G} ({5}{G}{G}, Exile this artifact, Exile a creature you control or a creature card from your graveyard: Return this card transformed under its owner's control. Craft only as a sorcery.)
//! Oracle: When this creature enters, you gain life equal to the mana value of the exiled card used to craft it.
//! Set: LCI #195 — The Lost Caverns of Ixalan | Scryfall ID: bb95ffc2-ef35-49bf-8211-c5354d176051 | Oracle ID: fa2c984a-6bc1-4ec8-93d7-87f9f06b841e
//! Face: Jade Seedstones — {3}{G} — Artifact
//! Face: Jadeheart Attendant — Artifact Creature — Golem
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static CREATURE_MATERIAL: Filter = Filter::And(&[Filter::CREATURE, Filter::Another]);

card!(
    index = index::JADE_SEEDSTONES,
    oracle_id = "fa2c984a-6bc1-4ec8-93d7-87f9f06b841e",
    scryfall_id = "bb95ffc2-ef35-49bf-8211-c5354d176051",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[
        face!(
            name = "Jade Seedstones",
            mana_cost = mana!("{3}{G}"),
            types = TypeSet::ARTIFACT,
            abilities = &[
                triggered!(
                    Trigger::ETB,
                    &[Effect::PutCountersDivided {
                        kind: CounterKind::P1P1,
                        amount: Amount::Fixed(3)
                    }],
                    targets = Some(TargetReq {
                        min: 1,
                        ..TargetReq::up_to(TargetSpec::Object(&Filter::YOUR_CREATURE), 3)
                    })
                ),
                activated!(
                    cost!(
                        "{5}{G}{G}",
                        ExileSelf,
                        CraftMaterials {
                            filter: &CREATURE_MATERIAL,
                            min: 1,
                            max: 1
                        }
                    ),
                    &[Effect::ReturnCraftedTransformed],
                    timing = ActivationTiming::SorcerySpeed
                ),
            ],
        ),
        face!(
            name = "Jadeheart Attendant",
            types = TypeSet::ARTIFACT.union(TypeSet::CREATURE),
            subtypes = &[subtypes::creature::GOLEM],
            power = Some(7),
            toughness = Some(7),
            abilities = &[triggered!(
                Trigger::ETB,
                &[Effect::GainLife {
                    amount: Amount::TotalManaValueInZone {
                        zone: ZoneSel::LinkedExile,
                        filter: &Filter::Any
                    },
                }]
            ),],
            castable_from_hand = false,
            color_indicator = ColorSet::from_slice(&[Color::Green]),
        ),
    ],
);
