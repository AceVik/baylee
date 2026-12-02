//! `crates/cards/sets/2004/src/chk/gibbering_kami.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn gibbering_kami() -> CardIndex {
    card_index("8a5610bd-5f04-43f3-9e2e-d6c728ee899b")
}

/// Gibbering Kami ({3}{B} 2/2 Spirit):
/// "Flying. Soulshift 3 (When this creature dies, you may return target Spirit
/// card with mana value 3 or less from your graveyard to your hand.)"
#[test]
fn gibbering_kami_flies_and_soulshift_3_filters_by_mv_and_subtype() {
    let mut e = lk::game(
        SEED,
        &[
            gibbering_kami(),
            index::KAMI_OF_TWISTED_REFLECTION,
            index::BURR_GRAFTER,
            index::GRIZZLY_BEARS,
        ],
        &[index::GRIZZLY_BEARS],
        &[index::LIGHTNING_BOLT],
        &[],
    );
    let kami = lk::obj(&e, lk::P0, gibbering_kami());
    let bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);
    let mv3_spirit = lk::obj(&e, lk::P0, index::KAMI_OF_TWISTED_REFLECTION);
    let mv4_spirit = lk::obj(&e, lk::P0, index::BURR_GRAFTER);
    let non_spirit = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    bury(&mut e, &[mv3_spirit, mv4_spirit, non_spirit]);

    // Flying evades ground Grizzly Bears.
    let offer = lk::attack(&mut e, &[kami]);
    assert!(!lk::may_block(&offer, bears, kami));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 18);

    // Kill Gibbering Kami -> Soulshift 3 offers only Spirits with MV <= 3.
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::announce(&mut e, lk::P0, index::LIGHTNING_BOLT, 0, 0, &[kami], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert!(options.contains(&mv3_spirit));
    assert!(!options.contains(&mv4_spirit), "MV 4 exceeds Soulshift 3");
    assert!(!options.contains(&non_spirit), "non-Spirit excluded");
    lk::aim(&mut e, &[mv3_spirit], &[]);

    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);

    assert_eq!(lk::zone_of(&e, mv3_spirit), Zone::Hand);
}

#[test]
fn gibbering_kami_soulshift_may_be_declined() {
    let mut e = lk::game(
        SEED,
        &[gibbering_kami(), index::KAMI_OF_TWISTED_REFLECTION],
        &[],
        &[index::LIGHTNING_BOLT],
        &[],
    );
    let kami = lk::obj(&e, lk::P0, gibbering_kami());
    let mv3_spirit = lk::obj(&e, lk::P0, index::KAMI_OF_TWISTED_REFLECTION);
    bury(&mut e, &[mv3_spirit]);

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::announce(&mut e, lk::P0, index::LIGHTNING_BOLT, 0, 0, &[kami], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[mv3_spirit], &[]);

    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, false);
    lk::settle(&mut e);

    assert_eq!(lk::zone_of(&e, mv3_spirit), Zone::Graveyard);
}
