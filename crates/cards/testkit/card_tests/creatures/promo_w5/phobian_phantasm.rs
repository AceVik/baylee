//! `csp/phobian_phantasm.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_cards_dsl::counters;
use baylee_engine::turn::Step;

fn phobian_phantasm() -> CardIndex {
    card_index("df680ccd-7e76-4a05-9bdf-4f437b4bfbb3")
}

/// Flying and fear restrict blockers to black or artifact fliers; cumulative
/// upkeep `{B}` adds age counters, keeps it when paid, and sacrifices when unpaid.
#[test]
fn phobian_phantasm_evasion_and_cumulative_upkeep_black() {
    let mut e = lk::game(
        SEED,
        &[],
        &[air_elemental(), scathe_zombies(), ornithopter()],
        &[phobian_phantasm()],
        &[],
    );
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 1), (ManaColor::Black, 2)],
    );
    lk::cast_at(&mut e, lk::P0, phobian_phantasm(), &[], &[]);
    let phantasm = lk::obj(&e, lk::P0, phobian_phantasm());
    let elemental = lk::obj(&e, lk::P1, air_elemental());
    let zombies = lk::obj(&e, lk::P1, scathe_zombies());
    let thopter = lk::obj(&e, lk::P1, ornithopter());

    // Next P0 upkeep: 1st age counter, pay {B}.
    let t = e.state().turn.number;
    pass_until(&mut e, |e| {
        e.state().turn.number > t
            && e.state().turn.active == lk::P0
            && e.state().turn.step == Step::Upkeep
            && !stack_is_empty(e)
    });
    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 1)]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    assert_eq!(counters_on(&e, phantasm, counters::AGE), 1);
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, phantasm), Zone::Battlefield);

    // Attack with flying + fear: only the artifact flier (Ornithopter) can block.
    let offer = lk::attack(&mut e, &[phantasm]);
    assert!(
        !lk::may_block(&offer, elemental, phantasm),
        "blue flier blocked by fear"
    );
    assert!(
        !lk::may_block(&offer, zombies, phantasm),
        "ground black blocked by flying"
    );
    assert!(
        lk::may_block(&offer, thopter, phantasm),
        "artifact flier may block"
    );
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);

    // Following P0 upkeep: 2nd age counter, decline {B}{B} -> sacrificed.
    let t = e.state().turn.number;
    pass_until(&mut e, |e| {
        e.state().turn.number > t
            && e.state().turn.active == lk::P0
            && e.state().turn.step == Step::Upkeep
            && matches!(e.pending(), Pending::YesNo { .. })
    });
    assert_eq!(counters_on(&e, phantasm, counters::AGE), 2);
    lk::yes_no(&mut e, false);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, phantasm), Zone::Graveyard);
}
