//! `cards/creatures/promo_w4/freewind_equenaut.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn freewind_equenaut() -> CardIndex {
    card_index("028335db-58f6-47fe-8c6a-f336d0d91fb1")
}

/// Freewind Equenaut ({2}{W} 2/2 Flying Human Archer):
/// "Flying"
/// "As long as this creature is enchanted, it has \"{T}: This creature deals 2
/// damage to target attacking or blocking creature.\""
#[test]
fn freewind_equenaut_gains_ping_ability_only_while_enchanted() {
    let mut e = lk::game(
        SEED,
        &[freewind_equenaut()],
        &[grizzly_bears(), llanowar_elves()],
        &[rancor()],
        &[],
    );
    let equenaut = lk::obj(&e, lk::P0, freewind_equenaut());
    let opp_bear = lk::obj(&e, lk::P1, grizzly_bears());
    let opp_elf = lk::obj(&e, lk::P1, llanowar_elves());
    assert_eq!(pt(&e, equenaut), (2, 2));
    assert!(keywords(&e, equenaut).contains(KeywordSet::FLYING));

    // Enchant Equenaut with Rancor ({G}, +2/+0 trample).
    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 1)]);
    lk::cast_at(&mut e, lk::P0, rancor(), &[equenaut], &[]);
    assert_eq!(pt(&e, equenaut), (4, 2));

    // On opponent's turn, P1 attacks with Grizzly Bears while Llanowar Elves stays back.
    reach_their_main_phase(&mut e, lk::P1);
    let able = lk::attackers_offered(&mut e);
    assert!(able.contains(&opp_bear));
    e.apply(
        lk::P1,
        PlayerAction::DeclareAttackers {
            attackers: vec![(opp_bear, Defender::Player(lk::P0))],
        },
    )
    .unwrap();
    // P1 passes priority in Declare Attackers so P0 can activate Equenaut's granted tap ability.
    lk::pass_once(&mut e);

    let Pending::Priority { player, legal } = e.pending().clone() else {
        panic!("expected P0 priority in combat, got {:?}", e.pending());
    };
    assert_eq!(player, lk::P0);
    let granted_idx = legal
        .abilities
        .iter()
        .find_map(|&(id, ai)| (id == equenaut).then_some(ai))
        .expect("enchanted Freewind Equenaut offers granted tap ability");

    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: equenaut,
            ability_index: granted_idx,
        },
    )
    .unwrap();
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected target choice, got {:?}", e.pending());
    };
    assert!(
        options.contains(&opp_bear),
        "attacking Bear is a legal target"
    );
    assert!(
        !options.contains(&opp_elf),
        "non-attacking, non-blocking Elf is not a legal target"
    );
    lk::aim(&mut e, &[opp_bear], &[]);
    lk::settle(&mut e);

    assert!(lk::tapped(&e, equenaut));
    assert_eq!(lk::zone_of(&e, opp_bear), Zone::Graveyard);

    // Unenchanted Equenaut has no tap ability even when a creature attacks.
    let mut e2 = lk::game(SEED, &[freewind_equenaut()], &[grizzly_bears()], &[], &[]);
    let eq2 = lk::obj(&e2, lk::P0, freewind_equenaut());
    let bear2 = lk::obj(&e2, lk::P1, grizzly_bears());
    reach_their_main_phase(&mut e2, lk::P1);
    let _ = lk::attackers_offered(&mut e2);
    e2.apply(
        lk::P1,
        PlayerAction::DeclareAttackers {
            attackers: vec![(bear2, Defender::Player(lk::P0))],
        },
    )
    .unwrap();
    lk::pass_once(&mut e2);
    let Pending::Priority { legal, .. } = e2.pending() else {
        panic!("expected P0 priority, got {:?}", e2.pending());
    };
    assert!(
        !legal.abilities.iter().any(|&(id, _)| id == eq2),
        "unenchanted Equenaut does not have the granted ability"
    );
}
