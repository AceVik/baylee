//! Feast of Worms — {3}{G}{G} — Sorcery — Arcane
//! Oracle: Destroy target land. If that land was legendary, its controller sacrifices another land of their choice.
//! Set: CHK #207 — Champions of Kamigawa | Scryfall ID: 33119e6a-d69b-4039-add2-97fe35a89e8e | Oracle ID: 905889fb-a123-4f7a-afc6-b4c6ccac9105
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static ANOTHER_LAND: Filter = Filter::And(&[Filter::LAND, Filter::NotRemembered]);

card!(
    index = index::FEAST_OF_WORMS,
    oracle_id = "905889fb-a123-4f7a-afc6-b4c6ccac9105",
    scryfall_id = "33119e6a-d69b-4039-add2-97fe35a89e8e",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Feast of Worms",
        mana_cost = mana!("{3}{G}{G}"),
        types = TypeSet::SORCERY,
        subtypes = &[subtypes::spell::ARCANE],
    ),],
    abilities = &[spell!(
        &[Effect::RememberTargetsThen {
            // Whether it was legendary is read before it is gone.
            then: &[Effect::IfTargetMatchesElse {
                filter: &Filter::HasSupertype(SupertypeSet::LEGENDARY),
                then: &[
                    Effect::destroy(TargetSpec::Object(&Filter::LAND)),
                    Effect::SacrificeFilter {
                        who: PlayerRel::ControllerOfTarget,
                        filter: &ANOTHER_LAND
                    }
                ],
                otherwise: &[Effect::destroy(TargetSpec::Object(&Filter::LAND))]
            }]
        }],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::LAND)))
    ),],
);
