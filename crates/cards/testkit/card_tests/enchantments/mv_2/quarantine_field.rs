//! Quarantine Field: one permanent for each {X}{X}, until the Field is gone.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("f8b07b1a-f9fb-427d-a5c8-b65a01f7b079")
}

#[test]
fn it_holds_as_many_as_it_has_counters() {
    let (bears, giant) = (index::GRIZZLY_BEARS, index::HILL_GIANT);
    let theirs = [bears, giant, sol_ring(), forest()];
    let mut e = kit::game_now(SEED, &[bears], &theirs, &[card()], &[]);
    let theirs = theirs.map(|c| kit::obj(&e, P1, c));
    kit::float(&mut e, P0, &[(ManaColor::White, 6)]);
    cast_with_floating(&mut e, P0, card());
    e.apply(P0, PlayerAction::ChooseNumber(2)).unwrap();
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets {
        options, min, max, ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!((min, max), (0, 2), "up to one for each of two counters");
    assert_eq!(options.len(), 3, "an opponent's, and no land: {options:?}");
    kit::aim(&mut e, &[theirs[0], theirs[2]], &[]);
    kit::settle(&mut e);
    let zones = |e: &Engine<RegistryLookup>| theirs.map(|id| kit::zone_of(e, id));
    let (field, exile) = (Zone::Battlefield, Zone::Exile);
    assert_eq!(zones(&e), [exile, field, exile, field]);

    let quarantine = kit::obj(&e, P0, card());
    bury(&mut e, &[quarantine]);
    kit::pass_once(&mut e);
    kit::settle(&mut e);
    assert!(on_battlefield(&e, P1, bears).is_some());
    assert!(on_battlefield(&e, P1, sol_ring()).is_some());
}
