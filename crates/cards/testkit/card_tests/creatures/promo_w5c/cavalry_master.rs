//! `cards/sets/2006/src/tsp/cavalry_master.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn cavalry_master() -> CardIndex {
    card_index("7083dedd-b246-4fe0-b1ca-00c490ed9c6b")
}

#[test]
fn cavalry_master_grants_second_flanking_to_other_flankers() {
    let mut e = lk::game(
        SEED,
        &[cavalry_master(), index::KNIGHT_OF_VALOR, llanowar_elves()],
        &[grizzly_bears()],
        &[],
        &[],
    );
    let master = lk::obj(&e, lk::P0, cavalry_master());
    let knight = lk::obj(&e, lk::P0, index::KNIGHT_OF_VALOR);
    let elves = lk::obj(&e, lk::P0, llanowar_elves());
    let bear = lk::obj(&e, lk::P1, grizzly_bears());

    assert!(!keywords(&e, elves).contains(KeywordSet::FLANKING));

    // Attack with Knight of Valor + Cavalry Master; Bear blocks Knight -> two -1/-1 triggers
    // kill the 2/2 Bear before combat damage!
    let _ = lk::attack(&mut e, &[knight, master]);
    lk::block(&mut e, &[(bear, knight)]);
    assert_eq!(e.state().zones.list(ZoneLocation::Stack).len(), 2);
    lk::through_combat(&mut e);

    assert!(in_graveyard(&e, lk::P1, grizzly_bears()).is_some());
    assert!(on_battlefield(&e, lk::P0, index::KNIGHT_OF_VALOR).is_some());
    assert_eq!(lk::life(&e, lk::P1), 17, "unblocked Cavalry Master dealt 3");
}

#[test]
fn cavalry_master_gives_itself_only_one_flanking_instance() {
    let mut e = lk::game(SEED, &[cavalry_master()], &[grizzly_bears()], &[], &[]);
    let master = lk::obj(&e, lk::P0, cavalry_master());
    let bear = lk::obj(&e, lk::P1, grizzly_bears());

    let _ = lk::attack(&mut e, &[master]);
    lk::block(&mut e, &[(bear, master)]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(pt(&e, bear), (1, 1), "only one -1/-1 trigger on Master");
}
