//! Evolving Door — {2}{G} — Artifact
//! Oracle: {1}, {T}, Sacrifice a creature: Count the colors of the sacrificed creature, then search your library for a creature card that's exactly that many colors plus one. Exile that card, then shuffle. You may cast the exiled card. Activate only as a sorcery.
//! Set: SNC #144 — Streets of New Capenna | Scryfall ID: 01bc3b04-46b7-43df-9b29-1502b9f18bbf | Oracle ID: 30e4849e-c58c-4b65-9fb3-7aa40c944904
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static ONE_COLOR_MORE: Filter =
    Filter::And(&[Filter::CREATURE, Filter::Is(Trait::ColorsMoreThanPaid(1))]);

card!(
    index = index::EVOLVING_DOOR,
    oracle_id = "30e4849e-c58c-4b65-9fb3-7aa40c944904",
    scryfall_id = "01bc3b04-46b7-43df-9b29-1502b9f18bbf",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Evolving Door",
        mana_cost = mana!("{2}{G}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[activated!(
        cost!("{1}", TapSelf, Sacrifice(&Filter::YOUR_CREATURE)),
        &[Effect::CaptureAffected {
            first: &[Effect::SearchLibrary {
                filter: &ONE_COLOR_MORE,
                finds: &[Find::EXILE],
                optional: false
            }],
            then: &[Effect::Play {
                source: PlaySource::Zone {
                    zone: ZoneRef::Exile,
                    owner: PlayerRel::You
                },
                filter: &Filter::IsRemembered,
                controller: PlayerRel::You,
                count: PlayCount::One,
                cost: PlayCostMode::Normal,
                cast_only: true,
                copy: false,
                exile_instead_of_graveyard: false,
                optional: true
            }]
        }],
        timing = ActivationTiming::SorcerySpeed
    ),],
);
