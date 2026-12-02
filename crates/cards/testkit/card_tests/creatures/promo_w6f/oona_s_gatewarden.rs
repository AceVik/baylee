//! `cards/creatures/promo_w6f/oona_s_gatewarden.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn oona_s_gatewarden() -> CardIndex {
    card_index("439f7ac8-19f0-4227-82a7-48294adc2114")
}

/// Oona's Gatewarden ({U/B} 2/1 Faerie Soldier):
/// "Defender, flying"
/// "Wither (This deals damage to creatures in the form of -1/-1 counters.)"
#[test]
fn oonas_gatewarden_cannot_attack_blocks_flyers_and_deals_wither_counters() {
    let mut e = lk::game(SEED, &[oona_s_gatewarden()], &[air_elemental()], &[], &[]);
    let warden = lk::obj(&e, lk::P0, oona_s_gatewarden());
    let flyer = lk::obj(&e, lk::P1, air_elemental());

    assert_eq!(pt(&e, warden), (2, 1));
    assert!(keywords(&e, warden).contains(KeywordSet::DEFENDER));
    assert!(keywords(&e, warden).contains(KeywordSet::FLYING));
    assert!(keywords(&e, warden).contains(KeywordSet::WITHER));

    // Defender keeps it off the attackers offer even with no summoning sickness.
    let attackers = lk::attackers_offered(&mut e);
    assert!(!attackers.contains(&warden));
    e.apply(lk::P0, PlayerAction::DeclareAttackers { attackers: vec![] })
        .unwrap();

    // On opponent's turn, it blocks Air Elemental (4/4 flying) and deals 2 wither counters.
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
    assert!(lk::may_block(&blockers, warden, flyer));
    lk::block(&mut e, &[(warden, flyer)]);
    lk::through_combat(&mut e);

    assert_eq!(lk::zone_of(&e, warden), Zone::Graveyard);
    assert_eq!(counters_on(&e, flyer, CounterKind::M1M1), 2);
    assert_eq!(lk::damage_on(&e, flyer), 0);
    assert_eq!(pt(&e, flyer), (2, 2));
}
