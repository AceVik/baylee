//! `crates/cards/sets/2007/src/lrw/jagged_scar_archers.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn jagged_scar_archers() -> CardIndex {
    card_index("f7139c70-dfcc-41ae-9d0d-b6e8c07a063d")
}

#[test]
fn jagged_scar_archers_scales_with_elves_and_snipes_flier() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, forest())
            .battlefield(
                0,
                &[jagged_scar_archers(), llanowar_elves(), llanowar_elves()],
            )
            .battlefield(1, &[arrogant_vampire(), gray_ogre()]),
    );
    let archers = on_battlefield(&e, p0, jagged_scar_archers()).expect("Archers");
    let vampire = on_battlefield(&e, p1, arrogant_vampire()).expect("opp Vampire");
    let ogre = on_battlefield(&e, p1, gray_ogre()).expect("opp Ogre");
    assert_eq!(pt(&e, archers), (3, 3));

    activate(&mut e, p0, jagged_scar_archers(), 1);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected ChooseTargets, got {:?}", e.pending());
    };
    assert!(options.contains(&vampire));
    assert!(!options.contains(&ogre));
    choose_targets(&mut e, p0, vec![vampire], vec![]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(
        e.state().object(vampire).expect("killed Vampire").zone,
        Zone::Graveyard
    );
}
