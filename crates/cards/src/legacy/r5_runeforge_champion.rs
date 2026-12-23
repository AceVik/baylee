//! Runeforge Champion as rules revision 5 holds it: its "you may" was asked
//! twice, one question inside the other. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static SEARCH1: Filter = Filter::HasSubtype(subtypes::enchantment::RUNE);

card!(
    index = index::RUNEFORGE_CHAMPION,
    oracle_id = "2705a288-3b9d-4452-a320-28b86331aa09",
    scryfall_id = "4368b087-05a0-4a88-ab43-0cd16446239b",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Runeforge Champion",
        mana_cost = mana!("{2}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::DWARF, subtypes::creature::WARRIOR],
        power = Some(2),
        toughness = Some(3),
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::MayDo {
                effects: &[Effect::MayDo {
                    effects: &[Effect::SearchLibraryOrGraveyard {
                        filter: &SEARCH1,
                        find: &Find::HAND
                    }]
                }]
            }]
        ),
        static_ability!(
            Filter::HasSubtype(subtypes::enchantment::RUNE),
            Modifier::MayCastWithAltCost {
                who: PlayerRel::You,
                zones: AltCastZones::AnyPermitted,
                grant_zone_permission: false,
                allow_lands: false,
                with_flash: false,
                max_mana_value: None,
                once_per_turn: false,
                price: AltCastPrice::Mana(mana!("{1}"))
            }
        ),
    ],
);
