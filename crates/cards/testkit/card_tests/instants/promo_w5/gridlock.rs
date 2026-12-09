//! `sets/2013/src/gtc/gridlock.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn gridlock() -> CardIndex {
    card_index("049e9963-1b74-476f-9a81-dbfae543e1c5")
}

/// Gridlock (`049e9963-1b74-476f-9a81-dbfae543e1c5`) — {X}{U} Instant:
/// "Tap X target nonland permanents."
#[test]
fn gridlock_taps_x_target_nonland_permanents_and_excludes_lands() {
    let mut e = lk::game(
        SEED,
        &[],
        &[
            index::GRIZZLY_BEARS,
            index::SOL_RING,
            index::GLORIOUS_ANTHEM,
            forest(),
        ],
        &[gridlock()],
        &[],
    );
    let bears = lk::obj(&e, P1, index::GRIZZLY_BEARS);
    let ring = lk::obj(&e, P1, index::SOL_RING);
    let anthem = lk::obj(&e, P1, index::GLORIOUS_ANTHEM);
    let land = lk::obj(&e, P1, forest());

    lk::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
    cast_with_floating(&mut e, P0, gridlock());
    e.apply(P0, PlayerAction::ChooseNumber(2)).unwrap();

    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected target choice, got {:?}", e.pending());
    };
    assert!(options.contains(&bears) && options.contains(&ring) && options.contains(&anthem));
    assert!(!options.contains(&land), "lands are not legal targets");

    lk::aim(&mut e, &[bears, ring], &[]);
    lk::settle(&mut e);

    assert!(lk::tapped(&e, bears));
    assert!(lk::tapped(&e, ring));
    assert!(!lk::tapped(&e, anthem));
    assert!(!lk::tapped(&e, land));
}
