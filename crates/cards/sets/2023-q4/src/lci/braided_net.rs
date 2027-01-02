//! Braided Net // Braided Quipu — {2}{U} — Artifact // Artifact
//! Oracle: This artifact enters with three net counters on it.
//! Oracle: {T}, Remove a net counter from this artifact: Tap another target nonland permanent. Its activated abilities can't be activated for as long as it remains tapped.
//! Oracle: Craft with artifact {1}{U}
//! Oracle: {3}{U}, {T}: Draw a card for each artifact you control, then put this artifact into its owner's library third from the top.
//! Set: LCI #47 — The Lost Caverns of Ixalan | Scryfall ID: 68a6ede0-6d57-4e29-9e3b-3569ab7f0bcd | Oracle ID: 86ef06b3-2049-494d-9ecb-ca14766d3b68
//! Face: Braided Net — {2}{U} — Artifact
//! Face: Braided Quipu —  — Artifact
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static OTHER_NONLAND: Filter = Filter::And(&[Filter::Another, Filter::Not(&Filter::LAND)]);
static OTHER_ARTIFACT: Filter = Filter::And(&[Filter::ARTIFACT, Filter::Another]);

card!(
    index = index::BRAIDED_NET,
    oracle_id = "86ef06b3-2049-494d-9ecb-ca14766d3b68",
    scryfall_id = "68a6ede0-6d57-4e29-9e3b-3569ab7f0bcd",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[
        face!(
            name = "Braided Net",
            mana_cost = mana!("{2}{U}"),
            types = TypeSet::ARTIFACT,
            enter_modifiers = &[EnterModifier::WithCounters {
                kind: counters::NET,
                amount: Amount::Fixed(3),
            }],
            abilities = &[
                activated!(
                    cost!(
                        TapSelf,
                        RemoveCounterSelf {
                            kind: counters::NET,
                            n: 1
                        }
                    ),
                    &[
                        Effect::TapTarget,
                        Effect::ModifyTargets {
                            modifier: Modifier::CantActivate,
                            duration: Duration::WhileAffectedTapped,
                        },
                    ],
                    target = Some(TargetSpec::Object(&OTHER_NONLAND)),
                ),
                activated!(
                    cost!(
                        "{1}{U}",
                        ExileSelf,
                        CraftMaterials {
                            filter: &OTHER_ARTIFACT,
                            min: 1,
                            max: 1
                        }
                    ),
                    &[Effect::ReturnCraftedTransformed],
                    timing = ActivationTiming::SorcerySpeed,
                ),
            ],
        ),
        face!(
            name = "Braided Quipu",
            types = TypeSet::ARTIFACT,
            color_indicator = ColorSet::from_slice(&[Color::Blue]),
            abilities = &[activated!(
                cost!("{3}{U}", TapSelf),
                &[
                    Effect::DrawCards {
                        amount: Amount::CountOf {
                            filter: &Filter::YOUR_ARTIFACT,
                            zone: ZoneSel::Battlefield,
                        }
                    },
                    Effect::PutInLibrary {
                        card: TargetSpec::ThisObject,
                        departed: false,
                        place: LibraryPlace::Beneath(2),
                    },
                ],
            ),],
            castable_from_hand = false,
        ),
    ],
);
