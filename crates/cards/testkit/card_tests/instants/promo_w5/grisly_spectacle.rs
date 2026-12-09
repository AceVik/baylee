//! `sets/2013/src/gtc/grisly_spectacle.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn grisly_spectacle() -> CardIndex {
    card_index("8c83d21a-6138-409f-8e00-75dcd14388e2")
}

/// Grisly Spectacle (`8c83d21a-6138-409f-8e00-75dcd14388e2`) — {2}{B}{B} Instant:
/// "Destroy target nonartifact creature. Its controller mills cards equal to that creature's
/// power."
#[test]
fn grisly_spectacle_destroys_nonartifact_creature_and_mills_its_power() {
    let mut e = lk::game(
        SEED,
        &[],
        &[index::CRAW_WURM, index::OBSIANUS_GOLEM],
        &[grisly_spectacle()],
        &[],
    );
    let wurm = lk::obj(&e, P1, index::CRAW_WURM);
    let golem = lk::obj(&e, P1, index::OBSIANUS_GOLEM);
    let lib_before = e.state().zones.list(ZoneLocation::Library(P1)).len();
    let gy_before = e.state().zones.list(ZoneLocation::Graveyard(P1)).len();

    lk::float(&mut e, P0, &[(ManaColor::Black, 4)]);
    cast_with_floating(&mut e, P0, grisly_spectacle());
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected target choice");
    };
    assert!(options.contains(&wurm));
    assert!(
        !options.contains(&golem),
        "artifact creature cannot be targeted"
    );

    lk::aim(&mut e, &[wurm], &[]);
    lk::settle(&mut e);

    assert_eq!(lk::zone_of(&e, wurm), Zone::Graveyard);
    assert_eq!(
        e.state().zones.list(ZoneLocation::Library(P1)).len(),
        lib_before - 6,
        "controller mills 6 cards equal to Craw Wurm's power"
    );
    assert_eq!(
        e.state().zones.list(ZoneLocation::Graveyard(P1)).len(),
        gy_before + 7,
        "Wurm plus 6 milled cards in graveyard"
    );
}
