//! `cards/creatures/promo_w6f/slinking_giant.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn slinking_giant() -> CardIndex {
    card_index("6d86dcaa-2295-4f4d-ada7-216f96138d81")
}

/// Slinking Giant ({2}{R}{R} 4/4 Giant Rogue):
/// "Wither"
/// "Whenever this creature blocks or becomes blocked, it gets -3/-0 until end
/// of turn."
#[test]
fn slinking_giant_gets_minus_three_power_when_blocked_or_blocking() {
    // Becoming blocked shrinks it from 4/4 to 1/4, so wither deals only 1 -1/-1 counter.
    let mut e = lk::game(SEED, &[slinking_giant()], &[giant_spider()], &[], &[]);
    let giant = lk::obj(&e, lk::P0, slinking_giant());
    let spider = lk::obj(&e, lk::P1, giant_spider());
    assert_eq!(pt(&e, giant), (4, 4));
    assert!(keywords(&e, giant).contains(KeywordSet::WITHER));

    let offer = lk::attack(&mut e, &[giant]);
    assert!(lk::may_block(&offer, spider, giant));
    lk::block(&mut e, &[(spider, giant)]);
    lk::through_combat(&mut e);

    assert_eq!(pt(&e, giant), (1, 4), "-3/-0 until EOT when blocked");
    assert_eq!(counters_on(&e, spider, CounterKind::M1M1), 1);
    assert_eq!(pt(&e, spider), (1, 3));

    // Blocking also triggers -3/-0 until EOT.
    let mut e2 = lk::game(SEED, &[slinking_giant()], &[giant_spider()], &[], &[]);
    let giant2 = lk::obj(&e2, lk::P0, slinking_giant());
    let spider2 = lk::obj(&e2, lk::P1, giant_spider());

    reach_their_main_phase(&mut e2, lk::P1);
    pass_until(
        &mut e2,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == lk::P1),
    );
    e2.apply(
        lk::P1,
        PlayerAction::DeclareAttackers {
            attackers: vec![(spider2, Defender::Player(lk::P0))],
        },
    )
    .unwrap();
    pass_until(&mut e2, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    lk::block(&mut e2, &[(giant2, spider2)]);
    lk::through_combat(&mut e2);

    assert_eq!(pt(&e2, giant2), (1, 4), "-3/-0 until EOT when blocking");
    assert_eq!(counters_on(&e2, spider2, CounterKind::M1M1), 1);
    assert_eq!(pt(&e2, spider2), (1, 3));
}
