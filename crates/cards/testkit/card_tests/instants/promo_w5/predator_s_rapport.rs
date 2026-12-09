//! `sets/2013/src/gtc/predator_s_rapport.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn predator_s_rapport() -> CardIndex {
    card_index("7121b877-d262-4627-acd8-a159f8a779b1")
}

/// Predator's Rapport (`7121b877-d262-4627-acd8-a159f8a779b1`) — {2}{G} Instant:
/// "Choose target creature you control. You gain life equal to that creature's power plus its
/// toughness."
#[test]
fn predator_s_rapport_gains_life_equal_to_power_plus_toughness_of_your_creature() {
    let mut e = lk::game(
        SEED,
        &[index::CRAW_WURM],
        &[index::HILL_GIANT],
        &[predator_s_rapport()],
        &[],
    );
    let wurm = lk::obj(&e, P0, index::CRAW_WURM);
    let giant = lk::obj(&e, P1, index::HILL_GIANT);

    lk::float(&mut e, P0, &[(ManaColor::Green, 3)]);
    cast_with_floating(&mut e, P0, predator_s_rapport());

    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected target choice");
    };
    assert!(options.contains(&wurm));
    assert!(
        !options.contains(&giant),
        "must target a creature you control"
    );

    lk::aim(&mut e, &[wurm], &[]);
    lk::settle(&mut e);
    assert_eq!(
        lk::life(&e, P0),
        30,
        "gained 6 + 4 = 10 life from Craw Wurm"
    );
}
