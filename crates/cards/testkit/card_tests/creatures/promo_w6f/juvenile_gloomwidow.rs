//! `cards/creatures/promo_w6f/juvenile_gloomwidow.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn juvenile_gloomwidow() -> CardIndex {
    card_index("d2546d25-07cd-4830-ba66-34bdbf8a245c")
}

/// Juvenile Gloomwidow ({G}{G} 1/3 Spider):
/// "Reach"
/// "Wither (This deals damage to creatures in the form of -1/-1 counters.)"
#[test]
fn juvenile_gloomwidow_blocks_flyers_with_reach_and_deals_wither_counters() {
    let mut e = lk::game(SEED, &[juvenile_gloomwidow()], &[air_elemental()], &[], &[]);
    let spider = lk::obj(&e, lk::P0, juvenile_gloomwidow());
    let flyer = lk::obj(&e, lk::P1, air_elemental());

    assert_eq!(pt(&e, spider), (1, 3));
    assert!(keywords(&e, spider).contains(KeywordSet::REACH));
    assert!(keywords(&e, spider).contains(KeywordSet::WITHER));

    reach_their_main_phase(&mut e, lk::P1);
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == lk::P1),
    );
    e.apply(
        lk::P1,
        PlayerAction::DeclareAttackers {
            attackers: vec![(flyer, Defender::Player(lk::P0))],
        },
    )
    .unwrap();
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    let Pending::ChooseBlockers { blockers, .. } = e.pending().clone() else {
        unreachable!();
    };
    assert!(
        lk::may_block(&blockers, spider, flyer),
        "reach blocks flying"
    );
    lk::block(&mut e, &[(spider, flyer)]);
    lk::through_combat(&mut e);

    // Wither shrinks the 4/4 Air Elemental to 3/3 with a -1/-1 counter and 0 marked damage.
    assert_eq!(lk::zone_of(&e, spider), Zone::Graveyard);
    assert_eq!(counters_on(&e, flyer, CounterKind::M1M1), 1);
    assert_eq!(lk::damage_on(&e, flyer), 0);
    assert_eq!(pt(&e, flyer), (3, 3));
}
