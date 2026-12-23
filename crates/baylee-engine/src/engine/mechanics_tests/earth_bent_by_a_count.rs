//! Earthbend X and "earthbend 1, then earthbend 1" (CR 701.66a), played by
//! cards nobody printed: X is counted as the ability resolves, and the two
//! instances may target one land (CR 601.2c).

use super::*;
use baylee_cards_dsl::{Amount, Filter, TargetSpec, ZoneSel, spell};

const COUNTED: u32 = 7620;
const TWICE: u32 = 7621;
const LAND: u32 = 7622;

const MY_LAND: TargetSpec = TargetSpec::Object(&Filter::YOUR_LAND);
static COUNTED_ABILITIES: &[AbilityDef] = &[spell!(
    &[Effect::EarthbendAmount(Amount::CountOf {
        filter: &Filter::YOUR_LAND,
        zone: ZoneSel::Battlefield,
    })],
    targets = Some(TargetReq::one(MY_LAND))
)];
static TWICE_ABILITIES: &[AbilityDef] = &[spell!(
    &[
        Effect::Earthbend(1),
        Effect::WithSecondTarget(&[Effect::Earthbend(1)]),
    ],
    targets = Some(TargetReq::one(MY_LAND)),
    second_targets = Some(TargetReq::one(MY_LAND))
)];

/// The powers of the lands after `spell`, whose every target is the land at
/// the place in `targets`.
fn bent(spell: u32, targets: &[usize]) -> Vec<i16> {
    let sorcery = |index, name, abilities| {
        card(
            index,
            face(name, "{0}", TypeSet::SORCERY),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let mut engine = bench_now(
        7_620,
        vec![
            sorcery(COUNTED, "Counted", COUNTED_ABILITIES),
            sorcery(TWICE, "Twice", TWICE_ABILITIES),
            card(
                LAND,
                face("Field", "{0}", TypeSet::LAND),
                KeywordSet::EMPTY,
                &[],
            ),
        ],
        [
            Seat::with(&[LAND, LAND, LAND]).holding(&[spell]),
            Seat::with(&[LAND]),
        ],
    );
    to_main(&mut engine, me());
    let lands: Vec<ObjectId> = objects(&engine, ZoneLocation::Battlefield, LAND)
        .into_iter()
        .filter(|&id| {
            engine
                .state()
                .object(id)
                .is_some_and(|o| o.controller == me())
        })
        .collect();
    let card = the(&engine, ZoneLocation::Hand(me()), spell);
    engine
        .apply(me(), PlayerAction::CastSpell { card })
        .expect("castable");
    for &at in targets {
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: vec![lands[at]],
                    players: vec![],
                },
            )
            .expect("a land of mine");
    }
    settle(&mut engine, me());
    lands
        .iter()
        .map(|&id| {
            engine
                .state()
                .object(id)
                .and_then(|o| o.characteristics().power)
                .unwrap_or(-1)
        })
        .collect()
}

#[test]
fn a_land_is_bent_by_what_is_counted() {
    assert_eq!(bent(COUNTED, &[1]), [-1, 3, -1]);
}

#[test]
fn a_land_may_be_bent_twice() {
    assert_eq!(bent(TWICE, &[0, 2]), [1, -1, 1]);
    assert_eq!(bent(TWICE, &[2, 2]), [-1, -1, 2]);
}
