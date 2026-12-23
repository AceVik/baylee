//! `CostDeed::Mill`: "{T}, Mill a card: Add {C}".

use super::*;
use baylee_cards_dsl::{CostDeed, cost};

const MILL: u32 = 99_831;

static MILLS: &[AbilityDef] = &[
    paid(cost!(Do(CostDeed::Mill(2))), &[Effect::gain_life(1)], None),
    paid(
        cost!(Do(CostDeed::Mill(250))),
        &[Effect::gain_life(1)],
        None,
    ),
];

/// The cards are in the graveyard before the ability resolves, and a library
/// with too few cards pays for nothing (CR 701.17b).
#[test]
fn cards_are_milled_as_the_price() {
    let mill = card(
        MILL,
        face("Mill", "{0}", TypeSet::ARTIFACT),
        KeywordSet::EMPTY,
        MILLS,
    );
    let mut engine = bench_now(891, vec![mill], [Seat::with(&[MILL]), Seat::default()]);
    to_main(&mut engine, me());
    let mill = the(&engine, ZoneLocation::Battlefield, MILL);
    let (_, legal) = offer(&engine);
    assert!(legal.abilities.contains(&(mill, 0)) && !legal.abilities.contains(&(mill, 1)));
    let library = engine
        .state()
        .zones
        .list(ZoneLocation::Library(me()))
        .clone();
    let before = life(&engine, me());
    activate(&mut engine, me(), mill, 0);
    let (rest, top) = library.split_at(library.len() - 2);
    let zones = &engine.state().zones;
    assert_eq!(*zones.list(ZoneLocation::Library(me())), *rest);
    for card in top {
        assert!(zones.contains(*card, ZoneLocation::Graveyard(me())));
    }
    assert_eq!(life(&engine, me()), before);
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), before + 1);
}
