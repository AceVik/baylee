//! Tests for `Eldrazi Conscription` (`3635e4e5-e655-45f4-a444-39756f55129a`).
use super::*;

fn eldrazi_conscription() -> CardIndex {
    card_index("3635e4e5-e655-45f4-a444-39756f55129a")
}

#[test]
fn eldrazi_conscription_grants_ten_ten_trample_and_annihilator_two() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(616, forest())
        .battlefield(
            0,
            &[
                sol_ring(),
                sol_ring(),
                sol_ring(),
                sol_ring(),
                grizzly_bears(),
            ],
        )
        .battlefield(1, &[forest(), forest(), plains()])
        .hand(0, &[eldrazi_conscription()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    w6_cast_aura(&mut engine, p0, eldrazi_conscription(), bears);
    assert_eq!(pt(&engine, bears), (12, 12));
    assert!(keywords(&engine, bears).contains(KeywordSet::TRAMPLE));

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(bears, Defender::Player(p1))],
            },
        )
        .unwrap();

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected Annihilator sacrifice prompt")
    };
    assert_eq!(player, p1);
    assert_eq!((min, max), (2, 2));
    engine
        .apply(
            p1,
            PlayerAction::ChooseObjects {
                objects: options.into_iter().take(2).collect(),
            },
        )
        .unwrap();

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(life_of(&engine, p1), 8);
    let p1_perms = engine
        .state()
        .battlefield_view()
        .into_iter()
        .filter(|&id| {
            engine
                .state()
                .object(id)
                .is_some_and(|o| o.controller == p1)
        })
        .count();
    assert_eq!(p1_perms, 1);
}
