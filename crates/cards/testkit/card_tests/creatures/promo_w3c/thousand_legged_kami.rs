//! Thousand-legged Kami — {6}{G}{G} — Creature — Spirit (6/6)
//! "Soulshift 7"

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn thousand_legged_kami() -> CardIndex {
    card_index("2f3bd1fc-387e-41b7-b19b-62dd9fbe2d10")
}

fn vine_kami() -> CardIndex {
    card_index("e77923b9-7c72-4cc3-96dd-084908593a98")
}

#[test]
fn thousand_legged_kami_soulshift_7_returns_spirit_mv_7_or_less_but_not_8() {
    let mut e = lk::game(
        53,
        &[thousand_legged_kami()],
        &[],
        &[
            vine_kami(),
            thousand_legged_kami(),
            lightning_bolt(),
            lightning_bolt(),
        ],
        &[],
    );
    let big_kami = lk::obj(&e, lk::P0, thousand_legged_kami());
    let vine = hand_to_graveyard(&mut e, lk::P0, vine_kami());
    let eight_drop = hand_to_graveyard(&mut e, lk::P0, thousand_legged_kami());

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 2)]);
    cast_with_floating(&mut e, lk::P0, lightning_bolt());
    lk::aim(&mut e, &[big_kami], &[]);
    cast_with_floating(&mut e, lk::P0, lightning_bolt());
    lk::aim(&mut e, &[big_kami], &[]);
    lk::settle(&mut e);

    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected Soulshift 7 target prompt, got {:?}", e.pending());
    };
    assert!(options.contains(&vine));
    assert!(!options.contains(&eight_drop));
    lk::aim(&mut e, &[vine], &[]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);

    assert!(in_hand(&e, lk::P0, vine_kami()).is_some());
    assert!(in_graveyard(&e, lk::P0, thousand_legged_kami()).is_some());
}
