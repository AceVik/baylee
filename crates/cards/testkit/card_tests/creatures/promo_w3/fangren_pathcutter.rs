//! `cards/creatures/promo_w3/fangren_pathcutter.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn fangren_pathcutter() -> CardIndex {
    card_index("36d1a3f4-7903-41aa-9fb7-401d8789b00c")
}

/// Fangren Pathcutter ({4}{G}{G} 4/6 Beast):
/// "Whenever this creature attacks, attacking creatures gain trample until end
/// of turn."
#[test]
fn fangren_pathcutter_grants_trample_to_attackers_only_until_end_of_turn() {
    let mut e = lk::game(
        SEED,
        &[fangren_pathcutter(), craw_wurm(), grizzly_bears()],
        &[llanowar_elves()],
        &[],
        &[],
    );
    let pathcutter = lk::obj(&e, lk::P0, fangren_pathcutter());
    let wurm = lk::obj(&e, lk::P0, craw_wurm());
    let bear = lk::obj(&e, lk::P0, grizzly_bears());
    let opp_elf = lk::obj(&e, lk::P1, llanowar_elves());
    assert_eq!(pt(&e, pathcutter), (4, 6));

    // Attack with Pathcutter and Craw Wurm, leaving Grizzly Bears behind.
    let _offer = lk::attack(&mut e, &[pathcutter, wurm]);
    assert!(keywords(&e, pathcutter).contains(KeywordSet::TRAMPLE));
    assert!(keywords(&e, wurm).contains(KeywordSet::TRAMPLE));
    assert!(
        !keywords(&e, bear).contains(KeywordSet::TRAMPLE),
        "non-attacking creature does not gain trample"
    );

    // Block Craw Wurm (6/4 with trample) with 1/1 Elf -> 5 tramples through + 4 from Pathcutter.
    lk::block(&mut e, &[(opp_elf, wurm)]);
    lk::through_combat(&mut e);

    assert_eq!(lk::zone_of(&e, opp_elf), Zone::Graveyard);
    assert_eq!(
        lk::life(&e, lk::P1),
        11,
        "4 unblocked from Pathcutter + 5 trample from Craw Wurm"
    );

    // Trample wears off at end of turn.
    reach_their_main_phase(&mut e, lk::P1);
    assert!(!keywords(&e, pathcutter).contains(KeywordSet::TRAMPLE));
    assert!(!keywords(&e, wurm).contains(KeywordSet::TRAMPLE));
}
