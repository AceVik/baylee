//! `cards/instants/promo_w2b/stonewood_invocation.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};

fn stonewood_invocation() -> CardIndex {
    card_index("35f09a11-1d9b-4dfd-9695-b809c871f10d")
}

#[test]
fn stonewood_invocation_split_second_gives_plus_five_and_shroud_until_eot() {
    let mut engine = lk::game(
        SEED,
        &[grizzly_bears()],
        &[llanowar_elves()],
        &[stonewood_invocation(), shock()],
        &[shock()],
    );
    let bears = lk::obj(&engine, lk::P0, grizzly_bears());
    let elves = lk::obj(&engine, lk::P1, llanowar_elves());
    let p1_shock = in_hand(&engine, lk::P1, shock()).unwrap();

    lk::float(&mut engine, lk::P0, &[(ManaColor::Green, 4)]);
    cast_with_floating(&mut engine, lk::P0, stonewood_invocation());
    lk::aim(&mut engine, &[bears], &[]);

    // Split second forbids P1 from casting Shock while Stonewood Invocation is on the stack.
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P1)
    });
    lk::float(&mut engine, lk::P1, &[(ManaColor::Red, 1)]);
    assert!(!lk::castable(&engine, lk::P1, p1_shock));

    lk::settle(&mut engine);
    assert_eq!(pt(&engine, bears), (7, 7));
    assert!(keywords(&engine, bears).contains(KeywordSet::SHROUD));

    // Shroud prevents P0's own Shock from targeting Grizzly Bears this turn.
    lk::float(&mut engine, lk::P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut engine, lk::P0, shock());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected Shock target choice");
    };
    assert!(!options.contains(&bears));
    lk::aim(&mut engine, &[elves], &[]);
    lk::settle(&mut engine);

    kit::walk_to_next_own_main(&mut engine, lk::P0);
    assert_eq!(pt(&engine, bears), (2, 2));
    assert!(!keywords(&engine, bears).contains(KeywordSet::SHROUD));
}
