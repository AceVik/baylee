//! Behavioral test for `cards/enchantments/mv_4/leyline_of_singularity.rs`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn leyline_of_singularity() -> CardIndex {
    card_index("bc9f159b-984d-4b9f-8904-b38b5cb79636")
}

#[test]
fn leyline_of_singularity_makes_all_nonlands_legendary_and_leaves_lands_nonlegendary() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, island())
        .hand(0, &[leyline_of_singularity(), grizzly_bears()])
        .battlefield(
            0,
            &[
                forest(),
                forest(),
                island(),
                island(),
                grizzly_bears(),
                sol_ring(),
            ],
        )
        .start();
    settle_leyline_start(&mut engine, p0, true);
    reach_main_phase(&mut engine, p0);

    let first_bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let ring = on_battlefield(&engine, p0, sol_ring()).unwrap();
    let land = on_battlefield(&engine, p0, island()).unwrap();

    assert!(
        engine
            .state()
            .object(first_bears)
            .unwrap()
            .characteristics()
            .supertypes
            .contains(SupertypeSet::LEGENDARY)
    );
    assert!(
        engine
            .state()
            .object(ring)
            .unwrap()
            .characteristics()
            .supertypes
            .contains(SupertypeSet::LEGENDARY)
    );
    assert!(
        !engine
            .state()
            .object(land)
            .unwrap()
            .characteristics()
            .supertypes
            .contains(SupertypeSet::LEGENDARY),
        "lands remain nonlegendary"
    );
    assert_eq!(all_on_battlefield(&engine, p0, island()).len(), 2);

    // Casting a second Grizzly Bears invokes the legend rule.
    cast_from_hand(&mut engine, p0, grizzly_bears());
    pass_until(&mut engine, |e| {
        stack_is_empty(e) || matches!(e.pending(), Pending::LegendChoice { .. })
    });
    if let Pending::LegendChoice { options, .. } = engine.pending().clone() {
        engine
            .apply(
                p0,
                PlayerAction::ChooseObjects {
                    objects: vec![options[0]],
                },
            )
            .unwrap();
        pass_until(&mut engine, stack_is_empty);
    }
    assert_eq!(all_on_battlefield(&engine, p0, grizzly_bears()).len(), 1);
    assert!(in_graveyard(&engine, p0, grizzly_bears()).is_some());
}
