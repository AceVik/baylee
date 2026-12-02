//! `cards/sets/2008/src/ala/predator_dragon.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn predator_dragon() -> CardIndex {
    card_index("ef048ecc-581d-4a17-91fd-edf7d7733ef9")
}

#[test]
fn predator_dragon_devours_and_attacks_immediately_with_flying_haste() {
    let mut e = lk::game(
        SEED,
        &[llanowar_elves(), grizzly_bears()],
        &[grizzly_bears()],
        &[predator_dragon()],
        &[],
    );
    let elf = lk::obj(&e, lk::P0, llanowar_elves());
    let p0_bear = lk::obj(&e, lk::P0, grizzly_bears());
    let p1_bear = lk::obj(&e, lk::P1, grizzly_bears());

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 6)]);
    cast_with_floating(&mut e, lk::P0, predator_dragon());
    pass_until(&mut e, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::Devour { factor: 2 },
                ..
            }
        )
    });
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![elf, p0_bear],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    let dragon = lk::obj(&e, lk::P0, predator_dragon());
    assert_eq!(counters_on(&e, dragon, CounterKind::P1P1), 4);
    assert_eq!(pt(&e, dragon), (8, 8));
    assert!(keywords(&e, dragon).contains(KeywordSet::FLYING));
    assert!(keywords(&e, dragon).contains(KeywordSet::HASTE));

    let offer = lk::attack(&mut e, &[dragon]);
    assert!(!lk::may_block(&offer, p1_bear, dragon));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 12);
}
