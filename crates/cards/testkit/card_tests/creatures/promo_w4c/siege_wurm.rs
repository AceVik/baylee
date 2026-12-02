//! Siege Wurm — {5}{G}{G} — Creature — Wurm (5/5)
//! "Convoke; Trample"

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn siege_wurm() -> CardIndex {
    card_index("8a802eae-abfb-47fd-8458-1689055531ef")
}

#[test]
fn siege_wurm_convokes_green_creatures_and_tramples_in_combat() {
    let mut e = lk::game(
        39,
        &[grizzly_bears(), grizzly_bears()],
        &[savannah_lions()],
        &[siege_wurm()],
        &[],
    );
    let bears: Vec<ObjectId> = e
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|&id| {
            e.state()
                .object(id)
                .is_some_and(|o| o.card.is_some_and(|c| c.index == grizzly_bears()))
        })
        .collect();
    let hero = lk::obj(&e, lk::P1, savannah_lions());

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 4)],
    );
    cast_with_floating(&mut e, lk::P0, siege_wurm());
    lk::aim(&mut e, &bears, &[]);
    lk::settle(&mut e);

    let wurm = lk::obj(&e, lk::P0, siege_wurm());
    assert!(lk::tapped(&e, bears[0]));
    assert!(lk::tapped(&e, bears[1]));
    assert!(keywords(&e, wurm).contains(KeywordSet::TRAMPLE));

    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    let _ = lk::attack(&mut e, &[wurm]);
    lk::block(&mut e, &[(hero, wurm)]);
    lk::through_combat(&mut e);

    assert!(in_graveyard(&e, lk::P1, savannah_lions()).is_some());
    assert_eq!(lk::life(&e, lk::P1), 16);
}
