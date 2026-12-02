//! `crates/cards/sets/2004/src/chk/hundred_talon_kami.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn hundred_talon_kami() -> CardIndex {
    card_index("100b4440-c588-423e-93d2-23c9b595614d")
}

/// Hundred-Talon Kami ({4}{W} 2/3 Spirit):
/// "Flying. Soulshift 4 (When this creature dies, you may return target Spirit
/// card with mana value 4 or less from your graveyard to your hand.)"
#[test]
fn hundred_talon_kami_flies_and_soulshift_4_filters_by_mv() {
    let mut e = lk::game(
        SEED,
        &[
            hundred_talon_kami(),
            index::BURR_GRAFTER,
            index::HE_WHO_HUNGERS,
            index::GRIZZLY_BEARS,
        ],
        &[index::GRIZZLY_BEARS],
        &[index::LIGHTNING_BOLT],
        &[],
    );
    let kami = lk::obj(&e, lk::P0, hundred_talon_kami());
    let bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);
    let mv4_spirit = lk::obj(&e, lk::P0, index::BURR_GRAFTER);
    let mv5_spirit = lk::obj(&e, lk::P0, index::HE_WHO_HUNGERS);
    let non_spirit = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    bury(&mut e, &[mv4_spirit, mv5_spirit, non_spirit]);

    let offer = lk::attack(&mut e, &[kami]);
    assert!(!lk::may_block(&offer, bears, kami));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 18);

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::announce(&mut e, lk::P0, index::LIGHTNING_BOLT, 0, 0, &[kami], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert!(options.contains(&mv4_spirit));
    assert!(!options.contains(&mv5_spirit), "MV 5 exceeds Soulshift 4");
    assert!(!options.contains(&non_spirit), "non-Spirit excluded");
    lk::aim(&mut e, &[mv4_spirit], &[]);

    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);

    assert_eq!(lk::zone_of(&e, mv4_spirit), Zone::Hand);
}
