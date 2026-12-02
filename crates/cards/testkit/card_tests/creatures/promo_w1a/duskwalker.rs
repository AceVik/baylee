//! `cards/creatures/promo_w1a/duskwalker.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn duskwalker() -> CardIndex {
    card_index("689f8696-dd13-4e1e-bdbc-3794c524f423")
}

/// Duskwalker ({B} 1/1 Human Minion):
/// "Kicker {3}{B}
/// If this creature was kicked, it enters with two +1/+1 counters on it and
/// with fear. (It can't be blocked except by artifact creatures and/or black
/// creatures.)"
#[test]
fn duskwalker_unkicked_is_one_one_and_kicked_enters_three_three_with_fear() {
    // Unkicked: 1/1 with no counters and no fear.
    let mut e_base = lk::game(SEED, &[], &[], &[duskwalker()], &[]);
    lk::float(&mut e_base, lk::P0, &[(ManaColor::Black, 5)]);
    cast_with_floating(&mut e_base, lk::P0, duskwalker());
    lk::yes_no(&mut e_base, false);
    lk::settle(&mut e_base);
    let base = lk::obj(&e_base, lk::P0, duskwalker());
    assert_eq!(counters_on(&e_base, base, CounterKind::P1P1), 0);
    assert_eq!(pt(&e_base, base), (1, 1));
    assert!(!keywords(&e_base, base).contains(KeywordSet::FEAR));

    // Kicked: enters as 3/3 with two +1/+1 counters and fear.
    let mut e = lk::game(
        SEED,
        &[],
        &[grizzly_bears(), scathe_zombies(), index::ORNITHOPTER],
        &[duskwalker()],
        &[],
    );
    let bears = lk::obj(&e, lk::P1, grizzly_bears());
    let zombies = lk::obj(&e, lk::P1, scathe_zombies());
    let thopter = lk::obj(&e, lk::P1, index::ORNITHOPTER);

    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 5)]);
    cast_with_floating(&mut e, lk::P0, duskwalker());
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);
    let walker = lk::obj(&e, lk::P0, duskwalker());
    assert_eq!(counters_on(&e, walker, CounterKind::P1P1), 2);
    assert_eq!(pt(&e, walker), (3, 3));
    assert!(keywords(&e, walker).contains(KeywordSet::FEAR));

    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    let offer = lk::attack(&mut e, &[walker]);
    assert!(
        !lk::may_block(&offer, bears, walker),
        "nonartifact nonblack creatures cannot block fear"
    );
    assert!(
        lk::may_block(&offer, zombies, walker),
        "black creatures can block fear"
    );
    assert!(
        lk::may_block(&offer, thopter, walker),
        "artifact creatures can block fear"
    );
}
