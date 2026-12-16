//! `cards/planeswalkers/mv_4/zariel_archduke_of_avernus.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_engine::turn::Step;

fn zariel() -> CardIndex {
    card_index("04ddb495-e9b0-47bf-b892-c7ae7b87c10c")
}

/// "+1: Creatures you control get +1/+0 and gain haste until end of turn."
/// "0: Create a 1/1 red Devil creature token with "When this token dies, it
/// deals 1 damage to any target.""
#[test]
fn zariel_pumps_your_creatures_and_makes_a_devil_that_pings_when_it_dies() {
    let mut e = lk::game(
        SEED,
        &[zariel(), index::GRIZZLY_BEARS],
        &[index::GOBLIN_PIKER],
        &[index::LIGHTNING_BOLT, index::SAVANNAH_LIONS],
        &[],
    );
    let walker = lk::obj(&e, lk::P0, zariel());
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let theirs = lk::obj(&e, lk::P1, index::GOBLIN_PIKER);
    assert_eq!(counters_on(&e, walker, CounterKind::Loyalty), 4);

    activate(&mut e, lk::P0, zariel(), 0);
    lk::settle(&mut e);
    assert_eq!(counters_on(&e, walker, CounterKind::Loyalty), 5, "+1");
    assert_eq!(pt(&e, bears), (3, 2), "+1/+0");
    assert!(keywords(&e, bears).contains(KeywordSet::HASTE));
    assert_eq!(pt(&e, theirs), (2, 1), "not their creature");
    assert!(!keywords(&e, theirs).contains(KeywordSet::HASTE));
    // A creature that arrives afterwards is not among them (CR 611.2c).
    lk::float(&mut e, lk::P0, &[(ManaColor::White, 1)]);
    cast_with_floating(&mut e, lk::P0, index::SAVANNAH_LIONS);
    lk::settle(&mut e);
    let lions = lk::obj(&e, lk::P0, index::SAVANNAH_LIONS);
    assert_eq!(pt(&e, lions), (2, 1), "the Lions came later");
    assert!(!keywords(&e, lions).contains(KeywordSet::HASTE));

    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    assert_eq!(pt(&e, bears), (2, 2), "until end of turn");
    assert!(!keywords(&e, bears).contains(KeywordSet::HASTE));

    activate(&mut e, lk::P0, zariel(), 1);
    lk::settle(&mut e);
    assert_eq!(counters_on(&e, walker, CounterKind::Loyalty), 5, "0");
    let devils = tokens_of(&e, lk::P0);
    assert_eq!(devils.len(), 1, "one Devil");
    let devil = devils[0];
    assert_eq!(pt(&e, devil), (1, 1));
    assert!(
        e.state()
            .object(devil)
            .unwrap()
            .characteristics()
            .subtypes
            .contains(baylee_core::generated::subtypes::creature::DEVIL)
    );

    // The Devil dies to a Bolt and deals 1 damage to any target.
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, lk::P0, index::LIGHTNING_BOLT);
    lk::aim(&mut e, &[devil], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets {
        options,
        player_options,
        ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert!(options.contains(&theirs) && options.contains(&bears));
    assert!(player_options.contains(&lk::P0) && player_options.contains(&lk::P1));
    lk::aim(&mut e, &[], &[lk::P1]);
    lk::settle(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 19, "the dying Devil's 1 damage");
}

/// "−6: You get an emblem with "At the end of the first combat phase on
/// your turn, untap target creature you control. After this phase, there is
/// an additional combat phase."" After the first combat only, on our turn
/// only, and also after a first combat nobody attacked in (CR 508.8 skips
/// blockers and damage, not the end of combat).
#[test]
fn zariel_s_emblem_untaps_and_adds_a_combat_after_your_first_combat_only() {
    let mut e = lk::game(
        SEED,
        &[zariel(), index::GRIZZLY_BEARS, index::SAVANNAH_LIONS],
        &[index::GOBLIN_PIKER],
        &[],
        &[],
    );
    let walker = lk::obj(&e, lk::P0, zariel());
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let lions = lk::obj(&e, lk::P0, index::SAVANNAH_LIONS);
    let theirs = lk::obj(&e, lk::P1, index::GOBLIN_PIKER);
    e.dev_state_mut(lk::P0)
        .unwrap()
        .object_mut(walker)
        .unwrap()
        .counters
        .set(CounterKind::Loyalty, 6);
    e.refresh_offer();
    activate(&mut e, lk::P0, zariel(), 2);
    lk::settle(&mut e);
    assert!(
        on_battlefield(&e, lk::P0, zariel()).is_none(),
        "no loyalty left"
    );

    // The first combat: the Bears attack, and at its end the emblem asks.
    lk::attack(&mut e, &[bears]);
    lk::block(&mut e, &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    assert_eq!(e.state().turn.step, Step::CombatEnd);
    let Pending::ChooseTargets {
        options,
        player_options,
        ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert!(options.contains(&bears) && options.contains(&lions));
    assert!(!options.contains(&theirs), "a creature you control");
    assert!(player_options.is_empty());
    lk::aim(&mut e, &[bears], &[]);

    // The additional combat; its end asks nothing and adds no third.
    let able = lk::attackers_offered(&mut e);
    assert!(able.contains(&bears), "the Bears were untapped");
    lk::declare(&mut e, &[bears]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert!(lk::tapped(&e, bears));
    assert_eq!(e.state().per_turn.combat_phases.begun, 2);
    assert_eq!(lk::life(&e, lk::P1), 20 - 2 - 2);

    // Their turn: their first combat is not on our turn.
    reach_their_main_phase(&mut e, lk::P1);
    pass_until(&mut e, |e| {
        e.state().turn.active == lk::P1 && e.state().turn.phase == Phase::SecondMain
    });
    assert_eq!(e.state().per_turn.combat_phases.begun, 1);

    // Our next turn, no attack: the first combat still ends, and asks.
    pass_until(&mut e, |e| {
        e.state().turn.active == lk::P0 && matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    e.apply(lk::P0, PlayerAction::DeclareAttackers { attackers: vec![] })
        .unwrap();
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    assert_eq!(e.state().turn.step, Step::CombatEnd);
    lk::aim(&mut e, &[lions], &[]);
    let able = lk::attackers_offered(&mut e);
    assert!(able.contains(&bears) && able.contains(&lions));
    assert_eq!(e.state().per_turn.combat_phases.begun, 2);
}
