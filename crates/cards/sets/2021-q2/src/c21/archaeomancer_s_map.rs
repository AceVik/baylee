//! Archaeomancer's Map — {2}{W} — Artifact
//! Oracle: When this artifact enters, search your library for up to two basic Plains cards, reveal them, put them into your hand, then shuffle.
//! Oracle: Whenever a land an opponent controls enters, if that player controls more lands than you, you may put a land card from your hand onto the battlefield.
//! Set: SOC #136 — Secrets of Strixhaven Commander | Scryfall ID: 3679b9c8-ebae-474a-b862-6397edbcc4ea | Oracle ID: ef833546-f755-4ac5-867a-3926984e68a0
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static BASIC_PLAINS: Filter = Filter::And(&[
    Filter::LAND,
    Filter::HasSupertype(SupertypeSet::BASIC),
    Filter::HasSubtype(subtypes::land::PLAINS),
]);
static THEIR_LAND: Filter = Filter::And(&[Filter::LAND, Filter::ControlledByOpponent]);

card!(
    index = index::ARCHAEOMANCER_S_MAP,
    oracle_id = "ef833546-f755-4ac5-867a-3926984e68a0",
    scryfall_id = "3679b9c8-ebae-474a-b862-6397edbcc4ea",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Archaeomancer's Map",
        mana_cost = mana!("{2}{W}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::SearchLibrary {
                filter: &BASIC_PLAINS,
                finds: &[Find::HAND, Find::HAND],
                optional: true
            }]
        ),
        triggered!(
            Trigger::EntersBattlefield(&THEIR_LAND),
            &[Effect::PutFromHandOntoBattlefield {
                tapped: false,
                filter: &Filter::LAND,
                mana_value: None,
                optional: true
            }],
            condition = Some(Condition::PlayerIs(
                PlayerRel::ControllerOfEvent,
                DefenderIs::Compared {
                    what: PlayerMeasure::Controls(&Filter::LAND),
                    op: AmountCmp::GreaterThan,
                    with: ComparedWith::You,
                }
            ))
        ),
    ],
);
