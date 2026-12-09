//! `sets/2012/src/rtr/mizzium_skin.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn mizzium_skin() -> CardIndex {
    card_index("02d998a6-0afd-4be1-a209-05618fcc43ea")
}

/// Mizzium Skin (`02d998a6-0afd-4be1-a209-05618fcc43ea`) — {U} Instant (Overload {1}{U}):
/// "Target creature you control gets +0/+1 and gains hexproof until end of turn." / Overload
/// applies to each creature you control.
#[test]
fn mizzium_skin_grants_toughness_and_hexproof_targeted_or_overloaded() {
    let mut e = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS, index::SAVANNAH_LIONS],
        &[index::HILL_GIANT],
        &[mizzium_skin(), mizzium_skin()],
        &[index::SHOCK],
    );
    let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
    let lions = lk::obj(&e, P0, index::SAVANNAH_LIONS);
    let giant = lk::obj(&e, P1, index::HILL_GIANT);

    // Normal mode ({U}): Bears gets +0/+1 and hexproof; Lions does not.
    lk::float(&mut e, P0, &[(ManaColor::Blue, 1)]);
    lk::cast_modal(&mut e, P0, mizzium_skin(), 0, 0, &[bears], &[]);
    assert_eq!(
        e.state().object(bears).unwrap().characteristics().toughness,
        Some(3)
    );
    assert!(
        e.state()
            .object(bears)
            .unwrap()
            .characteristics()
            .keywords
            .contains(KeywordSet::HEXPROOF)
    );
    assert!(
        !e.state()
            .object(lions)
            .unwrap()
            .characteristics()
            .keywords
            .contains(KeywordSet::HEXPROOF)
    );

    // Opponent's Shock can target Lions but cannot target hexproof Bears.
    lk::pass_once(&mut e);
    lk::float(&mut e, P1, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, P1, index::SHOCK);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected Shock target choice");
    };
    assert!(
        !options.contains(&bears),
        "hexproof protects Bears from opponent"
    );
    assert!(options.contains(&lions));
    lk::aim(&mut e, &[], &[P0]);
    lk::settle(&mut e);

    // Next P0 turn, Overload ({1}{U}) gives both P0 creatures +0/+1 and hexproof.
    reach_their_main_phase(&mut e, P1);
    reach_their_main_phase(&mut e, P0);
    lk::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
    lk::cast_modal(&mut e, P0, mizzium_skin(), 1, 0, &[], &[]);

    for id in [bears, lions] {
        let c = e.state().object(id).unwrap().characteristics();
        assert!(c.keywords.contains(KeywordSet::HEXPROOF));
    }
    assert_eq!(
        e.state().object(bears).unwrap().characteristics().toughness,
        Some(3)
    );
    assert_eq!(
        e.state().object(lions).unwrap().characteristics().toughness,
        Some(2)
    );
    assert!(
        !e.state()
            .object(giant)
            .unwrap()
            .characteristics()
            .keywords
            .contains(KeywordSet::HEXPROOF)
    );
}
