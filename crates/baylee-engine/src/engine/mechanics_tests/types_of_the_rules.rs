//! "Every creature type", "every land type" and the menus to choose one from
//! are the lists of CR 205.3m and 205.3i from rules revision 10 on. Chicken
//! and Cloud, which only cards outside the rules print, are on neither.

use super::*;
use crate::zone::ZoneLocation;
use baylee_cards_dsl::prelude::static_ability;
use baylee_cards_dsl::{Filter, Modifier};
use baylee_core::generated::subtypes::{creature, land};
use baylee_core::types::SubtypeSet;

const SHIFTER: u32 = 99_770;
const WILDS: u32 = 99_771;
const BADGE: u32 = 99_772;
const PLAIN: u32 = 99_773;

fn types_of(engine: &Bench, zone: ZoneLocation, index: u32) -> SubtypeSet {
    let id = the(engine, zone, index);
    let object = engine.state().object(id).expect("it is there");
    object.characteristics().subtypes
}

#[test]
fn every_type_is_a_type_of_the_rules() {
    static BADGES: &[AbilityDef] = &[
        static_ability!(Filter::CREATURE, Modifier::AllCreatureTypes),
        free(&[Effect::ChooseCreatureType { exclude: None }], None),
    ];
    // COMPAT(rules_revision 10): an older game counts every name of the
    // subtype catalog.
    for (revision, outside) in [(9, true), (baylee_core::preset::RULES_REVISION, false)] {
        let mut engine = bench_at(
            revision,
            770,
            vec![
                card(
                    SHIFTER,
                    creature_face("Shifter", "{1}", 1, 1),
                    KeywordSet::CHANGELING,
                    &[],
                ),
                card(WILDS, land_face("Wilds"), KeywordSet::RANGELING, &[]),
                card(
                    BADGE,
                    face("Badge", "{1}", TypeSet::ARTIFACT),
                    KeywordSet::EMPTY,
                    BADGES,
                ),
                card(
                    PLAIN,
                    creature_face("Nobody", "{1}", 1, 1),
                    KeywordSet::EMPTY,
                    &[],
                ),
            ],
            [
                Seat::with(&[SHIFTER, WILDS, BADGE, PLAIN]),
                Seat::default().holding(&[SHIFTER, WILDS]),
            ],
        );
        to_main(&mut engine, me());
        for zone in [ZoneLocation::Battlefield, ZoneLocation::Hand(them())] {
            let changeling = types_of(&engine, zone, SHIFTER);
            assert!(changeling.contains_all(SubtypeSet::EVERY_CREATURE_TYPE));
            assert_eq!(changeling.contains(creature::CHICKEN), outside);
            let wilds = types_of(&engine, zone, WILDS);
            assert!(wilds.contains_all(SubtypeSet::EVERY_LAND_TYPE));
            assert_eq!(wilds.contains(land::CLOUD), outside);
        }
        let given = types_of(&engine, ZoneLocation::Battlefield, PLAIN);
        assert!(given.contains_all(SubtypeSet::EVERY_CREATURE_TYPE));
        assert_eq!(given.contains(creature::CHICKEN), outside);
        let badge = the(&engine, ZoneLocation::Battlefield, BADGE);
        activate(&mut engine, me(), badge, 1);
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseSubtype { .. })
        });
        let Pending::ChooseSubtype { options, .. } = engine.pending().clone() else {
            unreachable!("walked to it")
        };
        assert!(options.contains(&creature::ELF));
        assert_eq!(options.contains(&creature::CHICKEN), outside);
        assert_eq!(
            engine
                .apply(me(), PlayerAction::ChooseSubtype(creature::CHICKEN))
                .is_ok(),
            outside
        );
    }
}
