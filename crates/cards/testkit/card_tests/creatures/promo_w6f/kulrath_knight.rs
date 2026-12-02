//! `cards/creatures/promo_w6f/kulrath_knight.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn kulrath_knight() -> CardIndex {
    card_index("f3d1b2e9-6ede-416d-937b-2063ea278d2f")
}

/// Kulrath Knight ({3}{B/R}{B/R} 3/3 Elemental Knight):
/// "Flying"
/// "Wither"
/// "Creatures your opponents control with counters on them can't attack or block."
#[test]
fn kulrath_knight_locks_down_opponents_creatures_once_they_have_counters() {
    let mut e = lk::game(
        SEED,
        &[kulrath_knight()],
        &[giant_spider(), grizzly_bears()],
        &[],
        &[],
    );
    let knight = lk::obj(&e, lk::P0, kulrath_knight());
    let spider = lk::obj(&e, lk::P1, giant_spider());
    let bear = lk::obj(&e, lk::P1, grizzly_bears());

    assert_eq!(pt(&e, knight), (3, 3));
    assert!(keywords(&e, knight).contains(KeywordSet::FLYING));
    assert!(keywords(&e, knight).contains(KeywordSet::WITHER));

    // Before taking counters, Giant Spider can block Kulrath Knight (via reach).
    let offer = lk::attack(&mut e, &[knight]);
    assert!(lk::may_block(&offer, spider, knight));
    lk::block(&mut e, &[(spider, knight)]);
    lk::through_combat(&mut e);

    // Wither put three -1/-1 counters on Giant Spider -> locked out of attacking/blocking.
    assert_eq!(counters_on(&e, spider, CounterKind::M1M1), 3);
    assert!(keywords(&e, spider).contains(KeywordSet::CANT_ATTACK));
    assert!(keywords(&e, spider).contains(KeywordSet::CANT_BLOCK));
    // Counterless Bear is unaffected.
    assert!(!keywords(&e, bear).contains(KeywordSet::CANT_ATTACK));
    assert!(!keywords(&e, bear).contains(KeywordSet::CANT_BLOCK));

    // On opponent's turn, Bear may attack while Giant Spider may not.
    reach_their_main_phase(&mut e, lk::P1);
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == lk::P1),
    );
    let Pending::ChooseAttackers { attackers, .. } = e.pending().clone() else {
        unreachable!();
    };
    assert!(!attackers.contains(&spider));
    assert!(attackers.contains(&bear));
    e.apply(lk::P1, PlayerAction::DeclareAttackers { attackers: vec![] })
        .unwrap();

    // Back on P0's turn, Giant Spider can no longer block Kulrath Knight.
    assert!(walk_to_own_main(&mut e, lk::P0));
    let offer2 = lk::attack(&mut e, &[knight]);
    assert!(!lk::may_block(&offer2, spider, knight));
}
