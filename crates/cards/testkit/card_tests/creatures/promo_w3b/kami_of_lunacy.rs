//! `crates/cards/sets/2004/src/chk/kami_of_lunacy.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn kami_of_lunacy() -> CardIndex {
    card_index("5c848e4a-f0f7-4659-b7b1-f468efba9563")
}

/// Kami of Lunacy ({4}{B}{B} 4/1 Spirit):
/// "Flying. Soulshift 5 (When this creature dies, you may return target Spirit
/// card with mana value 5 or less from your graveyard to your hand.)"
#[test]
fn kami_of_lunacy_flies_and_soulshift_5_returns_mv5_spirit() {
    let mut e = lk::game(
        SEED,
        &[
            kami_of_lunacy(),
            index::HUNDRED_TALON_KAMI,
            index::KAMI_OF_THE_PALACE_FIELDS,
            index::GRIZZLY_BEARS,
        ],
        &[index::GRIZZLY_BEARS],
        &[index::LIGHTNING_BOLT],
        &[],
    );
    let kami = lk::obj(&e, lk::P0, kami_of_lunacy());
    let bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);
    let mv5_spirit = lk::obj(&e, lk::P0, index::HUNDRED_TALON_KAMI);
    let mv6_spirit = lk::obj(&e, lk::P0, index::KAMI_OF_THE_PALACE_FIELDS);
    let non_spirit = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    bury(&mut e, &[mv5_spirit, mv6_spirit, non_spirit]);

    let offer = lk::attack(&mut e, &[kami]);
    assert!(!lk::may_block(&offer, bears, kami));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 16);

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::announce(&mut e, lk::P0, index::LIGHTNING_BOLT, 0, 0, &[kami], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert!(options.contains(&mv5_spirit));
    assert!(!options.contains(&mv6_spirit), "MV 6 exceeds Soulshift 5");
    assert!(!options.contains(&non_spirit), "non-Spirit excluded");
    lk::aim(&mut e, &[mv5_spirit], &[]);

    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);

    assert_eq!(lk::zone_of(&e, mv5_spirit), Zone::Hand);
}
