//! `sets/2013/src/gtc/killing_glare.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn killing_glare() -> CardIndex {
    card_index("7b47891f-130a-4d76-b262-53f5e3bb6b95")
}

/// Killing Glare (`7b47891f-130a-4d76-b262-53f5e3bb6b95`) — {X}{B} Instant:
/// "Destroy target creature with power X or less."
#[test]
fn killing_glare_filters_targets_by_announced_x_and_destroys_target() {
    let mut e = lk::game(
        SEED,
        &[],
        &[index::GRIZZLY_BEARS, index::HILL_GIANT],
        &[killing_glare()],
        &[],
    );
    let bears = lk::obj(&e, P1, index::GRIZZLY_BEARS);
    let giant = lk::obj(&e, P1, index::HILL_GIANT);

    lk::float(&mut e, P0, &[(ManaColor::Black, 3)]);
    cast_with_floating(&mut e, P0, killing_glare());
    e.apply(P0, PlayerAction::ChooseNumber(2)).unwrap();

    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected target choice, got {:?}", e.pending());
    };
    assert!(options.contains(&bears), "2/2 Bears has power <= 2");
    assert!(!options.contains(&giant), "3/3 Hill Giant exceeds X = 2");

    lk::aim(&mut e, &[bears], &[]);
    lk::settle(&mut e);

    assert_eq!(lk::zone_of(&e, bears), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, giant), Zone::Battlefield);
}
