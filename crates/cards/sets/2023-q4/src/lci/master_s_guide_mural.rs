//! Master's Guide-Mural // Master's Manufactory — {3}{W}{U} — Artifact // Artifact
//! Oracle: When this artifact enters, create a 4/4 white and blue Golem artifact creature token.
//! Oracle: Craft with artifact {4}{W}{W}{U} ({4}{W}{W}{U}, Exile this artifact, Exile another artifact you control or an artifact card from your graveyard: Return this card transformed under its owner's control. Craft only as a sorcery.)
//! Oracle: {T}: Create a 4/4 white and blue Golem artifact creature token. Activate only if this artifact or another artifact entered the battlefield under your control this turn.
//! Set: LCI #233 — The Lost Caverns of Ixalan | Scryfall ID: f7a41343-7cdb-49aa-a9d1-7460195355d8 | Oracle ID: 2dfdd358-e3cd-4bf5-871b-37689b7951e9
//! Face: Master's Guide-Mural — {3}{W}{U} — Artifact
//! Face: Master's Manufactory —  — Artifact
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;

static MATERIAL: Filter = Filter::And(&[Filter::ARTIFACT, Filter::Another]);

card!(
    index = index::MASTER_S_GUIDE_MURAL,
    oracle_id = "2dfdd358-e3cd-4bf5-871b-37689b7951e9",
    scryfall_id = "f7a41343-7cdb-49aa-a9d1-7460195355d8",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::White]),
    coverage = Coverage::Implemented,
    faces = &[
        face!(
            name = "Master's Guide-Mural",
            mana_cost = mana!("{3}{W}{U}"),
            types = TypeSet::ARTIFACT,
            abilities = &[
                triggered!(
                    Trigger::ETB,
                    &[Effect::CreateToken {
                        token: &generated_tokens::GOLEM_ARTIFACT_4_4_WHITE_BLUE
                    }]
                ),
                activated!(
                    cost!(
                        "{4}{W}{W}{U}",
                        ExileSelf,
                        CraftMaterials {
                            filter: &MATERIAL,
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
            name = "Master's Manufactory",
            types = TypeSet::ARTIFACT,
            castable_from_hand = false,
            abilities = &[activated!(
                Cost::TAP,
                &[Effect::CreateToken {
                    token: &generated_tokens::GOLEM_ARTIFACT_4_4_WHITE_BLUE
                }],
                condition = Some(Condition::AmountAtLeast(
                    Amount::EnteredThisTurn {
                        filter: &Filter::ARTIFACT,
                        from: None,
                        to: ZoneRef::Battlefield,
                        owner_or_ctrl: PlayerRel::You,
                        exclude_source: false
                    },
                    1
                ))
            )],
        ),
    ],
);
